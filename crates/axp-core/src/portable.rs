//! Exportar e importar a configuração do app (spec 010, D-045).
//!
//! O arquivo `.axpbackup` é um zip com:
//! - `manifest.json`: formato, versão do app, data, quantos itens de cada tipo;
//! - `config.json`: projetos, backends, remotes (ajustes do app), repositórios, trabalhos,
//!   agendamentos e preferências, como na pasta de dados;
//! - `history.db` (opcional): cópia do banco `axchemy.db` (atividades, envios, execuções);
//! - `secrets.json` (opcional, só se pedido): senhas dos repositórios Restic e as entradas do
//!   `rclone.conf` dos remotes usados, em `secrets.bin`: ChaCha20-Poly1305 com chave derivada
//!   da senha que o usuário escolhe (PBKDF2-HMAC-SHA256, 600 mil rodadas, sal aleatório).
//!
//! Importar nunca apaga nada: acrescenta o que falta e só troca o que tem o mesmo id e conteúdo
//! diferente quando pedido. Antes de aplicar, o estado atual é exportado para
//! `<pasta de dados>\config-backups`.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use zip::CompressionMethod;
use zip::write::SimpleFileOptions;

use crate::activity::{ActivityStatus, ActivityStore, HistoryCounts, NewActivity};
use crate::config::{self, Config};
use crate::error::{Error, Result};
use crate::home::Home;
use crate::service::{Workspace, now};

/// Versão do formato do arquivo exportado.
pub const FORMAT: u32 = 1;
pub const EXTENSION: &str = "axpbackup";
const MIN_PASSWORD: usize = 8;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counts {
    pub projects: usize,
    pub backends: usize,
    pub remotes: usize,
    pub repos: usize,
    pub jobs: usize,
    pub schedules: usize,
}

