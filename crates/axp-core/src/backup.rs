//! Repositórios Restic e trabalhos de backup (spec 005, D-024 a D-027).
//!
//! Camadas:
//! 1. Store LFS local (a origem; só estado).
//! 2. Restic do store LFS local → repositório num remote.
//! 3. Pasta do projeto → repositório Restic ou Zip por dia num remote.

use serde::{Deserialize, Serialize};

use crate::config::Config;
use crate::error::{Error, Result};
use crate::project::validate_id;
use crate::restic::Retention;

/// Exclusões padrão da camada 3 (os binários LFS vão pela camada 2).
pub const DEFAULT_EXCLUDES: &[&str] = &[
    "DerivedDataCache",
    "Intermediate",
    "Binaries",
    "Saved",
    ".git/lfs",
];

/// Amostra padrão do `restic check --read-data-subset`.
pub const DEFAULT_CHECK_SUBSET: &str = "5%";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoSettings {
    pub id: String,
    /// Remote do rclone onde o repositório fica.
    pub remote: String,
    /// Pasta dentro da pasta raiz do remote.
    pub path: String,
    /// `--cache-dir`; ausente = padrão do app (D-025).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_dir: Option<String>,
    #[serde(default)]
    pub retention: Retention,
    /// Liberar `forget --prune` (D-027). Desligado por padrão.
    #[serde(default)]
    pub allow_prune: bool,
    #[serde(default = "default_subset")]
    pub check_subset: String,
    pub created_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_check: Option<LastCheck>,
}

