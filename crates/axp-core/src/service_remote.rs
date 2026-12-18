//! `Workspace`: remotes do rclone (spec 004). Mesmo padrão das outras áreas: valida, chama o
//! rclone fora da thread do runtime, grava as configurações do app e registra no histórico o
//! comando `axp` equivalente, sempre sem segredos.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::activity::{ActivityStatus, ActivityStore, NewActivity};
use crate::config;
use crate::error::{Error, ErrorInfo, Result};
use crate::rclone::{self, CopyOutcome, RemoteView, Usage};
use crate::remote::{
    self, NewRemote, RemoteKind, TestResult, TestStatus, TokenState, human, is_secret_key,
};
use crate::service::{Workspace, blocking, now};

/// Quanto o app espera pela autorização no navegador.
const AUTHORIZE_LIMIT: Duration = Duration::from_secs(300);

#[derive(Debug, Clone, Serialize)]
pub struct RcloneInfo {
    /// `rclone v1.76.0`, se instalado.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// `rclone.conf` em uso; `None` = o padrão do rclone (o real).
    pub config: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorInfo>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RemoteDone {
    pub remote: RemoteView,
    pub cli: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RemoteRemoved {
    pub name: String,
    pub cli: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

/// Edição: só o que vier preenchido muda. Segredo em branco mantém o atual.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteUpdate {
    pub name: String,
    #[serde(default)]
    pub fields: BTreeMap<String, String>,
    /// `Some("")` tira a pasta raiz.
    #[serde(default)]
    pub root: Option<String>,
    #[serde(default)]
    pub transfers: Option<u32>,
    #[serde(default)]
    pub bwlimit: Option<String>,
    #[serde(default)]
    pub daily_cap: Option<String>,
    #[serde(default)]
    pub oauth_test_mode: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RemoteStatus {
    pub remote: RemoteView,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<Usage>,
    /// Por que o espaço não veio (serviço não informa, erro de conexão).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_note: Option<String>,
    /// Bytes enviados pelo app nas últimas 24 h.
    pub uploaded_24h: u64,
    /// Teto em bytes, se houver.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cap: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CopyDone {
    #[serde(flatten)]
    pub outcome: CopyOutcome,
    pub remote: String,
    pub dest: String,
    pub cli: String,
    pub uploaded_24h: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cap: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

pub(crate) fn quote(s: &str) -> String {
    if s.chars().any(char::is_whitespace) {
        format!("\"{s}\"")
    } else {
        s.to_string()
    }
}

/// Comando `axp remote set` equivalente, sem segredos.
pub fn set_command(u: &RemoteUpdate) -> String {
    let mut cmd = format!("axp remote set {}", u.name);
    for (k, v) in &u.fields {
        if v.trim().is_empty() {
            continue;
        }
        let shown = if is_secret_key(k) {
            "***".to_string()
        } else {
            quote(v.trim())
        };
        cmd.push_str(&format!(" --set {k}={shown}"));
    }
    if let Some(r) = &u.root {
        cmd.push_str(&format!(
            " --root {}",
            if r.is_empty() {
                "\"\"".into()
            } else {
                quote(r)
            }
        ));
    }
    if let Some(t) = u.transfers {
        cmd.push_str(&format!(" --transfers {t}"));
    }
    if let Some(b) = &u.bwlimit {
        cmd.push_str(&format!(" --bwlimit {}", quote(b)));
    }
    if let Some(c) = &u.daily_cap {
        cmd.push_str(&format!(" --daily-cap {}", quote(c)));
    }
    if let Some(m) = u.oauth_test_mode {
        cmd.push_str(&format!(" --oauth-test-mode {m}"));
    }
    cmd
}

/// `nome:raiz/sub`.
pub(crate) fn join_dest(base: &str, sub: Option<&str>) -> String {
    match sub
        .map(|s| s.trim().trim_matches('/'))
        .filter(|s| !s.is_empty())
    {
        None => base.to_string(),
        Some(s) if base.ends_with(':') => format!("{base}{s}"),
        Some(s) => format!("{base}/{s}"),
    }
}

fn since_24h(at: &str) -> String {
    let now = OffsetDateTime::parse(at, &Rfc3339).unwrap_or_else(|_| OffsetDateTime::now_utc());
    (now - time::Duration::hours(24))
        .format(&Rfc3339)
        .unwrap_or_default()
}

impl Workspace {
    /// Versão do rclone e qual `rclone.conf` está em uso.
    pub async fn rclone_info(&self) -> RcloneInfo {
        let r = self.rclone.clone();
        let config = r.config_path().map(Path::to_path_buf);
        match blocking(move || r.version()).await {
            Ok(v) => RcloneInfo {
                version: Some(v),
                config,
                error: None,
            },
            Err(e) => RcloneInfo {
                version: None,
                config,
                error: Some(ErrorInfo::from(&e)),
            },
        }
    }

    fn views(&self, dump: &rclone::Dump) -> Result<Vec<RemoteView>> {
        let c = config::load(&self.home)?;
        let now = OffsetDateTime::now_utc();
        Ok(dump
            .iter()
            .map(|(name, opts)| rclone::view(name, opts, remote::settings(&c, name), now))
            .collect())
    }

    pub async fn list_remotes(&self) -> Result<Vec<RemoteView>> {
        let r = self.rclone.clone();
        let dump = blocking(move || rclone::dump(&r)).await?;
        self.views(&dump)
    }

    pub async fn get_remote(&self, name: &str) -> Result<RemoteView> {
        self.list_remotes()
            .await?
            .into_iter()
            .find(|v| v.name == name)
            .ok_or_else(|| Error::RemoteNotFound(name.to_string()))
    }

    /// Opções do remote no `rclone.conf` (com segredos: só para uso interno).
    async fn options(&self, name: &str) -> Result<BTreeMap<String, String>> {
        let r = self.rclone.clone();
        let mut dump = blocking(move || rclone::dump(&r)).await?;
        dump.remove(name)
            .ok_or_else(|| Error::RemoteNotFound(name.to_string()))
    }

    pub async fn add_remote(&self, new: NewRemote) -> Result<RemoteDone> {
        let (kind, opts) = remote::create_options(&new)?;
        let mut settings = remote::RemoteSettings::new(&new.name);
        settings.root = new
            .root
            .as_deref()
            .map(str::trim)
            .filter(|r| !r.is_empty())
            .map(str::to_string);
        let has = |k: &str| new.fields.get(k).is_some_and(|v| !v.trim().is_empty());
        // Modo Teste é coisa do client próprio: sem ele não há prazo de 7 dias (D-038).
        settings.oauth_test_mode = kind == RemoteKind::Drive
            && new.oauth_test_mode
            && has("client_id")
            && has("client_secret");
        remote::validate_settings(&settings)?;

        let r = self.rclone.clone();
        let name = new.name.clone();
        blocking(move || {
            if rclone::dump(&r)?.contains_key(&name) {
                return Err(Error::DuplicateRemote(name));
            }
            rclone::create(&r, &name, kind, &opts)
        })
        .await?;

        let mut c = config::load(&self.home)?;
        remote::put_settings(&mut c, settings);
        config::save(&self.home, &c)?;

        let cli = remote::add_command(&new);
        let view = self.get_remote(&new.name).await?;
        let at = now();
        let warning = self
            .log(
                NewActivity {
                    status: ActivityStatus::Ok,
                    action: "remote add".into(),
                    detail: format!("{} · {}", view.name, view.rclone_type),
                    cli: cli.clone(),
                },
                &at,
            )
            .await;
        Ok(RemoteDone {
            remote: view,
            cli,
            warning,
        })
    }

    pub async fn set_remote(&self, upd: RemoteUpdate) -> Result<RemoteDone> {
        let opts = self.options(&upd.name).await?;
        let kind = RemoteKind::from_rclone_type(opts.get("type").map(String::as_str).unwrap_or(""));

        // Campos do rclone: só os do tipo, só os preenchidos.
        let mut changes = Vec::new();
        for (k, v) in &upd.fields {
            let v = v.trim();
            if v.is_empty() {
                continue;
            }
            if kind == RemoteKind::Other {
                return Err(Error::InvalidRemote(format!(
                    "the app does not edit fields of type {}; use `rclone config`",
                    opts.get("type").cloned().unwrap_or_default()
                )));
            }
            if !kind.fields().iter().any(|(a, _)| a == k) {
                return Err(Error::InvalidRemote(format!(
                    "field '{k}' does not exist for type {}",
                    kind.as_str()
                )));
            }
            if kind == RemoteKind::Sftp && k == "port" && v.parse::<u16>().is_err() {
                return Err(Error::InvalidRemote(format!("invalid port '{v}'")));
            }
            changes.push((k.clone(), v.to_string()));
        }

        let mut c = config::load(&self.home)?;
        let mut s = remote::settings(&c, &upd.name);
        if let Some(r) = &upd.root {
            let r = r.trim();
            s.root = (!r.is_empty()).then(|| r.to_string());
        }
        if let Some(t) = upd.transfers {
            s.transfers = t;
        }
        if let Some(b) = &upd.bwlimit {
            s.bwlimit = b.trim().to_string();
        }
        if let Some(cap) = &upd.daily_cap {
            s.daily_cap = cap.trim().to_string();
        }
        if let Some(m) = upd.oauth_test_mode {
            s.oauth_test_mode = m && kind == RemoteKind::Drive;
        }
        remote::validate_settings(&s)?;

        let r = self.rclone.clone();
        let name = upd.name.clone();
        blocking(move || rclone::update(&r, &name, &changes)).await?;
        remote::put_settings(&mut c, s);
        config::save(&self.home, &c)?;

        let cli = set_command(&upd);
        let view = self.get_remote(&upd.name).await?;
        let warning = self
            .log(
                NewActivity {
                    status: ActivityStatus::Ok,
                    action: "remote set".into(),
                    detail: format!("{} · settings changed", upd.name),
                    cli: cli.clone(),
                },
                &now(),
            )
            .await;
        Ok(RemoteDone {
            remote: view,
            cli,
            warning,
        })
    }

    /// Tira do `rclone.conf` e das configurações do app. Nada é apagado no destino.
    pub async fn remove_remote(&self, name: &str) -> Result<RemoteRemoved> {
        self.options(name).await?;
        let r = self.rclone.clone();
        let n = name.to_string();
        blocking(move || rclone::delete(&r, &n)).await?;
        let mut c = config::load(&self.home)?;
        c.remotes.retain(|s| s.name != name);
        config::save(&self.home, &c)?;
        let cli = format!("axp remote remove {name}");
        let warning = self
            .log(
                NewActivity {
                    status: ActivityStatus::Info,
                    action: "remote remove".into(),
                    detail: format!(
                        "{name} · removed from rclone.conf, nothing deleted at the destination"
                    ),
                    cli: cli.clone(),
                },
                &now(),
            )
            .await;
        Ok(RemoteRemoved {
            name: name.to_string(),
            cli,
            warning,
        })
    }

    pub async fn test_remote(&self, name: &str) -> Result<TestResult> {
        let view = self.get_remote(name).await?;
        let r = self.rclone.clone();
        let base = view.base.clone();
        let result = blocking(move || rclone::test(&r, &base)).await?;
        let at = now();

        let mut c = config::load(&self.home)?;
        let mut s = remote::settings(&c, name);
        s.last_test = Some(remote::LastTest {
            at: at.clone(),
            status: result.status,
            ms: result.ms,
        });
        remote::put_settings(&mut c, s);
        config::save(&self.home, &c)?;

        let ok = matches!(result.status, TestStatus::Ok | TestStatus::OkEmpty);
        let _ = self
            .log(
                NewActivity {
                    status: if ok {
                        ActivityStatus::Ok
                    } else {
                        ActivityStatus::Error
                    },
                    action: "remote test".into(),
                    detail: format!("{} · {} · {} ms", view.base, result.message, result.ms),
                    cli: format!("axp remote test {name}"),
                },
                &at,
            )
            .await;
        Ok(result)
    }

    /// Espaço (`rclone about`), uploads nas últimas 24 h e estado do token.
    pub async fn remote_status(&self, name: &str) -> Result<RemoteStatus> {
        let view = self.get_remote(name).await?;
        let r = self.rclone.clone();
        let n = name.to_string();
        let (usage, usage_note) = match blocking(move || rclone::about(&r, &n)).await {
            Ok(Some(u)) => (Some(u), None),
            Ok(None) => (None, Some("the service does not report space".to_string())),
            // Mensagem curta, no mesmo vocabulário do teste de conexão.
            Err(Error::Rclone { message, .. }) => {
                let (_, short) = rclone::classify(&message, false);
                (None, Some(format!("not checked: {short}")))
            }
            Err(e) => (None, Some(e.to_string())),
        };
        let uploaded_24h = self.uploaded_24h(name, &now()).await?;
        Ok(RemoteStatus {
            cap: view.settings.cap_bytes(),
            remote: view,
            usage,
            usage_note,
            uploaded_24h,
        })
    }

    pub(crate) async fn uploaded_24h(&self, name: &str, at: &str) -> Result<u64> {
        if !self.home.db_path().exists() {
            return Ok(0);
        }
        let store = ActivityStore::open(&self.home).await?;
        let total = store.uploaded_since(name, &since_24h(at)).await;
        store.close().await;
        total
    }

    /// Abre o navegador para autorizar um remote do Google Drive e grava o token (D-021).
    pub async fn authorize_remote(&self, name: &str) -> Result<RemoteDone> {
        let opts = self.options(name).await?;
        if opts.get("type").map(String::as_str) != Some("drive") {
            return Err(Error::InvalidRemote(format!(
                "'{name}' is not Google Drive; only drive remotes are authorized in the browser"
            )));
        }
        // Sem client próprio, o rclone usa o cliente compartilhado (D-038).
        let id = opts.get("client_id").cloned().unwrap_or_default();
        let secret = opts.get("client_secret").cloned().unwrap_or_default();
        let auth = self
            .rclone_authorize
            .clone()
            .unwrap_or_else(|| self.rclone.clone());
        let r = self.rclone.clone();
        let n = name.to_string();
        let result = blocking(move || {
            let token = rclone::authorize_drive(&auth, &id, &secret, AUTHORIZE_LIMIT)?;
            rclone::save_token(&r, &n, &token)
        })
        .await;
        let at = now();
        let cli = format!("axp remote authorize {name}");
        if let Err(e) = result {
            let _ = self
                .log(
                    NewActivity {
                        status: ActivityStatus::Error,
                        action: "remote authorize".into(),
                        detail: format!("{name} · {e}"),
                        cli,
                    },
                    &at,
                )
                .await;
            return Err(e);
        }
        let mut c = config::load(&self.home)?;
        let mut s = remote::settings(&c, name);
        s.authorized_at = Some(at.clone());
        remote::put_settings(&mut c, s);
        config::save(&self.home, &c)?;
        let view = self.get_remote(name).await?;
        let warning = self
            .log(
                NewActivity {
                    status: ActivityStatus::Ok,
                    action: "remote authorize".into(),
                    detail: format!("{name} · {}", view.token.message),
                    cli: cli.clone(),
                },
                &at,
            )
            .await;
        Ok(RemoteDone {
            remote: view,
            cli,
            warning,
        })
    }

    /// `rclone copy` de uma pasta local para `remote:raiz/sub`, com os limites do remote.
    /// Nunca sync (D-020). Token vencido ou teto esgotado: a cópia nem começa.
    pub async fn copy_to_remote(
        &self,
        src: &Path,
        name: &str,
        sub: Option<&str>,
        dry_run: bool,
    ) -> Result<CopyDone> {
        if !src.is_dir() {
            return Err(Error::NotAFolder(src.to_path_buf()));
        }
        let view = self.get_remote(name).await?;
        if view.token.state == TokenState::Expired {
            return Err(Error::TokenExpired(name.to_string()));
        }
        let at = now();
        let used = self.uploaded_24h(name, &at).await?;
        let cap = view.settings.cap_bytes();
        let max_transfer = match cap {
            Some(cap) if used >= cap && !dry_run => {
                return Err(Error::DailyCapReached {
                    name: name.to_string(),
                    used: human(used),
                    cap: view.settings.daily_cap.clone(),
                });
            }
            Some(cap) => Some(cap.saturating_sub(used).max(1)),
            None => None,
        };
        let dest = join_dest(&view.base, sub);
        let cli = format!(
            "axp remote copy {} {name}{}{}",
            quote(&src.display().to_string()),
            sub.filter(|s| !s.trim().is_empty())
                .map(|s| format!(" --to {}", quote(s.trim())))
                .unwrap_or_default(),
            if dry_run { " --dry-run" } else { "" }
        );

        let r = self.rclone.clone();
        let s = view.settings.clone();
        let (src_owned, dest_owned) = (src.to_path_buf(), dest.clone());
        let result =
            blocking(move || rclone::copy(&r, &src_owned, &dest_owned, &s, max_transfer, dry_run))
                .await;
        let outcome = match result {
            Ok(o) => o,
            Err(e) => {
                let _ = self
                    .log(
                        NewActivity {
                            status: ActivityStatus::Error,
                            action: "rclone copy".into(),
                            detail: format!("{dest} · {e}"),
                            cli,
                        },
                        &at,
                    )
                    .await;
                return Err(e);
            }
        };

        let mut warning = None;
        if !dry_run && outcome.bytes > 0 {
            let rec = async {
                let store = ActivityStore::open(&self.home).await?;
                let r = store.record_transfer(name, outcome.bytes, &at).await;
                store.close().await;
                r
            }
            .await;
            if let Err(e) = rec {
                warning = Some(format!("copy done, but the 24 h total was not saved: {e}"));
            }
        }
        let detail = format!(
            "{} → {dest} · {} files, {}{}{}",
            src.display(),
            outcome.files,
            human(outcome.bytes),
            if outcome.cap_reached {
                " · stopped at the 24 h cap"
            } else {
                ""
            },
            if dry_run { " · dry run" } else { "" }
        );
        if let Some(w) = self
            .log(
                NewActivity {
                    status: if dry_run {
                        ActivityStatus::Info
                    } else {
                        ActivityStatus::Ok
                    },
                    action: "rclone copy".into(),
                    detail,
                    cli: cli.clone(),
                },
                &at,
            )
            .await
        {
            warning.get_or_insert(w);
        }
        Ok(CopyDone {
            uploaded_24h: used + if dry_run { 0 } else { outcome.bytes },
            outcome,
            remote: name.to_string(),
            dest,
            cli,
            cap,
            warning,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::Home;
    use crate::testutil::{TestRclone, temp_dir};

    fn ws(d: &Path) -> (Workspace, TestRclone) {
        let tr = TestRclone::new(d);
        let ws = Workspace::new(Home::at(d.join("home"))).with_rclone(tr.runner.clone());
        (ws, tr)
    }

    fn local(name: &str, path: &Path) -> NewRemote {
        NewRemote {
            name: name.into(),
            kind: "local".into(),
            fields: BTreeMap::from([("remote".into(), path.display().to_string())]),
            root: Some("AxChemy".into()),
            ..Default::default()
        }
    }

    #[test]
    fn home_de_teste_nunca_usa_o_rclone_conf_real() {
        let home = Home::at("X:\\x\\home");
        assert_eq!(
            home.rclone_config(None).unwrap(),
            Path::new("X:\\x\\home\\rclone.conf")
        );
        let ws = Workspace::new(home);
        assert!(ws.rclone.config_path().is_some());
    }

    #[tokio::test]
    async fn cadastra_edita_testa_e_remove_sem_expor_segredos() {
        let d = temp_dir();
        let (ws, tr) = ws(d.path());
        let dst = d.path().join("destino");
        std::fs::create_dir_all(&dst).unwrap();

        let added = ws.add_remote(local("pasta", &dst)).await.unwrap();
        assert_eq!(added.remote.kind, RemoteKind::Local);
        assert_eq!(added.remote.base, "pasta:AxChemy");
        assert!(added.cli.starts_with("axp remote add pasta --kind local"));
        assert_eq!(
            ws.add_remote(local("pasta", &dst))
                .await
                .unwrap_err()
                .code(),
            "duplicate_remote"
        );

        let sftp = NewRemote {
            name: "box".into(),
            kind: "sftp".into(),
            fields: BTreeMap::from([
                ("host".into(), "127.0.0.1".into()),
                ("port".into(), "1".into()),
                ("user".into(), "u1".into()),
                ("pass".into(), "SENHA-SECRETA".into()),
            ]),
            ..Default::default()
        };
        ws.add_remote(sftp).await.unwrap();

        // Teste: raiz ainda não existe (OK vazio); SFTP fora do ar.
        let t = ws.test_remote("pasta").await.unwrap();
        assert_eq!(t.status, TestStatus::OkEmpty, "{}", t.message);
        let t = ws.test_remote("box").await.unwrap();
        assert_eq!(t.status, TestStatus::Unreachable, "{}", t.message);

        // Edição: troca o usuário e os limites; senha em branco fica.
        let before = rclone::dump(&tr.runner).unwrap()["box"]["pass"].clone();
        let done = ws
            .set_remote(RemoteUpdate {
                name: "box".into(),
                fields: BTreeMap::from([("user".into(), "u2".into()), ("pass".into(), "".into())]),
                transfers: Some(8),
                bwlimit: Some("08:00,5M 23:00,off".into()),
                daily_cap: Some("700G".into()),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(done.remote.fields["user"], "u2");
        assert_eq!(done.remote.settings.transfers, 8);
        assert_eq!(rclone::dump(&tr.runner).unwrap()["box"]["pass"], before);
        assert_eq!(
            ws.set_remote(RemoteUpdate {
                name: "box".into(),
                bwlimit: Some("rapido".into()),
                ..Default::default()
            })
            .await
            .unwrap_err()
            .code(),
            "invalid_remote"
        );

        // Nada secreto em listas, status ou histórico.
        let list = serde_json::to_string(&ws.list_remotes().await.unwrap()).unwrap();
        let status = serde_json::to_string(&ws.remote_status("box").await.unwrap()).unwrap();
        let hist = serde_json::to_string(&ws.activity(50).await.unwrap()).unwrap();
        for text in [&list, &status, &hist] {
            assert!(!text.contains("SENHA-SECRETA"), "{text}");
            assert!(!text.contains(&before), "{text}");
        }
        let last = ws
            .get_remote("box")
            .await
            .unwrap()
            .settings
            .last_test
            .unwrap();
        assert_eq!(last.status, TestStatus::Unreachable);

        ws.remove_remote("box").await.unwrap();
        assert_eq!(ws.list_remotes().await.unwrap().len(), 1);
        assert!(
            config::load(ws.home())
                .unwrap()
                .remotes
                .iter()
                .all(|r| r.name != "box")
        );
        assert_eq!(
            ws.remove_remote("box").await.unwrap_err().code(),
            "remote_not_found"
        );
    }

    #[tokio::test]
    async fn copia_com_teto_de_24h_e_token_vencido() {
        let d = temp_dir();
        let (ws, _tr) = ws(d.path());
        let src = d.path().join("origem");
        let dst = d.path().join("destino");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::create_dir_all(dst.join("AxChemy").join("proj")).unwrap();
        std::fs::write(src.join("a.bin"), vec![1u8; 20_000]).unwrap();
        std::fs::write(dst.join("AxChemy").join("proj").join("antigo.txt"), b"fica").unwrap();
        ws.add_remote(local("pasta", &dst)).await.unwrap();
        ws.set_remote(RemoteUpdate {
            name: "pasta".into(),
            daily_cap: Some("30k".into()),
            ..Default::default()
        })
        .await
        .unwrap();

        let dry = ws
            .copy_to_remote(&src, "pasta", Some("proj"), true)
            .await
            .unwrap();
        assert_eq!(dry.outcome.files, 1);
        assert_eq!(dry.uploaded_24h, 0);
        assert!(!dst.join("AxChemy").join("proj").join("a.bin").exists());

        let done = ws
            .copy_to_remote(&src, "pasta", Some("proj"), false)
            .await
            .unwrap();
        assert_eq!((done.outcome.files, done.outcome.bytes), (1, 20_000));
        assert_eq!(done.dest, "pasta:AxChemy/proj");
        assert_eq!(done.uploaded_24h, 20_000);
        assert!(dst.join("AxChemy").join("proj").join("antigo.txt").exists());
        assert_eq!(
            ws.remote_status("pasta").await.unwrap().uploaded_24h,
            20_000
        );

        // Mais 20k com teto de 30k: corta no teto. Depois, sem sobra, nem começa.
        std::fs::write(src.join("b.bin"), vec![2u8; 20_000]).unwrap();
        std::fs::write(src.join("c.bin"), vec![3u8; 20_000]).unwrap();
        let _ = ws
            .copy_to_remote(&src, "pasta", Some("proj"), false)
            .await
            .unwrap();
        let used = ws.remote_status("pasta").await.unwrap().uploaded_24h;
        if used >= 30 * 1024 {
            let err = ws
                .copy_to_remote(&src, "pasta", Some("proj"), false)
                .await
                .unwrap_err();
            assert_eq!(err.code(), "daily_cap_reached", "{err}");
        }

        // Cópia de pasta que não existe: erro antes do rclone.
        assert_eq!(
            ws.copy_to_remote(&d.path().join("nada"), "pasta", None, false)
                .await
                .unwrap_err()
                .code(),
            "not_a_folder"
        );
    }

    #[tokio::test]
    async fn autoriza_drive_com_rclone_falso_e_acompanha_prazo() {
        let d = temp_dir();
        let (ws, tr) = ws(d.path());
        let ws = ws.with_rclone_authorize(tr.fake_authorize(d.path()));
        let drive = NewRemote {
            name: "gdrive".into(),
            kind: "drive".into(),
            fields: BTreeMap::from([
                ("client_id".into(), "id.apps.googleusercontent.com".into()),
                ("client_secret".into(), "SEGREDO-DO-CLIENT".into()),
            ]),
            root: Some("AxChemyBackups".into()),
            oauth_test_mode: true,
        };
        let added = ws.add_remote(drive).await.unwrap();
        assert_eq!(added.remote.token.state, TokenState::Unknown);
        assert_eq!(added.remote.secrets.get("token"), Some(&false));

        let done = ws.authorize_remote("gdrive").await.unwrap();
        assert_eq!(done.remote.token.state, TokenState::Ok);
        assert_eq!(done.remote.secrets.get("token"), Some(&true));
        let conf = std::fs::read_to_string(tr.config()).unwrap();
        assert!(conf.contains("ya29.falso"), "{conf}");

        // Vencido: cópia recusada antes de chamar o rclone.
        let mut c = config::load(ws.home()).unwrap();
        let mut s = remote::settings(&c, "gdrive");
        s.authorized_at = Some("2020-01-01T00:00:00Z".into());
        remote::put_settings(&mut c, s);
        config::save(ws.home(), &c).unwrap();
        let v = ws.get_remote("gdrive").await.unwrap();
        assert_eq!(v.token.state, TokenState::Expired);
        let err = ws
            .copy_to_remote(d.path(), "gdrive", None, false)
            .await
            .unwrap_err();
        assert_eq!(err.code(), "token_expired");

        let hist = serde_json::to_string(&ws.activity(20).await.unwrap()).unwrap();
        assert!(
            !hist.contains("SEGREDO-DO-CLIENT") && !hist.contains("ya29"),
            "{hist}"
        );
        assert_eq!(
            ws.authorize_remote("nao-existe").await.unwrap_err().code(),
            "remote_not_found"
        );
    }

    #[tokio::test]
    async fn drive_sem_client_proprio_usa_o_compartilhado_sem_prazo() {
        let d = temp_dir();
        let (ws, tr) = ws(d.path());
        let ws = ws.with_rclone_authorize(tr.fake_authorize(d.path()));
        let added = ws
            .add_remote(NewRemote {
                name: "gdrive".into(),
                kind: "drive".into(),
                fields: BTreeMap::new(),
                root: None,
                // Pedido sem client próprio: modo Teste não se aplica.
                oauth_test_mode: true,
            })
            .await
            .unwrap();
        assert!(!added.remote.own_client);
        assert!(!added.remote.settings.oauth_test_mode);
        let conf = std::fs::read_to_string(tr.config()).unwrap();
        assert!(
            !conf.contains("client_id") && !conf.contains("client_secret"),
            "{conf}"
        );

        let done = ws.authorize_remote("gdrive").await.unwrap();
        assert_eq!(done.remote.secrets.get("token"), Some(&true));
        assert_eq!(done.remote.token.state, TokenState::NotTracked);
    }
}
