//! Configuração versionada em `<home>/config.json` (DECISIONS D-007).
//!
//! - Ausente: configuração vazia.
//! - v1 (spec 002) e v2 (spec 003): lidas normalmente e regravadas como a versão atual
//!   na próxima gravação (D-014, D-019).
//! - Versão maior que a suportada: erro, nada é sobrescrito.
//! - Gravação atômica (arquivo temporário + rename), UTF-8 sem BOM, LF.

use std::io::Write;

use serde::{Deserialize, Serialize};

use crate::backend::Backend;
use crate::error::{Error, Result};
use crate::home::Home;
use crate::project::Project;
use crate::remote::RemoteSettings;

pub const CONFIG_VERSION: u32 = 9;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {
    pub version: u32,
    #[serde(default)]
    pub projects: Vec<Project>,
    #[serde(default)]
    pub backends: Vec<Backend>,
    /// Configurações do app por remote do rclone (spec 004, D-019).
    #[serde(default)]
    pub remotes: Vec<RemoteSettings>,
    /// Repositórios Restic (spec 005, D-024).
    #[serde(default)]
    pub repos: Vec<crate::backup::RepoSettings>,
    /// Trabalhos de backup das camadas 2 e 3 (spec 005, D-024).
    #[serde(default)]
    pub jobs: Vec<crate::backup::BackupJob>,
    /// Agendamentos (spec 006, D-029).
    #[serde(default)]
    pub schedules: Vec<crate::schedule::Schedule>,
    /// Ajustes do app: senhas, agendador, `axp.exe` (spec 007, D-034).
    #[serde(default)]
    pub settings: crate::settings::AppSettings,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            version: CONFIG_VERSION,
            projects: Vec::new(),
            backends: Vec::new(),
            remotes: Vec::new(),
            repos: Vec::new(),
            jobs: Vec::new(),
            schedules: Vec::new(),
            settings: Default::default(),
        }
    }
}

const BOM: &[u8] = b"\xEF\xBB\xBF";

/// Remove o BOM UTF-8 se um editor tiver gravado com ele.
pub(crate) fn strip_bom(bytes: &[u8]) -> &[u8] {
    bytes.strip_prefix(BOM).unwrap_or(bytes)
}

pub fn load(home: &Home) -> Result<Config> {
    let path = home.config_path();
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Config::default()),
        Err(e) => return Err(Error::io(&path, e)),
    };
    let bytes = strip_bom(&bytes);

    // Confere a versão antes de interpretar o resto.
    let raw: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|source| Error::ConfigParse {
            path: path.clone(),
            source,
        })?;
    let found = raw.get("version").and_then(|v| v.as_u64()).unwrap_or(0);
    if found > u64::from(CONFIG_VERSION) {
        return Err(Error::ConfigVersion {
            path,
            found,
            supported: CONFIG_VERSION,
        });
    }

    let mut config: Config =
        serde_json::from_value(raw).map_err(|source| Error::ConfigParse { path, source })?;
    // Até a v6 o remoto do código era `dono/nome` (só GitHub); vira URL (D-036).
    if found < 7 {
        for p in &mut config.projects {
            p.code.remote = p
                .code
                .remote
                .take()
                .map(|r| crate::project::migrate_legacy_remote(&r));
        }
    }
    // Até a v7 cada backend era um único repositório; vira pasta/servidor compartilhado e
    // os projetos ligados a ele guardam o nome do repositório que já usavam (D-040).
    if found < 8 {
        for b in &mut config.backends {
            if let Some(repo) = crate::backend::share_legacy(b) {
                for p in &mut config.projects {
                    if let Some(l) = p.lfs.as_mut().filter(|l| l.backend == b.id) {
                        l.repo.get_or_insert_with(|| repo.clone());
                    }
                }
            }
        }
    }
    // Up to v8 every project was an Unreal project; from v9 on the kind is explicit (D-049).
    // A project with a `.uproject` is always Unreal.
    for p in &mut config.projects {
        if p.uproject.is_some() {
            p.kind = crate::project::ProjectKind::Unreal;
        }
    }
    // Versões antigas só ganharam campos novos com padrão; passam a valer como a atual.
    config.version = CONFIG_VERSION;
    Ok(config)
}