impl Counts {
    fn of(c: &Config) -> Self {
        Counts {
            projects: c.projects.len(),
            backends: c.backends.len(),
            remotes: c.remotes.len(),
            repos: c.repos.len(),
            jobs: c.jobs.len(),
            schedules: c.schedules.len(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub format: u32,
    pub app_version: String,
    pub created_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    pub config_version: u32,
    pub counts: Counts,
    pub has_history: bool,
    pub has_secrets: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ExportOptions {
    /// Inclui o histórico (banco). Padrão do app e da CLI: sim.
    pub history: bool,
    /// Inclui senhas e o `rclone.conf` dos remotes, criptografados com esta senha.
    pub secrets_password: Option<String>,
    /// Nome do PC, só para mostrar na prévia de quem importar.
    pub machine: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Exported {
    pub file: PathBuf,
    pub bytes: u64,
    pub manifest: Manifest,
    /// O que não entrou e por quê (ex.: rclone indisponível).
    pub warnings: Vec<String>,
    pub cli: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct SecretsFile {
    /// Senha de cada repositório Restic, por id.
    #[serde(default)]
    restic: BTreeMap<String, String>,
    /// Opções de cada remote do `rclone.conf` (como no `rclone config dump`).
    #[serde(default)]
    rclone: BTreeMap<String, BTreeMap<String, String>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemState {
    /// Não existe aqui: entra.
    New,
    /// Igual ao daqui: nada a fazer.
    Same,
    /// Mesmo id, conteúdo diferente: só troca com "substituir".
    Different,
    /// Não pode entrar (ex.: mesma pasta de outro projeto).
    Blocked,
}

#[derive(Debug, Clone, Serialize)]
pub struct ItemPreview {
    pub id: String,
    pub state: ItemState,
    /// O que vai acontecer com ele ao aplicar (com as opções escolhidas).
    pub action: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SectionPreview {
    /// projects | backends | remotes | repos | jobs | schedules
    pub section: &'static str,
    pub items: Vec<ItemPreview>,
}

#[derive(Debug, Clone, Default)]
pub struct ImportOptions {
    /// Troca os itens com o mesmo id e conteúdo diferente.
    pub overwrite: bool,
    /// Acrescenta o histórico do arquivo.
    pub history: bool,
    /// Senha do `secrets.json` (se o arquivo tiver e o usuário quiser importar).
    pub password: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportPreview {
    pub file: PathBuf,
    pub manifest: Manifest,
    pub sections: Vec<SectionPreview>,
    /// Linhas do histórico no arquivo (se tiver).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub history: Option<HistoryCounts>,
    /// Senhas e remotes no arquivo: só se a senha foi dada e está certa.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secrets: Option<SecretsPreview>,
    pub warnings: Vec<String>,
    pub cli: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SecretsPreview {
    pub restic: Vec<String>,
    pub rclone: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Imported {
    pub preview: ImportPreview,
    pub added: usize,
    pub replaced: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub history: Option<HistoryCounts>,
    pub passwords: usize,
    pub rclone_remotes: usize,
    /// Cópia do estado anterior, feita antes de aplicar.
    pub safety_backup: PathBuf,
    pub warnings: Vec<String>,
}

/* ------------------------------- leitura do arquivo ------------------------------- */

struct Bundle {
    manifest: Manifest,
    config: Config,
    history: Option<Vec<u8>>,
    /// `None` = o arquivo não tem; `Some(None)` = tem, mas sem senha (ou senha errada não
    /// pedida); `Some(Some(_))` = lido.
    secrets: Option<Option<SecretsFile>>,
}

fn bad(msg: impl Into<String>) -> Error {
    Error::InvalidBackupFile(msg.into())
}

fn zip_bad(e: zip::result::ZipError) -> Error {
    bad(e.to_string())
}

fn read_entry(z: &mut zip::ZipArchive<std::fs::File>, name: &str) -> Result<Option<Vec<u8>>> {
    let mut f = match z.by_name(name) {
        Ok(f) => f,
        Err(zip::result::ZipError::FileNotFound) => return Ok(None),
        Err(e) => return Err(zip_bad(e)),
    };
    let mut buf = Vec::new();
    f.read_to_end(&mut buf)
        .map_err(|e| bad(format!("{name}: {e}")))?;
    Ok(Some(buf))
}

/// Lê o arquivo. Com `password`, abre também as senhas; senha errada é erro.
fn read_bundle(home: &Home, file: &Path, password: Option<&str>) -> Result<Bundle> {
    let f = std::fs::File::open(file).map_err(|e| Error::io(file, e))?;
    let mut z = zip::ZipArchive::new(f).map_err(|_| bad("não é um arquivo .axpbackup (zip)"))?;
    let manifest: Manifest = match read_entry(&mut z, "manifest.json")? {
        Some(b) => serde_json::from_slice(&b).map_err(|e| bad(format!("manifest.json: {e}")))?,
        None => return Err(bad("falta o manifest.json")),
    };
    if manifest.format > FORMAT {
        return Err(bad(format!(
            "formato {} é mais novo que o deste app ({FORMAT}); atualize o AxChemy",
            manifest.format
        )));
    }
    let raw = read_entry(&mut z, "config.json")?.ok_or_else(|| bad("falta o config.json"))?;
    let config = parse_config(home, &raw)?;
    let history = read_entry(&mut z, "history.db")?;
    let secrets = match read_entry(&mut z, "secrets.bin")? {
        None => None,
        Some(blob) => match password.filter(|p| !p.is_empty()) {
            Some(pw) => {
                let plain = open_secrets(&blob, pw)?;
                let s: SecretsFile =
                    serde_json::from_slice(&plain).map_err(|e| bad(format!("secrets: {e}")))?;
                Some(Some(s))
            }
            None => Some(None),
        },
    };
    Ok(Bundle {
        manifest,
        config,
        history,
        secrets,
    })
}

/// Interpreta o `config.json` do arquivo pelo mesmo caminho da pasta de dados, para que um
/// arquivo de versão antiga passe pelas mesmas conversões (`config::load`).
fn parse_config(home: &Home, raw: &[u8]) -> Result<Config> {
    let dir = scratch_dir(home, "import")?;
    let tmp = Home::at(&dir);
    std::fs::write(tmp.config_path(), raw).map_err(|e| Error::io(tmp.config_path(), e))?;
    let r = config::load(&tmp);
    let _ = std::fs::remove_dir_all(&dir);
    r.map_err(|e| bad(format!("config.json: {e}")))
}

/// Pasta temporária só nossa dentro de `<pasta de dados>\tmp`.
fn scratch_dir(home: &Home, tag: &str) -> Result<PathBuf> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = home
        .tmp_path()
        .join(format!("{tag}-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| Error::io(&dir, e))?;
    Ok(dir)
}

/* ------------------------------------ prévia ------------------------------------ */

fn json<T: Serialize>(v: &T) -> Value {
    serde_json::to_value(v).unwrap_or(Value::Null)
}

fn state_of<T: Serialize>(here: Option<&T>, there: &T) -> ItemState {
    match here {
        None => ItemState::New,
        Some(h) if json(h) == json(there) => ItemState::Same,
        Some(_) => ItemState::Different,
    }
}

fn action(state: ItemState, overwrite: bool) -> &'static str {
    match state {
        ItemState::New => "add",
        ItemState::Same => "keep",
        ItemState::Different if overwrite => "replace",
        ItemState::Different => "keep",
        ItemState::Blocked => "skip",
    }
}

fn section<T: Serialize>(
    name: &'static str,
    here: &[T],
    there: &[T],
    id: impl Fn(&T) -> String,
    overwrite: bool,
    mut extra: impl FnMut(&T, ItemState) -> (ItemState, Option<String>),
) -> SectionPreview {
    let items = there
        .iter()
        .map(|t| {
            let key = id(t);
            let base = state_of(here.iter().find(|h| id(h) == key), t);
            let (state, note) = extra(t, base);
            ItemPreview {
                id: key,
                state,
                action: action(state, overwrite),
                note,
            }
        })
        .collect();
    SectionPreview {
        section: name,
        items,
    }
}

fn same_path(a: &Path, b: &Path) -> bool {
    let n = |p: &Path| {
        p.to_string_lossy()
            .replace('\\', "/")
            .trim_end_matches('/')
            .to_lowercase()
    };
    n(a) == n(b)
}

fn preview(file: &Path, here: &Config, b: &Bundle, overwrite: bool) -> ImportPreview {
    let c = &b.config;
    let mut sections = Vec::new();
    sections.push(section(
        "projects",
        &here.projects,
        &c.projects,
        |p| p.id.clone(),
        overwrite,
        |p, st| {
            if st == ItemState::New
                && let Some(o) = here.projects.iter().find(|h| same_path(&h.path, &p.path))
            {
                return (
                    ItemState::Blocked,
                    Some(format!("mesma pasta do projeto '{}' daqui", o.id)),
                );
            }
            let note = (!p.path.exists())
                .then(|| format!("pasta {} não existe neste PC", p.path.display()));
            (st, note)
        },
    ));
    sections.push(section(
        "backends",
        &here.backends,
        &c.backends,
        |x| x.id.clone(),
        overwrite,
        |_, st| (st, None),
    ));
    sections.push(section(
        "remotes",
        &here.remotes,
        &c.remotes,
        |x| x.name.clone(),
        overwrite,
        |_, st| (st, None),
    ));
    sections.push(section(
        "repos",
        &here.repos,
        &c.repos,
        |x| x.id.clone(),
        overwrite,
        |_, st| (st, None),
    ));
    sections.push(section(
        "jobs",
        &here.jobs,
        &c.jobs,
        |x| x.id.clone(),
        overwrite,
        |_, st| (st, None),
    ));
    sections.push(section(
        "schedules",
        &here.schedules,
        &c.schedules,
        |x| x.id.clone(),
        overwrite,
        |_, st| match st {
            ItemState::New => (
                st,
                Some("chega desligado; ligue em Agendamentos para criar a tarefa".into()),
            ),
            // Trocar um agendamento daqui deixaria a tarefa do Windows diferente do cadastro.
            ItemState::Different => (
                ItemState::Blocked,
                Some("já existe aqui com outro horário; edite em Agendamentos".into()),
            ),
            s => (s, None),
        },
    ));
    let mut warnings = Vec::new();
    if matches!(b.secrets, Some(None)) {
        warnings.push(
            "o arquivo tem senhas e remotes criptografados; informe a senha para importá-los"
                .into(),
        );
    }
    let secrets = match &b.secrets {
        Some(Some(s)) => Some(SecretsPreview {
            restic: s.restic.keys().cloned().collect(),
            rclone: s.rclone.keys().cloned().collect(),
        }),
        _ => None,
    };
    ImportPreview {
        file: file.to_path_buf(),
        manifest: b.manifest.clone(),
        sections,
        history: None,
        secrets,
        warnings,
        cli: format!(
            "axp config import \"{}\"{}",
            file.display(),
            if overwrite { " --overwrite" } else { "" }
        ),
    }
}

/// Aplica a prévia sobre a configuração daqui. Devolve (acrescentados, trocados).
fn merge(here: &mut Config, there: &Config, p: &ImportPreview) -> (usize, usize) {
    fn apply<T: Clone>(
        list: &mut Vec<T>,
        from: &[T],
        items: &[ItemPreview],
        id: impl Fn(&T) -> String,
        mut adjust: impl FnMut(&mut T),
    ) -> (usize, usize) {
        let (mut added, mut replaced) = (0, 0);
        for it in items {
            let Some(src) = from.iter().find(|x| id(x) == it.id) else {
                continue;
            };
            let mut v = src.clone();
            adjust(&mut v);
            match it.action {
                "add" => {
                    list.push(v);
                    added += 1;
                }
                "replace" => {
                    if let Some(slot) = list.iter_mut().find(|x| id(x) == it.id) {
                        *slot = v;
                        replaced += 1;
                    }
                }
                _ => {}
            }
        }
        (added, replaced)
    }
    let get = |name: &str| {
        p.sections
            .iter()
            .find(|s| s.section == name)
            .map(|s| s.items.as_slice())
            .unwrap_or(&[])
    };
    let mut total = (0, 0);
    let mut add = |r: (usize, usize)| {
        total.0 += r.0;
        total.1 += r.1;
    };
    add(apply(
        &mut here.backends,
        &there.backends,
        get("backends"),
        |x| x.id.clone(),
        |_| {},
    ));
    add(apply(
        &mut here.remotes,
        &there.remotes,
        get("remotes"),
        |x| x.name.clone(),
        |_| {},
    ));
    add(apply(
        &mut here.repos,
        &there.repos,
        get("repos"),
        |x| x.id.clone(),
        |_| {},
    ));
    add(apply(
        &mut here.projects,
        &there.projects,
        get("projects"),
        |x| x.id.clone(),
        |_| {},
    ));
    add(apply(
        &mut here.jobs,
        &there.jobs,
        get("jobs"),
        |x| x.id.clone(),
        |_| {},
    ));
    add(apply(
        &mut here.schedules,
        &there.schedules,
        get("schedules"),
        |x| x.id.clone(),
        |s| s.enabled = false,
    ));
    total
}

/// Remotes que a configuração usa: os com ajustes no app e os dos repositórios e trabalhos.
fn used_remotes(c: &Config) -> Vec<String> {
    let mut v: Vec<String> = c.remotes.iter().map(|r| r.name.clone()).collect();
    v.extend(c.repos.iter().map(|r| r.remote.clone()));
    v.extend(c.jobs.iter().filter_map(|j| j.zip_remote.clone()));
    v.sort();
    v.dedup();
    v
}

/* ------------------------------------ Workspace ------------------------------------ */

impl Workspace {
    /// `axp config export`: grava o `.axpbackup` em `file` (não sobrescreve sem querer: o
    /// arquivo é criado ao lado e só então toma o nome final).
    pub async fn config_export(&self, file: &Path, opts: ExportOptions) -> Result<Exported> {
        let r = self.export_inner(file, &opts).await;
        let (status, detail) = match &r {
            Ok(e) => (
                ActivityStatus::Ok,
                format!(
                    "{} projetos, {} backends, {} repositórios{}{}",
                    e.manifest.counts.projects,
                    e.manifest.counts.backends,
                    e.manifest.counts.repos,
                    if e.manifest.has_history {
                        ", histórico"
                    } else {
                        ""
                    },
                    if e.manifest.has_secrets {
                        ", senhas"
                    } else {
                        ""
                    }
                ),
            ),
            Err(e) => (ActivityStatus::Error, e.to_string()),
        };
        let cli = export_cli(file, &opts);
        self.log(
            NewActivity {
                status,
                action: "config export".into(),
                detail,
                cli,
            },
            &now(),
        )
        .await;
        r
    }

    async fn export_inner(&self, file: &Path, opts: &ExportOptions) -> Result<Exported> {
        if let Some(pw) = &opts.secrets_password
            && pw.chars().count() < MIN_PASSWORD
        {
            return Err(Error::InvalidSetting(format!(
                "a senha do arquivo precisa ter pelo menos {MIN_PASSWORD} caracteres"
            )));
        }
        let c = config::load(&self.home)?;
        let mut warnings = Vec::new();
        let scratch = scratch_dir(&self.home, "export")?;
        let result = async {
            // Histórico: cópia consistente do banco.
            let history = if opts.history && self.home.db_path().exists() {
                let db = scratch.join("history.db");
                let store = ActivityStore::open(&self.home).await?;
                let r = store.export_to(&db).await;
                store.close().await;
                r?;
                Some(std::fs::read(&db).map_err(|e| Error::io(&db, e))?)
            } else {
                None
            };
            // Senhas e remotes, só se pedido.
            let secrets = match &opts.secrets_password {
                None => None,
                Some(_) => {
                    let mut s = SecretsFile::default();
                    let store = self.secret_store();
                    for r in &c.repos {
                        match store.get(&crate::service_backup::secret_key(&r.id)) {
                            Ok(Some(pw)) => {
                                s.restic.insert(r.id.clone(), pw);
                            }
                            Ok(None) => warnings.push(format!(
                                "repositório '{}' sem senha guardada neste PC",
                                r.id
                            )),
                            Err(e) => warnings.push(format!("senha de '{}': {e}", r.id)),
                        }
                    }
                    let wanted = used_remotes(&c);
                    if !wanted.is_empty() {
                        let r = self.rclone.clone();
                        match crate::service::blocking(move || crate::rclone::dump(&r)).await {
                            Ok(mut dump) => {
                                for name in &wanted {
                                    match dump.remove(name) {
                                        Some(o) => {
                                            s.rclone.insert(name.clone(), o);
                                        }
                                        None => warnings.push(format!(
                                            "remote '{name}' não está no rclone.conf"
                                        )),
                                    }
                                }
                            }
                            Err(e) => warnings.push(format!(
                                "remotes do rclone não entraram (rclone indisponível: {e})"
                            )),
                        }
                    }
                    Some(s)
                }
            };
            let manifest = Manifest {
                format: FORMAT,
                app_version: env!("CARGO_PKG_VERSION").into(),
                created_at: now(),
                machine: opts.machine.clone(),
                config_version: config::CONFIG_VERSION,
                counts: Counts::of(&c),
                has_history: history.is_some(),
                has_secrets: secrets.is_some(),
            };
            let tmp_file = scratch.join("out.axpbackup");
            write_bundle(
                &tmp_file,
                &manifest,
                &c,
                history.as_deref(),
                secrets.as_ref(),
                opts,
            )?;
            if let Some(dir) = file.parent().filter(|d| !d.as_os_str().is_empty()) {
                std::fs::create_dir_all(dir).map_err(|e| Error::io(dir, e))?;
            }
            // Copia e não move: a pasta temporária pode estar em outro disco.
            std::fs::copy(&tmp_file, file).map_err(|e| Error::io(file, e))?;
            let bytes = std::fs::metadata(file).map(|m| m.len()).unwrap_or(0);
            Ok(Exported {
                file: file.to_path_buf(),
                bytes,
                manifest,
                warnings: std::mem::take(&mut warnings),
                cli: export_cli(file, opts),
            })
        }
        .await;
        let _ = std::fs::remove_dir_all(&scratch);
        result
    }

    /// `axp config import` sem `--apply`: o que entraria, sem mudar nada.
    pub async fn config_inspect(
        &self,
        file: &Path,
        overwrite: bool,
        password: Option<&str>,
    ) -> Result<ImportPreview> {
        let b = read_bundle(&self.home, file, password)?;
        let here = config::load(&self.home)?;
        let mut p = preview(file, &here, &b, overwrite);
        if let Some(db) = &b.history {
            p.history = Some(self.count_history(db).await?);
        }
        Ok(p)
    }

    async fn count_history(&self, db: &[u8]) -> Result<HistoryCounts> {
        let dir = scratch_dir(&self.home, "history")?;
        let f = dir.join("history.db");
        let r = async {
            std::fs::write(&f, db).map_err(|e| Error::io(&f, e))?;
            ActivityStore::count_in(&f).await
        }
        .await;
        let _ = std::fs::remove_dir_all(&dir);
        r
    }

    /// `axp config import --apply`.
    pub async fn config_import(&self, file: &Path, opts: ImportOptions) -> Result<Imported> {
        let r = self.import_inner(file, &opts).await;
        let (status, detail) = match &r {
            Ok(i) => (
                ActivityStatus::Ok,
                format!(
                    "{} novos, {} trocados, {} senhas; cópia anterior em {}",
                    i.added,
                    i.replaced,
                    i.passwords,
                    i.safety_backup.display()
                ),
            ),
            Err(e) => (ActivityStatus::Error, e.to_string()),
        };
        self.log(
            NewActivity {
                status,
                action: "config import".into(),
                detail,
                cli: format!(
                    "axp config import \"{}\" --apply{}{}",
                    file.display(),
                    if opts.overwrite { " --overwrite" } else { "" },
                    if opts.history { "" } else { " --no-history" }
                ),
            },
            &now(),
        )
        .await;
        r
    }

    async fn import_inner(&self, file: &Path, opts: &ImportOptions) -> Result<Imported> {
        let b = read_bundle(&self.home, file, opts.password.as_deref())?;
        let mut here = config::load(&self.home)?;
        let mut p = preview(file, &here, &b, opts.overwrite);
        if let Some(db) = &b.history {
            p.history = Some(self.count_history(db).await?);
        }

        // Antes de mudar qualquer coisa: o estado atual vai para config-backups.
        let stamp = now().replace([':', '-'], "").replace('T', "_");
        let safety = self.home.root().join("config-backups").join(format!(
            "antes-de-importar_{}.{EXTENSION}",
            stamp.trim_end_matches('Z')
        ));
        self.export_inner(
            &safety,
            &ExportOptions {
                history: true,
                ..Default::default()
            },
        )
        .await?;

        let mut warnings = Vec::new();
        let (added, replaced) = merge(&mut here, &b.config, &p);
        config::save(&self.home, &here)?;

        // Senhas dos repositórios que entraram, foram trocados ou estão sem senha aqui.
        let mut passwords = 0;
        let mut rclone_remotes = 0;
        if let Some(Some(s)) = &b.secrets {
            let store = self.secret_store();
            let repos = p.sections.iter().find(|s| s.section == "repos");
            for (id, pw) in &s.restic {
                let it = repos.and_then(|r| r.items.iter().find(|i| &i.id == id));
                let key = crate::service_backup::secret_key(id);
                let missing_here = matches!(store.get(&key), Ok(None));
                let take = matches!(it.map(|i| i.action), Some("add" | "replace")) || missing_here;
                if take {
                    match store.set(&key, pw) {
                        Ok(()) => passwords += 1,
                        Err(e) => warnings.push(format!("senha de '{id}': {e}")),
                    }
                }
            }
            if !s.rclone.is_empty() {
                let r = self.rclone.clone();
                let remotes = s.rclone.clone();
                let overwrite = opts.overwrite;
                let out =
                    crate::service::blocking(move || Ok(import_rclone(&r, &remotes, overwrite)))
                        .await?;
                rclone_remotes = out.0;
                warnings.extend(out.1);
            }
        }

        let history = match (&b.history, opts.history) {
            (Some(db), true) => {
                let dir = scratch_dir(&self.home, "history")?;
                let f = dir.join("history.db");
                let r = async {
                    std::fs::write(&f, db).map_err(|e| Error::io(&f, e))?;
                    let store = ActivityStore::open(&self.home).await?;
                    let n = store.merge_from(&f).await;
                    store.close().await;
                    n
                }
                .await;
                let _ = std::fs::remove_dir_all(&dir);
                Some(r?)
            }
            _ => None,
        };

        Ok(Imported {
            preview: p,
            added,
            replaced,
            history,
            passwords,
            rclone_remotes,
            safety_backup: safety,
            warnings,
        })
    }
}

fn export_cli(file: &Path, opts: &ExportOptions) -> String {
    format!(
        "axp config export \"{}\"{}{}",
        file.display(),
        if opts.history { "" } else { " --no-history" },
        if opts.secrets_password.is_some() {
            " --with-secrets --password-file <arquivo>"
        } else {
            ""
        }
    )
}

fn write_bundle(
    path: &Path,
    manifest: &Manifest,
    c: &Config,
    history: Option<&[u8]>,
    secrets: Option<&SecretsFile>,
    opts: &ExportOptions,
) -> Result<()> {
    let f = std::fs::File::create(path).map_err(|e| Error::io(path, e))?;
    let mut z = zip::ZipWriter::new(f);
    let plain = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let err = |e: zip::result::ZipError| Error::io(path, std::io::Error::other(e.to_string()));
    let ioerr = |e: std::io::Error| Error::io(path, e);

    z.start_file("manifest.json", plain).map_err(err)?;
    z.write_all(pretty(manifest).as_bytes()).map_err(ioerr)?;
    z.start_file("config.json", plain).map_err(err)?;
    z.write_all(pretty(c).as_bytes()).map_err(ioerr)?;
    if let Some(db) = history {
        z.start_file("history.db", plain).map_err(err)?;
        z.write_all(db).map_err(ioerr)?;
    }
    if let (Some(s), Some(pw)) = (secrets, &opts.secrets_password) {
        let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        z.start_file("secrets.bin", stored).map_err(err)?;
        z.write_all(&seal_secrets(pretty(s).as_bytes(), pw)?)
            .map_err(ioerr)?;
    }
    z.finish().map_err(err)?;
    Ok(())
}

/* ------------------------------ senhas criptografadas ------------------------------ */

const MAGIC: &[u8; 6] = b"AXPS1\n";
const ROUNDS: u32 = 600_000;

fn derive(password: &str, salt: &[u8]) -> chacha20poly1305::Key {
    let mut key = [0u8; 32];
    pbkdf2::pbkdf2_hmac::<sha2::Sha256>(password.as_bytes(), salt, ROUNDS, &mut key);
    key.into()
}

/// `AXPS1\n` + sal (16) + nonce (12) + texto cifrado com etiqueta.
fn seal_secrets(plain: &[u8], password: &str) -> Result<Vec<u8>> {
    use chacha20poly1305::ChaCha20Poly1305;
    use chacha20poly1305::aead::rand_core::RngCore;
    use chacha20poly1305::aead::{Aead, AeadCore, KeyInit, OsRng};
    let mut salt = [0u8; 16];
    OsRng.fill_bytes(&mut salt);
    let cipher = ChaCha20Poly1305::new(&derive(password, &salt));
    let nonce = ChaCha20Poly1305::generate_nonce(&mut OsRng);
    let sealed = cipher
        .encrypt(&nonce, plain)
        .map_err(|_| Error::Secret("não foi possível cifrar as senhas".into()))?;
    let mut out = Vec::with_capacity(MAGIC.len() + 28 + sealed.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&sealed);
    Ok(out)
}

fn open_secrets(blob: &[u8], password: &str) -> Result<Vec<u8>> {
    use chacha20poly1305::aead::{Aead, KeyInit};
    use chacha20poly1305::{ChaCha20Poly1305, Nonce};
    let rest = blob
        .strip_prefix(MAGIC.as_slice())
        .filter(|r| r.len() > 28)
        .ok_or_else(|| bad("secrets.bin em formato desconhecido"))?;
    let (salt, rest) = rest.split_at(16);
    let (nonce, sealed) = rest.split_at(12);
    ChaCha20Poly1305::new(&derive(password, salt))
        .decrypt(Nonce::from_slice(nonce), sealed)
        .map_err(|_| Error::BackupFilePassword)
}

/// JSON bonito, com quebra de linha no fim.
fn pretty<T: Serialize + ?Sized>(v: &T) -> String {
    let mut s = serde_json::to_string_pretty(v).unwrap_or_default();
    s.push('\n');
    s
}

/// Cria (ou, com `overwrite`, atualiza) os remotes no `rclone.conf` com as opções como
/// estavam (`--no-obscure`: senhas já vêm cifradas pelo rclone). Nunca apaga remote.
fn import_rclone(
    r: &crate::rclone::RcloneRunner,
    remotes: &BTreeMap<String, BTreeMap<String, String>>,
    overwrite: bool,
) -> (usize, Vec<String>) {
    let mut warnings = Vec::new();
    let existing = match crate::rclone::dump(r) {
        Ok(d) => d,
        Err(e) => {
            warnings.push(format!("remotes do rclone não foram importados: {e}"));
            return (0, warnings);
        }
    };
    let mut n = 0;
    for (name, opts) in remotes {
        let Some(kind) = opts.get("type") else {
            warnings.push(format!("remote '{name}' sem tipo no arquivo"));
            continue;
        };
        let pairs: Vec<String> = opts
            .iter()
            .filter(|(k, _)| k.as_str() != "type")
            .map(|(k, v)| format!("{k}={v}"))
            .collect();
        let mut args: Vec<&str> = if existing.contains_key(name) {
            if !overwrite {
                continue;
            }
            vec!["config", "update", name.as_str()]
        } else {
            vec!["config", "create", name.as_str(), kind.as_str()]
        };
        args.extend(pairs.iter().map(String::as_str));
        args.extend(["--non-interactive", "--no-obscure"]);
        match r.ok(&args) {
            Ok(_) => n += 1,
            Err(e) => warnings.push(format!("remote '{name}': {e}")),
        }
    }
    (n, warnings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{fake_unreal_project, temp_dir, temp_home};

    async fn seed(ws: &Workspace, base: &Path) {
        let path = fake_unreal_project(base, "MeuJogo", Some("5.4"));
        let mut c = config::load(&ws.home).unwrap();
        c.projects.push(
            serde_json::from_value(serde_json::json!({
                "id": "meujogo", "name": "MeuJogo", "path": path,
                "uproject": "MeuJogo.uproject", "engine": "5.4",
                "code": { "branch": "main" }, "created_at": "2026-01-01T00:00:00Z"
            }))
            .unwrap(),
        );
        c.repos.push(
            serde_json::from_value(serde_json::json!({
                "id": "cofre", "remote": "nuvem", "path": "restic",
                "created_at": "2026-01-01T00:00:00Z"
            }))
            .unwrap(),
        );
        config::save(&ws.home, &c).unwrap();
        ws.secret_store()
            .set(
                &crate::service_backup::secret_key("cofre"),
                "senha-do-restic",
            )
            .unwrap();
        ws.log(
            NewActivity {
                status: ActivityStatus::Ok,
                action: "project add".into(),
                detail: "meujogo".into(),
                cli: "axp project add".into(),
            },
            "2026-01-01T10:00:00Z",
        )
        .await;
    }

    #[tokio::test]
    async fn exporta_e_importa_sem_apagar_nada() {
        let (_a, home_a) = temp_home();
        let d = temp_dir();
        let a = Workspace::new(home_a);
        seed(&a, d.path()).await;
        let file = d.path().join("saida").join("config.axpbackup");
        let e = a
            .config_export(
                &file,
                ExportOptions {
                    history: true,
                    secrets_password: Some("senha-forte-1".into()),
                    machine: Some("PC-A".into()),
                },
            )
            .await
            .unwrap();
        assert!(e.manifest.has_history && e.manifest.has_secrets);
        assert_eq!(e.manifest.counts.projects, 1);
        assert!(e.bytes > 0);

        // PC novo: já tem um backend próprio, que precisa continuar lá.
        let (_b, home_b) = temp_home();
        let b = Workspace::new(home_b);
        let mut c = config::load(&b.home).unwrap();
        c.backends.push(
            serde_json::from_value(serde_json::json!({
                "id": "daqui", "name": "Daqui", "kind": "local",
                "url": "file:///X:/Store/{repo}.git", "created_at": "2026-01-01T00:00:00Z"
            }))
            .unwrap(),
        );
        config::save(&b.home, &c).unwrap();

        // Sem senha: prévia mostra o que entra e avisa das senhas.
        let p = b.config_inspect(&file, false, None).await.unwrap();
        let projects = p.sections.iter().find(|s| s.section == "projects").unwrap();
        assert_eq!(projects.items[0].state, ItemState::New);
        assert!(p.secrets.is_none() && !p.warnings.is_empty());
        // O registro do próprio export entra depois da cópia do banco.
        assert_eq!(p.history.unwrap().activity, 1);

        // Senha errada é recusada.
        let err = b
            .config_inspect(&file, false, Some("errada-123"))
            .await
            .unwrap_err();
        assert_eq!(err.code(), "backup_file_password");

        let i = b
            .config_import(
                &file,
                ImportOptions {
                    overwrite: false,
                    history: true,
                    password: Some("senha-forte-1".into()),
                },
            )
            .await
            .unwrap();
        assert_eq!(i.added, 2, "projeto e repositório");
        assert_eq!(i.passwords, 1);
        assert!(i.safety_backup.is_file(), "cópia do estado anterior");
        let c = config::load(&b.home).unwrap();
        assert!(
            c.backends.iter().any(|x| x.id == "daqui"),
            "nada foi apagado"
        );
        assert!(c.projects.iter().any(|x| x.id == "meujogo"));
        assert_eq!(
            b.secret_store()
                .get(&crate::service_backup::secret_key("cofre"))
                .unwrap()
                .as_deref(),
            Some("senha-do-restic")
        );
        assert_eq!(i.history.unwrap().activity, 1);

        // De novo: tudo igual, nada entra; o histórico não duplica.
        let i2 = b
            .config_import(
                &file,
                ImportOptions {
                    history: true,
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!((i2.added, i2.replaced), (0, 0));
        assert_eq!(i2.history.unwrap().activity, 0);
    }

    #[tokio::test]
    async fn diferente_so_troca_com_substituir() {
        let (_a, home_a) = temp_home();
        let d = temp_dir();
        let a = Workspace::new(home_a.clone());
        seed(&a, d.path()).await;
        let file = d.path().join("c.axpbackup");
        a.config_export(&file, ExportOptions::default())
            .await
            .unwrap();

        let mut c = config::load(&home_a).unwrap();
        c.projects[0].name = "Nome Novo".into();
        config::save(&home_a, &c).unwrap();

        let p = a.config_inspect(&file, false, None).await.unwrap();
        let it = &p
            .sections
            .iter()
            .find(|s| s.section == "projects")
            .unwrap()
            .items[0];
        assert_eq!((it.state, it.action), (ItemState::Different, "keep"));
        let i = a
            .config_import(&file, ImportOptions::default())
            .await
            .unwrap();
        assert_eq!(i.replaced, 0);
        assert_eq!(config::load(&home_a).unwrap().projects[0].name, "Nome Novo");

        let i = a
            .config_import(
                &file,
                ImportOptions {
                    overwrite: true,
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(i.replaced, 1);
        assert_eq!(config::load(&home_a).unwrap().projects[0].name, "MeuJogo");
    }

    #[tokio::test]
    async fn recusa_arquivo_que_nao_e_backup() {
        let (_a, home) = temp_home();
        let d = temp_dir();
        let ws = Workspace::new(home);
        let f = d.path().join("x.axpbackup");
        std::fs::write(&f, b"nada a ver").unwrap();
        assert_eq!(
            ws.config_inspect(&f, false, None).await.unwrap_err().code(),
            "invalid_backup_file"
        );
        let short = ws
            .config_export(
                &d.path().join("y.axpbackup"),
                ExportOptions {
                    secrets_password: Some("curta".into()),
                    ..Default::default()
                },
            )
            .await
            .unwrap_err();
        assert_eq!(short.code(), "invalid_setting");
    }
}