fn default_subset() -> String {
    DEFAULT_CHECK_SUBSET.into()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastCheck {
    pub at: String,
    pub ok: bool,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JobFormat {
    Restic,
    Zip,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum JobSource {
    /// Camada 2: store de um backend LFS local.
    Store { backend: String },
    /// Camada 3: pasta de um projeto.
    Project { project: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupJob {
    pub id: String,
    pub source: JobSource,
    pub format: JobFormat,
    /// Repositório (formato Restic).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    /// Remote e pasta (formato Zip).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zip_remote: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zip_path: Option<String>,
    #[serde(default)]
    pub excludes: Vec<String>,
    pub created_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_run: Option<LastRun>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastRun {
    pub at: String,
    pub ok: bool,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<String>,
    #[serde(default)]
    pub files: u64,
    /// Bytes enviados.
    #[serde(default)]
    pub bytes: u64,
}

impl BackupJob {
    pub fn layer(&self) -> u8 {
        match self.source {
            JobSource::Store { .. } => 2,
            JobSource::Project { .. } => 3,
        }
    }

    /// Tags gravadas em cada snapshot deste trabalho.
    pub fn tags(&self) -> Vec<String> {
        let mut t = vec![
            "axp".to_string(),
            format!("camada:{}", self.layer()),
            format!("job:{}", self.id),
        ];
        match &self.source {
            JobSource::Store { backend } => t.push(format!("backend:{backend}")),
            JobSource::Project { project } => t.push(format!("projeto:{project}")),
        }
        t
    }
}

/// Entrada de `axp backup repo add`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewRepo {
    pub id: String,
    pub remote: String,
    pub path: String,
    /// Senha (nunca registrada em lugar nenhum além do cofre).
    #[serde(default)]
    pub password: String,
    /// Criar com `restic init` (senão, abre um existente).
    #[serde(default)]
    pub init: bool,
    #[serde(default)]
    pub cache_dir: Option<String>,
}

impl std::fmt::Display for NewRepo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({}:{})", self.id, self.remote, self.path)
    }
}

/// Entrada de `axp backup job add`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewJob {
    pub id: Option<String>,
    pub source: JobSource,
    pub format: JobFormat,
    #[serde(default)]
    pub repo: Option<String>,
    #[serde(default)]
    pub zip_remote: Option<String>,
    #[serde(default)]
    pub zip_path: Option<String>,
    /// `None` = exclusões padrão (camada 3) ou nenhuma (camada 2).
    #[serde(default)]
    pub excludes: Option<Vec<String>>,
}

pub fn validate_path(p: &str) -> Result<()> {
    let p = p.trim();
    if p.is_empty() {
        return Err(Error::InvalidBackupRepo(
            "informe a pasta do repositório".into(),
        ));
    }
    if p.contains(':') || p.split(['/', '\\']).any(|s| s == "..") {
        return Err(Error::InvalidBackupRepo(format!(
            "pasta '{p}' inválida (sem ':' nem '..')"
        )));
    }
    Ok(())
}

pub fn validate_subset(s: &str) -> Result<()> {
    let ok = s
        .strip_suffix('%')
        .and_then(|n| n.parse::<f64>().ok())
        .is_some_and(|n| n > 0.0 && n <= 100.0)
        || s.split_once('/').is_some_and(|(a, b)| {
            matches!((a.parse::<u32>(), b.parse::<u32>()), (Ok(a), Ok(b)) if a >= 1 && a <= b)
        });
    if ok {
        Ok(())
    } else {
        Err(Error::InvalidBackupRepo(format!(
            "amostra '{s}' inválida; use 5% ou 1/10"
        )))
    }
}

pub fn validate_new_repo(c: &Config, r: &NewRepo) -> Result<()> {
    validate_id(&r.id)?;
    validate_path(&r.path)?;
    if r.remote.trim().is_empty() {
        return Err(Error::InvalidBackupRepo("informe o remote".into()));
    }
    if r.password.is_empty() {
        return Err(Error::InvalidBackupRepo(
            "informe a senha do repositório".into(),
        ));
    }
    if c.repos.iter().any(|x| x.id == r.id) {
        return Err(Error::DuplicateBackupRepo(r.id.clone()));
    }
    Ok(())
}

pub fn default_job_id(source: &JobSource) -> String {
    match source {
        JobSource::Store { backend } => format!("lfs-{backend}"),
        JobSource::Project { project } => format!("proj-{project}"),
    }
}

/// Valida o trabalho contra a config e devolve o `BackupJob` pronto (sem `created_at`).
pub fn build_job(c: &Config, n: &NewJob, at: &str) -> Result<BackupJob> {
    let id =
        n.id.clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| default_job_id(&n.source));
    validate_id(&id)?;
    if c.jobs.iter().any(|j| j.id == id) {
        return Err(Error::InvalidJob(format!("já existe um trabalho '{id}'")));
    }
    let excludes = match &n.source {
        JobSource::Store { backend } => {
            let b = c
                .backends
                .iter()
                .find(|b| &b.id == backend)
                .ok_or_else(|| Error::BackendNotFound(backend.clone()))?;
            if b.local_path().is_none() {
                return Err(Error::InvalidJob(format!(
                    "o backend '{backend}' não é um store local; a camada 2 copia só stores locais"
                )));
            }
            if n.format == JobFormat::Zip {
                return Err(Error::InvalidJob(
                    "a camada 2 (store LFS) só usa o formato Restic".into(),
                ));
            }
            n.excludes.clone().unwrap_or_default()
        }
        JobSource::Project { project } => {
            if !c.projects.iter().any(|p| &p.id == project) {
                return Err(Error::ProjectNotFound(project.clone()));
            }
            n.excludes
                .clone()
                .unwrap_or_else(|| DEFAULT_EXCLUDES.iter().map(|s| s.to_string()).collect())
        }
    };
    let excludes: Vec<String> = excludes
        .into_iter()
        .map(|e| e.trim().to_string())
        .filter(|e| !e.is_empty())
        .collect();
    let (repo, zip_remote, zip_path) = match n.format {
        JobFormat::Restic => {
            let r = n
                .repo
                .clone()
                .filter(|r| !r.trim().is_empty())
                .ok_or_else(|| Error::InvalidJob("informe o repositório (--repo)".into()))?;
            if !c.repos.iter().any(|x| x.id == r) {
                return Err(Error::BackupRepoNotFound(r));
            }
            (Some(r), None, None)
        }
        JobFormat::Zip => {
            let r = n
                .zip_remote
                .clone()
                .filter(|r| !r.trim().is_empty())
                .ok_or_else(|| {
                    Error::InvalidJob("informe o remote do Zip (--zip-remote)".into())
                })?;
            let p = n
                .zip_path
                .clone()
                .map(|p| p.trim().trim_matches(['/', '\\']).to_string())
                .filter(|p| !p.is_empty());
            if let Some(p) = &p {
                validate_path(p).map_err(|_| Error::InvalidJob(format!("pasta '{p}' inválida")))?;
            }
            (None, Some(r), p)
        }
    };
    Ok(BackupJob {
        id,
        source: n.source.clone(),
        format: n.format,
        repo,
        zip_remote,
        zip_path,
        excludes,
        created_at: at.to_string(),
        last_run: None,
    })
}

/// Nome do Zip do dia: `<projeto>-AAAA-MM-DD.zip`.
pub fn zip_name(project: &str, date: &str) -> String {
    format!("{project}-{date}.zip")
}

/// Uma exclusão casa este caminho relativo (`/` como separador)?
/// Mesma ideia do restic: sem `/`, casa qualquer componente; com `/`, casa o começo de qualquer
/// sufixo do caminho.
pub fn excluded(rel: &str, excludes: &[String]) -> bool {
    let parts: Vec<&str> = rel.split('/').filter(|s| !s.is_empty()).collect();
    excludes.iter().any(|e| {
        let pat: Vec<&str> = e.split(['/', '\\']).filter(|s| !s.is_empty()).collect();
        if pat.is_empty() {
            return false;
        }
        (0..parts.len()).any(|i| {
            parts.len() - i >= pat.len()
                && pat
                    .iter()
                    .zip(&parts[i..])
                    .all(|(p, s)| p.eq_ignore_ascii_case(s))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ex() -> Vec<String> {
        DEFAULT_EXCLUDES.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn exclusoes_padrao() {
        let e = ex();
        assert!(excluded("Saved", &e));
        assert!(excluded("Saved/Logs/x.log", &e));
        assert!(excluded("Plugins/P/Intermediate/z", &e));
        assert!(excluded(".git/lfs/objects/o", &e));
        assert!(!excluded(".git/HEAD", &e));
        assert!(!excluded("Content/Mapa.umap", &e));
        assert!(!excluded("Content/SavedGames/x", &e));
    }

    #[test]
    fn amostra_do_check() {
        for ok in ["5%", "100%", "0.5%", "1/10"] {
            validate_subset(ok).unwrap();
        }
        for bad in ["0%", "101%", "5", "0/3", "4/3", "x%"] {
            assert!(validate_subset(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn pasta_do_repositorio() {
        validate_path("restic/axchemy").unwrap();
        assert!(validate_path("").is_err());
        assert!(validate_path("../fora").is_err());
        assert!(validate_path("C:/x").is_err());
    }
}