pub fn save(home: &Home, config: &Config) -> Result<()> {
    home.ensure()?;
    let path = home.config_path();
    let tmp = path.with_extension("json.tmp");

    let mut text = serde_json::to_string_pretty(config).map_err(|source| Error::ConfigParse {
        path: path.clone(),
        source,
    })?;
    text.push('\n');

    {
        let mut f = std::fs::File::create(&tmp).map_err(|e| Error::io(&tmp, e))?;
        f.write_all(text.as_bytes())
            .map_err(|e| Error::io(&tmp, e))?;
        f.sync_all().map_err(|e| Error::io(&tmp, e))?;
    }
    // No Windows, rename substitui o destino (MoveFileEx com REPLACE_EXISTING).
    std::fs::rename(&tmp, &path).map_err(|e| Error::io(&path, e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::temp_home;

    #[test]
    fn ausente_vira_config_vazia() {
        let (_d, home) = temp_home();
        let c = load(&home).unwrap();
        assert_eq!(c, Config::default());
    }

    #[test]
    fn salva_e_le_de_volta_sem_bom_e_com_lf() {
        let (_d, home) = temp_home();
        save(&home, &Config::default()).unwrap();
        let bytes = std::fs::read(home.config_path()).unwrap();
        assert!(!bytes.starts_with(BOM));
        assert!(!bytes.contains(&b'\r'));
        assert!(bytes.ends_with(b"\n"));
        assert_eq!(load(&home).unwrap(), Config::default());
        assert!(!home.config_path().with_extension("json.tmp").exists());
    }

    #[test]
    fn aceita_arquivo_com_bom() {
        let (_d, home) = temp_home();
        home.ensure().unwrap();
        let mut bytes = BOM.to_vec();
        bytes.extend_from_slice(br#"{"version":2,"projects":[]}"#);
        std::fs::write(home.config_path(), bytes).unwrap();
        assert_eq!(load(&home).unwrap(), Config::default());
    }

    #[test]
    fn versao_futura_e_erro_e_nao_sobrescreve() {
        let (_d, home) = temp_home();
        home.ensure().unwrap();
        let original = br#"{"version":99,"projects":[]}"#;
        std::fs::write(home.config_path(), original).unwrap();
        let err = load(&home).unwrap_err();
        assert_eq!(err.code(), "config_version");
        assert_eq!(std::fs::read(home.config_path()).unwrap(), original);
    }

    #[test]
    fn v1_e_lida_e_regravada_como_atual() {
        let (_d, home) = temp_home();
        home.ensure().unwrap();
        let v1 = br#"{"version":1,"projects":[{"id":"meujogo","name":"MeuJogo","path":"X:\\p","uproject":"MeuJogo.uproject","code":{"branch":"main"},"created_at":"2026-12-15T18:00:00Z"}]}"#;
        std::fs::write(home.config_path(), v1).unwrap();
        let c = load(&home).unwrap();
        assert_eq!(c.version, CONFIG_VERSION);
        assert_eq!(c.projects.len(), 1);
        assert!(c.projects[0].lfs.is_none());
        assert_eq!(c.projects[0].kind, crate::project::ProjectKind::Unreal);
        assert!(c.backends.is_empty());
        save(&home, &c).unwrap();
        let text = std::fs::read_to_string(home.config_path()).unwrap();
        assert!(text.contains("\"version\": 9"), "{text}");
        assert!(text.contains("\"kind\": \"unreal\""), "{text}");
        assert!(text.contains("\"backends\": []"), "{text}");
        assert!(text.contains("\"remotes\": []"), "{text}");
        assert!(text.contains("\"repos\": []"), "{text}");
        assert!(text.contains("\"jobs\": []"), "{text}");
        assert!(text.contains("\"schedules\": []"), "{text}");
    }

    #[test]
    fn v7_backend_de_repositorio_unico_vira_store_compartilhado() {
        let (_d, home) = temp_home();
        home.ensure().unwrap();
        let v7 = br#"{"version":7,"projects":[{"id":"jogo","name":"OutroJogo","path":"X:\\p","uproject":"OutroJogo.uproject","code":{"branch":"main"},"created_at":"2026-12-15T18:00:00Z","lfs":{"backend":"casa"}}],"backends":[{"id":"casa","name":"Store local","kind":"local","url":"file:///X:/LFSStore/OutroJogo.git","created_at":"2026-12-15T18:00:00Z"}]}"#;
        std::fs::write(home.config_path(), v7).unwrap();
        let c = load(&home).unwrap();
        assert_eq!(c.backends[0].url, "file:///X:/LFSStore/{repo}.git");
        let l = c.projects[0].lfs.as_ref().unwrap();
        assert_eq!(
            (l.backend.as_str(), l.repo.as_deref()),
            ("casa", Some("OutroJogo"))
        );
        // O projeto continua apontando para o mesmo repositório de antes.
        assert_eq!(
            crate::backend::project_url(&c, &c.projects[0]).as_deref(),
            Some("file:///X:/LFSStore/OutroJogo.git")
        );
    }

    #[test]
    fn v6_com_dono_nome_vira_url_do_remoto() {
        let (_d, home) = temp_home();
        home.ensure().unwrap();
        let v6 = br#"{"version":6,"projects":[{"id":"meujogo","name":"MeuJogo","path":"X:\\p","uproject":"MeuJogo.uproject","code":{"repo":"dono/meujogo","branch":"main"},"created_at":"2026-12-15T18:00:00Z"},{"id":"b","name":"B","path":"X:\\b","uproject":"B.uproject","code":{"repo":"git@git.local:b.git","branch":"main"},"created_at":"2026-12-15T18:00:00Z"}]}"#;
        std::fs::write(home.config_path(), v6).unwrap();
        let c = load(&home).unwrap();
        assert_eq!(
            c.projects[0].code.remote.as_deref(),
            Some("https://github.com/dono/meujogo.git")
        );
        assert_eq!(
            c.projects[1].code.remote.as_deref(),
            Some("git@git.local:b.git")
        );
        save(&home, &c).unwrap();
        let text = std::fs::read_to_string(home.config_path()).unwrap();
        assert!(
            text.contains("\"remote\": \"https://github.com/dono/meujogo.git\""),
            "{text}"
        );
        assert!(!text.contains("\"repo\":"), "{text}");
    }

    #[test]
    fn json_corrompido_e_erro() {
        let (_d, home) = temp_home();
        home.ensure().unwrap();
        std::fs::write(home.config_path(), b"{ nao e json").unwrap();
        assert_eq!(load(&home).unwrap_err().code(), "config_parse");
    }
}
