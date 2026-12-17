//! Ações da tela do projeto no workspace (spec 009). Mesmo contrato da CLI e do app.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::activity::{Activity, ActivityStatus, NewActivity};
use crate::config;
use crate::error::Result;
use crate::lfs;
use crate::project::{self, Project};
use crate::project_ops::{self, Commit, IntegrityReport, SyncOutcome, SyncPlan, VersionRestore};
use crate::service::{Workspace, blocking, now};

#[derive(Debug, Clone, Serialize)]
pub struct ProjectHistory {
    pub git_repo: bool,
    pub commits: Vec<Commit>,
    /// Atividades do app que mencionam o projeto, mais recentes primeiro.
    pub activity: Vec<Activity>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Done<T> {
    #[serde(flatten)]
    pub result: T,
    pub cli: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

fn quote(p: &Path) -> String {
    let s = p.display().to_string();
    if s.contains(' ') {
        format!("\"{s}\"")
    } else {
        s
    }
}

impl Workspace {
    fn project_and_url(&self, id: &str) -> Result<(Project, Option<String>)> {
        let c = config::load(&self.home)?;
        let p = project::get(&c, id)?.clone();
        let url = lfs::read_lfsconfig(&p.path)?.url;
        Ok((p, url))
    }

    /// Pasta do projeto, se existir (Abrir pasta).
    pub fn project_folder(&self, id: &str) -> Result<PathBuf> {
        let c = config::load(&self.home)?;
        project_ops::existing_folder(project::get(&c, id)?)
    }

    /// `axp project check`: só leitura.
    pub async fn project_check(&self, id: &str, sha: bool) -> Result<Done<IntegrityReport>> {
        let (p, url) = self.project_and_url(id)?;
        let git = self.git.clone();
        let path = p.path.clone();
        let r = blocking(move || project_ops::check_integrity(&git, &path, url.as_deref(), sha))
            .await?;
        let cli = format!(
            "axp project check {id}{}",
            if sha { "" } else { " --quick" }
        );
        let warning = self
            .log(
                NewActivity {
                    status: if r.ok {
                        ActivityStatus::Ok
                    } else {
                        ActivityStatus::Error
                    },
                    action: "project check".into(),
                    detail: format!("{} · {}", p.name, r.summary),
                    cli: cli.clone(),
                },
                &now(),
            )
            .await;
        Ok(Done {
            result: r,
            cli,
            warning,
        })
    }

    fn need_url(p: &Project, url: Option<String>) -> Result<String> {
        url.ok_or_else(|| crate::error::Error::Git {
            command: "git lfs push".into(),
            message: format!(
                "o projeto {} não tem .lfsconfig: aplique um backend na aba LFS antes de sincronizar",
                p.name
            ),
        })
    }

    /// `axp project sync --dry-run`: o que Sincronizar faria.
    pub async fn project_sync_plan(&self, id: &str) -> Result<SyncPlan> {
        let (p, url) = self.project_and_url(id)?;
        let url = Self::need_url(&p, url)?;
        let git = self.git.clone();
        blocking(move || project_ops::sync_plan(&git, &p.path, &url)).await
    }

    /// `axp project sync`: envia os objetos LFS ao backend e confere.
    pub async fn project_sync(&self, id: &str) -> Result<Done<SyncOutcome>> {
        let (p, url) = self.project_and_url(id)?;
        let url = Self::need_url(&p, url)?;
        let git = self.git.clone();
        let path = p.path.clone();
        let cli = format!("axp project sync {id}");
        let at = now();
        let r = blocking(move || project_ops::sync(&git, &path, &url)).await;
        let (status, detail) = match &r {
            Ok(o) => (ActivityStatus::Ok, format!("{} · {}", p.name, o.message)),
            Err(e) => (ActivityStatus::Error, format!("{} · {e}", p.name)),
        };
        let warning = self
            .log(
                NewActivity {
                    status,
                    action: "project sync".into(),
                    detail,
                    cli: cli.clone(),
                },
                &at,
            )
            .await;
        Ok(Done {
            result: r?,
            cli,
            warning,
        })
    }

    /// `axp project history`: commits recentes e atividades do app sobre o projeto.
    pub async fn project_history(&self, id: &str, limit: u32) -> Result<ProjectHistory> {
        let c = config::load(&self.home)?;
        let p = project::get(&c, id)?.clone();
        let git = self.git.clone();
        let path = p.path.clone();
        let (git_repo, commits) = blocking(move || {
            if lfs::is_own_repo(&git, &path)? {
                Ok((true, project_ops::commits(&git, &path, limit)?))
            } else {
                Ok((false, Vec::new()))
            }
        })
        .await?;
        let activity = self
            .activity(1000)
            .await?
            .into_iter()
            .filter(|a| project_ops::mentions(&p, &a.cli, &a.detail))
            .take(limit as usize)
            .collect();
        Ok(ProjectHistory {
            git_repo,
            commits,
            activity,
        })
    }

    /// `axp project restore`: versão em pasta nova, conferida por SHA-256.
    pub async fn project_restore(
        &self,
        id: &str,
        rev: &str,
        dest: &Path,
    ) -> Result<Done<VersionRestore>> {
        let (p, url) = self.project_and_url(id)?;
        let git = self.git.clone();
        let cli = format!("axp project restore {id} --rev {rev} --to {}", quote(dest));
        let at = now();
        let (pp, r2, d2) = (p.clone(), rev.to_string(), dest.to_path_buf());
        let r = blocking(move || project_ops::restore_version(&git, &pp, url.as_deref(), &r2, &d2))
            .await;
        let (status, detail) = match &r {
            Ok(o) => (
                ActivityStatus::Ok,
                format!(
                    "{} · {} em {} · {} objetos LFS conferidos",
                    p.name,
                    lfs::short(&o.commit),
                    o.dest.display(),
                    o.objects
                ),
            ),
            Err(e) => (ActivityStatus::Error, format!("{} · {e}", p.name)),
        };
        let warning = self
            .log(
                NewActivity {
                    status,
                    action: "project restore".into(),
                    detail,
                    cli: cli.clone(),
                },
                &at,
            )
            .await;
        Ok(Done {
            result: r?,
            cli,
            warning,
        })
    }

    /// `axp project agents`: texto para o AGENTS.md (o app copia; nada é gravado).
    pub fn project_agents(&self, id: &str) -> Result<String> {
        let (p, url) = self.project_and_url(id)?;
        Ok(project_ops::agents_instructions(&p, url.as_deref()))
    }
}
