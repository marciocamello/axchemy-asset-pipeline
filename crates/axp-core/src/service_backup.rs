//! `Workspace`: backups com Restic (spec 005). Senhas só no cofre (D-025) e no ambiente do
//! processo do restic; histórico com o comando `axp` equivalente, sem senhas.

use std::path::{Path, PathBuf};
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::activity::{ActivityStatus, ActivityStore, NewActivity};
use crate::backup::{
    self, BackupJob, JobFormat, JobSource, LastCheck, LastRun, NewJob, NewRepo, RepoSettings,
};
use crate::config;
use crate::error::{Error, ErrorInfo, Result};
use crate::rclone::{self, RemoteView};
use crate::remote::{TokenState, human};
use crate::restic::{
    BackupSummary, ForgetGroup, ProgressFn, Repo, ResticRunner, Retention, Snapshot,
};
use crate::secrets::SecretStoreInfo;
use crate::service::{Workspace, blocking, now};
use crate::service_remote::{join_dest, quote};
use crate::zipper::{self, ZipCount};

#[derive(Debug, Clone, Serialize)]
pub struct BackupInfo {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restic: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorInfo>,
    pub secrets: SecretStoreInfo,
    /// Cache padrão do app; `None` = o padrão do restic.
    pub cache_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RepoView {
    #[serde(flatten)]
    pub settings: RepoSettings,
    /// `rclone:<remote>:<raiz>/<pasta>`.
    pub location: String,
    pub password_saved: bool,
    /// Cache em uso (`None` = padrão do restic).
    pub cache: Option<PathBuf>,
    /// Trabalhos que usam este repositório.
    pub jobs: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RepoDone {
    pub repo: RepoView,
    pub cli: String,
    /// Criado agora com `restic init`.
    pub initialized: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RepoUpdate {
    pub id: String,
    #[serde(default)]
    pub retention: Option<Retention>,
    #[serde(default)]
    pub allow_prune: Option<bool>,
    #[serde(default)]
    pub check_subset: Option<String>,
    /// `Some("")` volta ao cache padrão.
    #[serde(default)]
    pub cache_dir: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct JobView {
    #[serde(flatten)]
    pub job: BackupJob,
    pub layer: u8,
    /// "Store LFS casa" / "Projeto OutroJogo".
    pub source_label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_path: Option<PathBuf>,
    /// "repo gdrive-restic" / "gdrive:AxChemyBackups/zips".
    pub dest_label: String,
    pub cli: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct JobDone {
    pub job: JobView,
    pub cli: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RunDone {
    pub job: String,
    pub format: JobFormat,
    pub dry_run: bool,
    /// Zip do dia já existia: nada foi enviado.
    pub skipped: bool,
    pub files: u64,
    /// Bytes lidos na origem.
    pub bytes_processed: u64,
    /// Bytes enviados ao remote.
    pub bytes_sent: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<String>,
    pub dest: String,
    pub message: String,
    pub cli: String,
    pub seconds: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SnapshotFilter {
    #[serde(default)]
    pub project: Option<String>,
    #[serde(default)]
    pub layer: Option<u8>,
    #[serde(default)]
    pub job: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CheckDone {
    pub ok: bool,
    pub num_errors: u64,
    pub subset: String,
    pub message: String,
    pub seconds: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct RestoreDone {
    pub snapshot: String,
    pub target: PathBuf,
    pub files: u64,
    pub bytes: u64,
    pub cli: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RestoreTest {
    pub snapshot: String,
    pub ok: bool,
    pub files: u64,
    pub bytes: u64,
    pub expected_files: u64,
    pub expected_bytes: u64,
    pub message: String,
    pub seconds: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ForgetDone {
    pub applied: bool,
    pub retention: String,
    pub keep: usize,
    pub remove: usize,
    pub groups: Vec<ForgetGroup>,
    pub cli: String,
}

pub(crate) fn secret_key(repo: &str) -> String {
    format!("restic/{repo}")
}

fn today(at: &str) -> String {
    at.get(..10).unwrap_or(at).to_string()
}

fn ensure_usable(v: &RemoteView) -> Result<()> {
    if v.token.state == TokenState::Expired {
        return Err(Error::TokenExpired(v.name.clone()));
    }
    Ok(())
}

/// Conta os bytes escritos (Zip enviado ao `rclone rcat`).
struct Counting<'a> {
    inner: &'a mut dyn std::io::Write,
    n: u64,
}

impl std::io::Write for Counting<'_> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let n = self.inner.write(buf)?;
        self.n += n as u64;
        Ok(n)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

impl Workspace {
    fn restic(&self) -> ResticRunner {
        ResticRunner::from_rclone(&self.rclone)
    }

    /// Cache padrão: dentro da pasta de dados quando ela não é a padrão (D-025).
    fn default_cache(&self) -> Option<PathBuf> {
        if self.home.is_installed() {
            None
        } else {
            Some(self.home.root().join("restic-cache"))
        }
    }

    fn cache_for(&self, s: &RepoSettings) -> Option<PathBuf> {
        s.cache_dir
            .as_deref()
            .filter(|c| !c.trim().is_empty())
            .map(PathBuf::from)
            .or_else(|| self.default_cache())
    }

    pub async fn backup_info(&self) -> BackupInfo {
        let r = self.restic();
        let (restic, error) = match blocking(move || r.version()).await {
            Ok(v) => (Some(v), None),
            Err(e) => (None, Some(ErrorInfo::from(&e))),
        };
        BackupInfo {
            restic,
            error,
            secrets: self.secret_store().info(),
            cache_dir: self.default_cache(),
        }
    }

    async fn location(&self, remote: &str, path: &str) -> Result<(String, RemoteView)> {
        let v = self.get_remote(remote).await?;
        let loc = format!("rclone:{}", join_dest(&v.base, Some(path)));
        Ok((loc, v))
    }

    fn view_of(&self, c: &config::Config, s: &RepoSettings, base: Option<&str>) -> RepoView {
        let location = match base {
            Some(b) => format!("rclone:{}", join_dest(b, Some(&s.path))),
            None => format!("rclone:{}:{}", s.remote, s.path),
        };
        RepoView {
            location,
            password_saved: self
                .secret_store()
                .get(&secret_key(&s.id))
                .ok()
                .flatten()
                .is_some(),
            cache: self.cache_for(s),
            jobs: c
                .jobs
                .iter()
                .filter(|j| j.repo.as_deref() == Some(s.id.as_str()))
                .map(|j| j.id.clone())
                .collect(),
            settings: s.clone(),
        }
    }

    pub async fn list_repos(&self) -> Result<Vec<RepoView>> {
        let c = config::load(&self.home)?;
        // Base de cada remote para montar o endereço; remote sumido mostra o nome cru.
        let remotes = self.list_remotes().await.unwrap_or_default();
        Ok(c.repos
            .iter()
            .map(|s| {
                let base = remotes
                    .iter()
                    .find(|r| r.name == s.remote)
                    .map(|r| r.base.as_str());
                self.view_of(&c, s, base)
            })
            .collect())
    }

    pub async fn get_repo(&self, id: &str) -> Result<RepoView> {
        self.list_repos()
            .await?
            .into_iter()
            .find(|r| r.settings.id == id)
            .ok_or_else(|| Error::BackupRepoNotFound(id.to_string()))
    }

    /// Repositório pronto para o restic (endereço, senha do cofre, cache, banda).
    async fn open_repo(&self, id: &str) -> Result<(RepoSettings, Repo, RemoteView)> {
        let c = config::load(&self.home)?;
        let s = c
            .repos
            .iter()
            .find(|r| r.id == id)
            .cloned()
            .ok_or_else(|| Error::BackupRepoNotFound(id.to_string()))?;
        let (location, remote) = self.location(&s.remote, &s.path).await?;
        let password = self
            .secret_store()
            .get(&secret_key(id))?
            .ok_or_else(|| Error::SecretMissing(id.to_string()))?;
        let repo = Repo {
            location,
            password,
            cache_dir: self.cache_for(&s),
            bwlimit: Some(remote.settings.bwlimit.clone()),
        };
        Ok((s, repo, remote))
    }

    fn save_repo(&self, s: RepoSettings) -> Result<()> {
        let mut c = config::load(&self.home)?;
        match c.repos.iter_mut().find(|r| r.id == s.id) {
            Some(r) => *r = s,
            None => c.repos.push(s),
        }
        config::save(&self.home, &c)
    }

    async fn note(
        &self,
        status: ActivityStatus,
        action: &str,
        detail: String,
        cli: &str,
    ) -> Option<String> {
        self.log(
            NewActivity {
                status,
                action: action.into(),
                detail,
                cli: cli.to_string(),
            },
            &now(),
        )
        .await
    }

    /// Cadastra um repositório: cria (`init`) ou abre um existente, validando a senha.
    pub async fn add_repo(&self, new: NewRepo) -> Result<RepoDone> {
        let c = config::load(&self.home)?;
        backup::validate_new_repo(&c, &new)?;
        let (location, remote) = self.location(&new.remote, new.path.trim()).await?;
        ensure_usable(&remote)?;
        let at = now();
        let settings = RepoSettings {
            id: new.id.clone(),
            remote: new.remote.clone(),
            path: new.path.trim().trim_matches(['/', '\\']).to_string(),
            cache_dir: new.cache_dir.clone().filter(|c| !c.trim().is_empty()),
            retention: Retention::default(),
            allow_prune: false,
            check_subset: backup::DEFAULT_CHECK_SUBSET.into(),
            created_at: at.clone(),
            last_check: None,
        };
        let repo = Repo {
            location: location.clone(),
            password: new.password.clone(),
            cache_dir: self.cache_for(&settings),
            bwlimit: Some(remote.settings.bwlimit.clone()),
        };
        let r = self.restic();
        let init = new.init;
        let result = blocking(move || {
            if init {
                r.init(&repo).map(|_| ())
            } else {
                r.open(&repo).map(|_| ())
            }
        })
        .await;
        let cli = format!(
            "axp backup repo add {} --remote {} --path {}{} --password-stdin",
            new.id,
            new.remote,
            quote(&settings.path),
            if init { " --init" } else { "" }
        );
        if let Err(e) = result {
            let _ = self
                .note(
                    ActivityStatus::Error,
                    "backup repo add",
                    format!("{} · {e}", location),
                    &cli,
                )
                .await;
            return Err(e);
        }
        self.secret_store()
            .set(&secret_key(&new.id), &new.password)?;
        self.save_repo(settings)?;
        let view = self.get_repo(&new.id).await?;
        let warning = self
            .note(
                ActivityStatus::Ok,
                "backup repo add",
                format!("{} · {}", location, if init { "criado" } else { "aberto" }),
                &cli,
            )
            .await;
        Ok(RepoDone {
            repo: view,
            cli,
            initialized: init,
            warning,
        })
    }

    pub async fn set_repo(&self, u: RepoUpdate) -> Result<RepoDone> {
        let c = config::load(&self.home)?;
        let mut s = c
            .repos
            .iter()
            .find(|r| r.id == u.id)
            .cloned()
            .ok_or_else(|| Error::BackupRepoNotFound(u.id.clone()))?;
        let mut cli = format!("axp backup repo set {}", u.id);
        if let Some(r) = &u.retention {
            s.retention = r.clone();
            cli.push_str(&format!(
                " --keep-last {} --keep-daily {} --keep-weekly {} --keep-monthly {}",
                r.keep_last, r.keep_daily, r.keep_weekly, r.keep_monthly
            ));
        }
        if let Some(a) = u.allow_prune {
            s.allow_prune = a;
            cli.push_str(&format!(" --allow-prune {a}"));
        }
        if let Some(sub) = &u.check_subset {
            backup::validate_subset(sub.trim())?;
            s.check_subset = sub.trim().to_string();
            cli.push_str(&format!(" --check-subset {}", s.check_subset));
        }
        if let Some(cd) = &u.cache_dir {
            let cd = cd.trim();
            if !cd.is_empty() && !Path::new(cd).is_absolute() {
                return Err(Error::InvalidBackupRepo(format!(
                    "cache '{cd}' precisa ser um caminho absoluto"
                )));
            }
            s.cache_dir = (!cd.is_empty()).then(|| cd.to_string());
            cli.push_str(&format!(
                " --cache-dir {}",
                quote(if cd.is_empty() { "\"\"" } else { cd })
            ));
        }
        self.save_repo(s)?;
        let view = self.get_repo(&u.id).await?;
        let warning = self
            .note(
                ActivityStatus::Ok,
                "backup repo set",
                format!(
                    "{} · retenção {}{}",
                    u.id,
                    view.settings.retention.describe(),
                    if view.settings.allow_prune {
                        " · limpeza permitida"
                    } else {
                        ""
                    }
                ),
                &cli,
            )
            .await;
        Ok(RepoDone {
            repo: view,
            cli,
            initialized: false,
            warning,
        })
    }

    /// Tira do cadastro e do cofre. Nada é apagado no destino.
    pub async fn remove_repo(&self, id: &str) -> Result<String> {
        let mut c = config::load(&self.home)?;
        if !c.repos.iter().any(|r| r.id == id) {
            return Err(Error::BackupRepoNotFound(id.to_string()));
        }
        let users: Vec<String> = c
            .jobs
            .iter()
            .filter(|j| j.repo.as_deref() == Some(id))
            .map(|j| j.id.clone())
            .collect();
        if !users.is_empty() {
            return Err(Error::BackupRepoInUse(id.to_string(), users.join(", ")));
        }
        let scheds = crate::schedule::users_of_repo(&c, id);
        if !scheds.is_empty() {
            return Err(Error::UsedBySchedule(id.to_string(), scheds.join(", ")));
        }
        c.repos.retain(|r| r.id != id);
        config::save(&self.home, &c)?;
        self.secret_store().remove(&secret_key(id))?;
        let cli = format!("axp backup repo remove {id}");
        let _ = self
            .note(
                ActivityStatus::Info,
                "backup repo remove",
                format!("{id} · tirado do cadastro; nada apagado no destino"),
                &cli,
            )
            .await;
        Ok(cli)
    }

    /* ------------------------------ trabalhos ------------------------------ */

    fn job_view(&self, c: &config::Config, j: &BackupJob) -> JobView {
        let (source_label, source_path) = match &j.source {
            JobSource::Store { backend } => {
                let b = c.backends.iter().find(|b| &b.id == backend);
                (
                    format!(
                        "Store LFS {}",
                        b.map(|b| b.name.as_str()).unwrap_or(backend)
                    ),
                    b.and_then(|b| b.local_path()),
                )
            }
            JobSource::Project { project } => {
                let p = c.projects.iter().find(|p| &p.id == project);
                (
                    format!("Projeto {}", p.map(|p| p.name.as_str()).unwrap_or(project)),
                    p.map(|p| p.path.clone()),
                )
            }
        };
        let dest_label = match j.format {
            JobFormat::Restic => format!("Restic · {}", j.repo.as_deref().unwrap_or("?")),
            JobFormat::Zip => format!(
                "Zip por dia · {}{}",
                j.zip_remote.as_deref().unwrap_or("?"),
                j.zip_path
                    .as_deref()
                    .map(|p| format!(" / {p}"))
                    .unwrap_or_default()
            ),
        };
        JobView {
            layer: j.layer(),
            source_label,
            source_path,
            dest_label,
            cli: format!("axp backup run {}", j.id),
            job: j.clone(),
        }
    }

    pub fn list_jobs(&self) -> Result<Vec<JobView>> {
        let c = config::load(&self.home)?;
        Ok(c.jobs.iter().map(|j| self.job_view(&c, j)).collect())
    }

    pub fn add_job_command(n: &NewJob) -> String {
        let mut cmd = match &n.source {
            JobSource::Store { backend } => format!("axp backup job add --store {backend}"),
            JobSource::Project { project } => format!("axp backup job add --project {project}"),
        };
        if let Some(id) = n.id.as_deref().filter(|s| !s.is_empty()) {
            cmd.push_str(&format!(" --id {id}"));
        }
        match n.format {
            JobFormat::Restic => cmd.push_str(&format!(
                " --repo {}",
                n.repo.as_deref().unwrap_or("<repo>")
            )),
            JobFormat::Zip => {
                cmd.push_str(&format!(
                    " --zip-remote {}",
                    n.zip_remote.as_deref().unwrap_or("<remote>")
                ));
                if let Some(p) = n.zip_path.as_deref().filter(|p| !p.is_empty()) {
                    cmd.push_str(&format!(" --zip-path {}", quote(p)));
                }
            }
        }
        if let Some(ex) = &n.excludes {
            for e in ex {
                cmd.push_str(&format!(" --exclude {}", quote(e)));
            }
        }
        cmd
    }

    pub async fn add_job(&self, n: NewJob) -> Result<JobDone> {
        let mut c = config::load(&self.home)?;
        let job = backup::build_job(&c, &n, &now())?;
        if let Some(r) = &job.zip_remote {
            self.get_remote(r).await?;
        }
        c.jobs.push(job.clone());
        config::save(&self.home, &c)?;
        let cli = Self::add_job_command(&n);
        let view = self.job_view(&c, &job);
        let warning = self
            .note(
                ActivityStatus::Ok,
                "backup job add",
                format!(
                    "{} · camada {} · {} → {}",
                    job.id, view.layer, view.source_label, view.dest_label
                ),
                &cli,
            )
            .await;
        Ok(JobDone {
            job: view,
            cli,
            warning,
        })
    }

    pub async fn remove_job(&self, id: &str) -> Result<String> {
        let mut c = config::load(&self.home)?;
        let scheds = crate::schedule::users_of_job(&c, id);
        if !scheds.is_empty() {
            return Err(Error::UsedBySchedule(id.to_string(), scheds.join(", ")));
        }
        let before = c.jobs.len();
        c.jobs.retain(|j| j.id != id);
        if c.jobs.len() == before {
            return Err(Error::JobNotFound(id.to_string()));
        }
        config::save(&self.home, &c)?;
        let cli = format!("axp backup job remove {id}");
        let _ = self
            .note(
                ActivityStatus::Info,
                "backup job remove",
                format!("{id} · só o trabalho; snapshots e zips continuam no destino"),
                &cli,
            )
            .await;
        Ok(cli)
    }

    fn set_last_run(&self, id: &str, run: LastRun) -> Result<()> {
        let mut c = config::load(&self.home)?;
        if let Some(j) = c.jobs.iter_mut().find(|j| j.id == id) {
            j.last_run = Some(run);
            config::save(&self.home, &c)?;
        }
        Ok(())
    }

    async fn record_sent(&self, remote: &str, bytes: u64, at: &str) -> Option<String> {
        if bytes == 0 {
            return None;
        }
        let r = async {
            let store = ActivityStore::open(&self.home).await?;
            let r = store.record_transfer(remote, bytes, at).await;
            store.close().await;
            r
        }
        .await;
        r.err()
            .map(|e| format!("backup feito, mas o total de 24 h não foi gravado: {e}"))
    }

    /// Antes de enviar: token e teto de 24 h do remote.
    async fn ensure_quota(&self, v: &RemoteView, at: &str) -> Result<()> {
        ensure_usable(v)?;
        if let Some(cap) = v.settings.cap_bytes() {
            let used = self.uploaded_24h(&v.name, at).await?;
            if used >= cap {
                return Err(Error::DailyCapReached {
                    name: v.name.clone(),
                    used: human(used),
                    cap: v.settings.daily_cap.clone(),
                });
            }
        }
        Ok(())
    }

    /// Roda um trabalho agora. `progress` recebe o andamento do restic.
    pub async fn run_job(
        &self,
        id: &str,
        dry_run: bool,
        progress: Option<ProgressFn>,
    ) -> Result<RunDone> {
        let c = config::load(&self.home)?;
        let job = c
            .jobs
            .iter()
            .find(|j| j.id == id)
            .cloned()
            .ok_or_else(|| Error::JobNotFound(id.to_string()))?;
        let view = self.job_view(&c, &job);
        let cli = format!(
            "axp backup run {id}{}",
            if dry_run { " --dry-run" } else { "" }
        );
        let at = now();
        let start = Instant::now();
        let result = match view.source_path.clone() {
            None => Err(Error::InvalidJob(format!(
                "a origem do trabalho '{id}' não existe mais no cadastro"
            ))),
            Some(src) if !src.is_dir() => Err(Error::NotAFolder(src)),
            Some(src) => match job.format {
                JobFormat::Restic => self.run_restic(&job, &src, dry_run, progress, &at).await,
                JobFormat::Zip => self.run_zip(&job, &src, dry_run, &at).await,
            },
        };
        let seconds = start.elapsed().as_secs();
        match result {
            Ok(mut done) => {
                done.cli = cli.clone();
                done.seconds = seconds;
                if !dry_run {
                    self.set_last_run(
                        id,
                        LastRun {
                            at: at.clone(),
                            ok: true,
                            message: done.message.clone(),
                            snapshot: done.snapshot.clone(),
                            files: done.files,
                            bytes: done.bytes_sent,
                        },
                    )?;
                }
                let w = self
                    .note(
                        if dry_run {
                            ActivityStatus::Info
                        } else {
                            ActivityStatus::Ok
                        },
                        "backup run",
                        format!("{id} · {} · {}", done.message, done.dest),
                        &cli,
                    )
                    .await;
                if done.warning.is_none() {
                    done.warning = w;
                }
                Ok(done)
            }
            Err(e) => {
                if !dry_run {
                    self.set_last_run(
                        id,
                        LastRun {
                            at: at.clone(),
                            ok: false,
                            message: e.to_string(),
                            snapshot: None,
                            files: 0,
                            bytes: 0,
                        },
                    )?;
                }
                let _ = self
                    .note(
                        ActivityStatus::Error,
                        "backup run",
                        format!("{id} · {e}"),
                        &cli,
                    )
                    .await;
                Err(e)
            }
        }
    }

    async fn run_restic(
        &self,
        job: &BackupJob,
        src: &Path,
        dry_run: bool,
        progress: Option<ProgressFn>,
        at: &str,
    ) -> Result<RunDone> {
        let repo_id = job.repo.clone().unwrap_or_default();
        let (_, repo, remote) = self.open_repo(&repo_id).await?;
        self.ensure_quota(&remote, at).await?;
        let r = self.restic();
        let (tags, excludes, src_owned, repo2) = (
            job.tags(),
            job.excludes.clone(),
            src.to_path_buf(),
            repo.clone(),
        );
        let sum: BackupSummary =
            blocking(move || r.backup(&repo2, &src_owned, &tags, &excludes, dry_run, progress))
                .await?;
        let warning = if dry_run {
            None
        } else {
            self.record_sent(&remote.name, sum.data_added_packed, at)
                .await
        };
        let short = sum
            .snapshot_id
            .as_deref()
            .map(|s| s.chars().take(8).collect::<String>());
        Ok(RunDone {
            job: job.id.clone(),
            format: JobFormat::Restic,
            dry_run,
            skipped: false,
            files: sum.total_files_processed,
            bytes_processed: sum.total_bytes_processed,
            bytes_sent: sum.data_added_packed,
            message: if dry_run {
                format!(
                    "simulação: {}, {} lidos",
                    files_text(sum.total_files_processed),
                    human(sum.total_bytes_processed)
                )
            } else {
                format!(
                    "snapshot {} · {} ({} novos, {} alterados) · {} enviados",
                    short.clone().unwrap_or_default(),
                    files_text(sum.total_files_processed),
                    sum.files_new,
                    sum.files_changed,
                    human(sum.data_added_packed)
                )
            },
            snapshot: sum.snapshot_id,
            dest: repo.location,
            cli: String::new(),
            seconds: 0,
            warning,
        })
    }

    async fn run_zip(
        &self,
        job: &BackupJob,
        src: &Path,
        dry_run: bool,
        at: &str,
    ) -> Result<RunDone> {
        let JobSource::Project { project } = &job.source else {
            return Err(Error::InvalidJob("Zip só existe na camada 3".into()));
        };
        let remote = self
            .get_remote(job.zip_remote.as_deref().unwrap_or_default())
            .await?;
        let dir = join_dest(&remote.base, job.zip_path.as_deref());
        let name = backup::zip_name(project, &today(at));
        let dest = format!("{}{}{name}", dir, if dir.ends_with(':') { "" } else { "/" });
        let base = RunDone {
            job: job.id.clone(),
            format: JobFormat::Zip,
            dry_run,
            skipped: false,
            files: 0,
            bytes_processed: 0,
            bytes_sent: 0,
            snapshot: None,
            dest: dest.clone(),
            message: String::new(),
            cli: String::new(),
            seconds: 0,
            warning: None,
        };
        let r = self.rclone.clone();
        let d = dest.clone();
        if blocking(move || rclone::file_exists(&r, &d)).await? {
            return Ok(RunDone {
                skipped: true,
                message: format!("o zip de hoje ({name}) já existe; nada enviado"),
                ..base
            });
        }
        let (src_owned, excludes) = (src.to_path_buf(), job.excludes.clone());
        if dry_run {
            let n: ZipCount =
                blocking(move || zipper::write_zip(&src_owned, &excludes, std::io::sink())).await?;
            return Ok(RunDone {
                files: n.files,
                bytes_processed: n.bytes,
                message: format!(
                    "simulação: {name} teria {} ({})",
                    files_text(n.files),
                    human(n.bytes)
                ),
                ..base
            });
        }
        self.ensure_quota(&remote, at).await?;
        let r = self.rclone.clone();
        let settings = remote.settings.clone();
        let d = dest.clone();
        let (n, sent) = blocking(move || {
            rclone::rcat(&r, &d, &settings, |w| {
                let mut cw = Counting { inner: w, n: 0 };
                let n = zipper::write_zip(&src_owned, &excludes, &mut cw)?;
                Ok((n, cw.n))
            })
        })
        .await?;
        let warning = self.record_sent(&remote.name, sent, at).await;
        Ok(RunDone {
            files: n.files,
            bytes_processed: n.bytes,
            bytes_sent: sent,
            message: format!(
                "{name} · {} · {} enviados",
                files_text(n.files),
                human(sent)
            ),
            warning,
            ..base
        })
    }

    /* ---------------------- snapshots, check, restauração ---------------------- */

    pub async fn snapshots(&self, repo: &str, f: SnapshotFilter) -> Result<Vec<Snapshot>> {
        let (_, r, _) = self.open_repo(repo).await?;
        let mut tags = vec!["axp".to_string()];
        if let Some(p) = f.project.filter(|s| !s.is_empty()) {
            tags.push(format!("projeto:{p}"));
        }
        if let Some(l) = f.layer {
            tags.push(format!("camada:{l}"));
        }
        if let Some(j) = f.job.filter(|s| !s.is_empty()) {
            tags.push(format!("job:{j}"));
        }
        let x = self.restic();
        blocking(move || x.snapshots(&r, &tags)).await
    }

    pub async fn check_repo(&self, id: &str, subset: Option<String>) -> Result<CheckDone> {
        let (mut s, r, _) = self.open_repo(id).await?;
        let subset = subset
            .filter(|x| !x.trim().is_empty())
            .unwrap_or_else(|| s.check_subset.clone());
        backup::validate_subset(&subset)?;
        let start = Instant::now();
        let x = self.restic();
        let sub = subset.clone();
        let res = blocking(move || x.check(&r, Some(&sub))).await;
        let seconds = start.elapsed().as_secs();
        let cli = format!("axp backup check {id} --subset {subset}");
        let at = now();
        let done = match res {
            Ok(sum) => CheckDone {
                ok: sum.num_errors == 0,
                num_errors: sum.num_errors,
                message: if sum.num_errors == 0 {
                    format!("sem erros (amostra de {subset} dos dados)")
                } else {
                    format!(
                        "{} erros encontrados; rode `restic check` completo",
                        sum.num_errors
                    )
                },
                subset,
                seconds,
            },
            Err(e) => {
                s.last_check = Some(LastCheck {
                    at: at.clone(),
                    ok: false,
                    message: e.to_string(),
                });
                self.save_repo(s)?;
                let _ = self
                    .note(
                        ActivityStatus::Error,
                        "backup check",
                        format!("{id} · {e}"),
                        &cli,
                    )
                    .await;
                return Err(e);
            }
        };
        s.last_check = Some(LastCheck {
            at,
            ok: done.ok,
            message: done.message.clone(),
        });
        self.save_repo(s)?;
        let _ = self
            .note(
                if done.ok {
                    ActivityStatus::Ok
                } else {
                    ActivityStatus::Error
                },
                "backup check",
                format!("{id} · {}", done.message),
                &cli,
            )
            .await;
        Ok(done)
    }

    /// Restaura para uma pasta NOVA ou vazia (FR-009). Nunca por cima de nada.
    pub async fn restore(
        &self,
        repo: &str,
        snapshot: &str,
        target: &Path,
        include: Option<String>,
    ) -> Result<RestoreDone> {
        if !target.is_absolute() {
            return Err(Error::RestoreRefused(format!(
                "{} precisa ser um caminho absoluto",
                target.display()
            )));
        }
        if target.exists() {
            let empty = target.is_dir()
                && std::fs::read_dir(target)
                    .map_err(|e| Error::io(target, e))?
                    .next()
                    .is_none();
            if !empty {
                return Err(Error::RestoreRefused(format!(
                    "{} já existe e não está vazia; escolha uma pasta nova",
                    target.display()
                )));
            }
        }
        let c = config::load(&self.home)?;
        if let Some(p) = c.projects.iter().find(|p| target.starts_with(&p.path)) {
            return Err(Error::RestoreRefused(format!(
                "{} fica dentro do projeto '{}'; restaure fora dele e copie à mão o que precisar",
                target.display(),
                p.id
            )));
        }
        let (_, r, _) = self.open_repo(repo).await?;
        let x = self.restic();
        let (snap, t, inc) = (snapshot.to_string(), target.to_path_buf(), include.clone());
        let sum = blocking(move || x.restore(&r, &snap, &t, inc.as_deref(), false)).await?;
        let cli = format!(
            "axp backup restore {repo} {snapshot} --to {}{}",
            quote(&target.display().to_string()),
            include
                .as_deref()
                .map(|i| format!(" --include {}", quote(i)))
                .unwrap_or_default()
        );
        let _ = self
            .note(
                ActivityStatus::Ok,
                "backup restore",
                format!(
                    "{repo} {snapshot} → {} · {} itens, {}",
                    target.display(),
                    sum.files_restored,
                    human(sum.bytes_restored)
                ),
                &cli,
            )
            .await;
        Ok(RestoreDone {
            snapshot: snapshot.to_string(),
            target: target.to_path_buf(),
            files: sum.files_restored,
            bytes: sum.bytes_restored,
            cli,
        })
    }

    /// Restaura numa pasta temporária do app com `--verify`, confere com o tamanho do snapshot e
    /// apaga a pasta temporária (que o próprio app criou).
    pub async fn restore_test(&self, repo: &str, snapshot: Option<String>) -> Result<RestoreTest> {
        let (_, r, _) = self.open_repo(repo).await?;
        let snapshot = snapshot
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "latest".into());
        let tmp_root = self.home.tmp_path();
        std::fs::create_dir_all(&tmp_root).map_err(|e| Error::io(&tmp_root, e))?;
        let stamp = now().replace([':', '-'], "");
        let target = tmp_root.join(format!("restore-test-{repo}-{stamp}"));
        let x = self.restic();
        let (snap, t) = (snapshot.clone(), target.clone());
        let start = Instant::now();
        let res = blocking(move || {
            let stats = x.stats(&r, &snap)?;
            let sum = x.restore(&r, &snap, &t, None, true)?;
            Ok::<_, Error>((stats, sum))
        })
        .await;
        // A pasta temporária é do app: sai sempre, com ou sem erro.
        if target.starts_with(&tmp_root) && target.exists() {
            let _ = std::fs::remove_dir_all(&target);
        }
        let seconds = start.elapsed().as_secs();
        let cli = format!("axp backup restore-test {repo} {snapshot}");
        let (stats, sum) = match res {
            Ok(v) => v,
            Err(e) => {
                let _ = self
                    .note(
                        ActivityStatus::Error,
                        "backup restore-test",
                        format!("{repo} · {e}"),
                        &cli,
                    )
                    .await;
                return Err(e);
            }
        };
        let ok =
            sum.files_restored == stats.total_file_count && sum.bytes_restored == stats.total_size;
        let message = if ok {
            format!(
                "restaurou e conferiu {} itens ({})",
                sum.files_restored,
                human(sum.bytes_restored)
            )
        } else {
            format!(
                "restaurou {} de {} itens ({} de {})",
                sum.files_restored,
                stats.total_file_count,
                human(sum.bytes_restored),
                human(stats.total_size)
            )
        };
        let _ = self
            .note(
                if ok {
                    ActivityStatus::Ok
                } else {
                    ActivityStatus::Error
                },
                "backup restore-test",
                format!("{repo} {snapshot} · {message}"),
                &cli,
            )
            .await;
        Ok(RestoreTest {
            snapshot,
            ok,
            files: sum.files_restored,
            bytes: sum.bytes_restored,
            expected_files: stats.total_file_count,
            expected_bytes: stats.total_size,
            message,
            seconds,
        })
    }

    /// Retenção: simula por padrão; aplica (`forget --prune`) só com `allow_prune` e
    /// `confirm == id` (D-027).
    pub async fn forget(
        &self,
        id: &str,
        apply: bool,
        confirm: Option<String>,
    ) -> Result<ForgetDone> {
        let (s, r, _) = self.open_repo(id).await?;
        if s.retention.is_empty() {
            return Err(Error::PruneRefused(format!(
                "o repositório '{id}' não tem política de retenção; configure com `axp backup repo set`"
            )));
        }
        if apply {
            if !s.allow_prune {
                return Err(Error::PruneRefused(format!(
                    "a limpeza está desligada em '{id}'; ligue com `axp backup repo set {id} --allow-prune true`"
                )));
            }
            if confirm.as_deref() != Some(id) {
                return Err(Error::PruneRefused(format!(
                    "confirme digitando o id do repositório (--confirm {id})"
                )));
            }
        }
        let x = self.restic();
        let ret = s.retention.clone();
        let groups =
            blocking(move || x.forget(&r, &["axp".to_string()], &ret, !apply, apply)).await?;
        let keep = groups
            .iter()
            .map(|g| g.keep.as_ref().map_or(0, Vec::len))
            .sum();
        let remove = groups
            .iter()
            .map(|g| g.remove.as_ref().map_or(0, Vec::len))
            .sum();
        let cli = if apply {
            format!("axp backup forget {id} --apply --confirm {id}")
        } else {
            format!("axp backup forget {id}")
        };
        let _ = self
            .note(
                if apply {
                    ActivityStatus::Ok
                } else {
                    ActivityStatus::Info
                },
                "backup forget",
                format!(
                    "{id} · {} · {keep} mantidos, {remove} {}",
                    s.retention.describe(),
                    if apply {
                        "removidos"
                    } else {
                        "seriam removidos"
                    }
                ),
                &cli,
            )
            .await;
        Ok(ForgetDone {
            applied: apply,
            retention: s.retention.describe(),
            keep,
            remove,
            groups,
            cli,
        })
    }
}

/// "1 arquivo" / "N arquivos".
fn files_text(n: u64) -> String {
    if n == 1 {
        "1 arquivo".into()
    } else {
        format!("{n} arquivos")
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::backend::{Backend, BackendKind, file_url};
    use crate::home::Home;
    use crate::project::{CodeRepo, Project};
    use crate::remote::NewRemote;
    use crate::testutil::{TestRclone, temp_dir};

    pub(crate) const SENHA: &str = "senha-de-teste-123";

    /// Workspace com rclone.conf, cache do restic e segredos em pasta temporária; um remote
    /// `destino` (pasta local), um projeto `demo` e um store LFS `casa`.
    pub(crate) async fn setup(d: &Path) -> (Workspace, PathBuf) {
        let tr = TestRclone::new(d);
        let ws = Workspace::new(Home::at(d.join("home"))).with_rclone(tr.runner.clone());
        let dest = d.join("destino");
        std::fs::create_dir_all(&dest).unwrap();
        ws.add_remote(NewRemote {
            name: "destino".into(),
            kind: "local".into(),
            fields: BTreeMap::from([("remote".into(), dest.display().to_string())]),
            root: Some("AxChemy".into()),
            ..Default::default()
        })
        .await
        .unwrap();

        let proj = d.join("Demo");
        for (p, c) in [
            ("Demo.uproject", "{}"),
            ("Content/Mapa.umap", "mapa-v1"),
            ("Saved/Logs/x.log", "log"),
            ("Intermediate/y.bin", "tmp"),
            (".git/HEAD", "ref: refs/heads/main"),
            (".git/lfs/objects/aa/bb", "binario"),
        ] {
            let f = proj.join(p);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, c).unwrap();
        }
        let store = d.join("store.git");
        std::fs::create_dir_all(store.join("lfs/objects/aa")).unwrap();
        std::fs::write(store.join("lfs/objects/aa/obj"), vec![7u8; 4096]).unwrap();

        let mut c = config::load(ws.home()).unwrap();
        c.projects.push(Project {
            id: "demo".into(),
            name: "Demo".into(),
            path: proj.clone(),
            kind: crate::project::ProjectKind::Unreal,
            uproject: Some("Demo.uproject".into()),
            engine: None,
            code: CodeRepo {
                remote: None,
                branch: "main".into(),
            },
            created_at: now(),
            lfs: None,
        });
        c.backends.push(Backend {
            id: "casa".into(),
            name: "Casa".into(),
            kind: BackendKind::Local,
            url: file_url(&store),
            created_at: now(),
        });
        config::save(ws.home(), &c).unwrap();
        (ws, dest)
    }

    pub(crate) fn new_repo(id: &str, init: bool, password: &str) -> NewRepo {
        NewRepo {
            id: id.into(),
            remote: "destino".into(),
            path: format!("restic/{id}"),
            password: password.into(),
            init,
            cache_dir: None,
        }
    }

    #[tokio::test]
    async fn repositorio_senha_e_ciclo_completo() {
        let d = temp_dir();
        let (ws, dest) = setup(d.path()).await;

        // Abrir sem existir: erro claro, nada gravado.
        let e = ws.add_repo(new_repo("r1", false, SENHA)).await.unwrap_err();
        assert_eq!(e.code(), "repo_missing", "{e}");
        assert!(ws.list_repos().await.unwrap().is_empty());

        let done = ws.add_repo(new_repo("r1", true, SENHA)).await.unwrap();
        assert!(done.initialized);
        assert!(done.repo.password_saved);
        assert_eq!(done.repo.location, "rclone:destino:AxChemy/restic/r1");
        assert!(dest.join("AxChemy/restic/r1/config").exists());
        assert!(done.repo.cache.as_ref().unwrap().starts_with(d.path()));

        // Mesmo repositório com outro id: senha errada recusa; certa abre.
        let e = ws
            .add_repo(NewRepo {
                path: "restic/r1".into(),
                ..new_repo("r1b", false, "errada")
            })
            .await
            .unwrap_err();
        assert_eq!(e.code(), "wrong_password", "{e}");
        ws.add_repo(NewRepo {
            path: "restic/r1".into(),
            ..new_repo("r1b", false, SENHA)
        })
        .await
        .unwrap();

        // Camadas 2 e 3.
        let j3 = ws
            .add_job(NewJob {
                id: None,
                source: JobSource::Project {
                    project: "demo".into(),
                },
                format: JobFormat::Restic,
                repo: Some("r1".into()),
                zip_remote: None,
                zip_path: None,
                excludes: None,
            })
            .await
            .unwrap();
        assert_eq!(j3.job.job.id, "proj-demo");
        assert_eq!(j3.job.layer, 3);
        ws.add_job(NewJob {
            id: None,
            source: JobSource::Store {
                backend: "casa".into(),
            },
            format: JobFormat::Restic,
            repo: Some("r1".into()),
            zip_remote: None,
            zip_path: None,
            excludes: None,
        })
        .await
        .unwrap();

        let ticks = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        let t = ticks.clone();
        let progress: ProgressFn = std::sync::Arc::new(move |_| {
            t.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        });
        let run = ws
            .run_job("proj-demo", false, Some(progress))
            .await
            .unwrap();
        assert_eq!(run.files, 3, "{run:?}");
        assert!(run.snapshot.is_some());
        assert!(run.bytes_sent > 0);
        ws.run_job("lfs-casa", false, None).await.unwrap();

        // Snapshots por projeto e por camada.
        let snaps = ws
            .snapshots(
                "r1",
                SnapshotFilter {
                    project: Some("demo".into()),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(snaps.len(), 1);
        assert!(snaps[0].tags.contains(&"camada:3".to_string()));
        let l2 = ws
            .snapshots(
                "r1",
                SnapshotFilter {
                    layer: Some(2),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(l2.len(), 1);
        assert!(l2[0].tags.contains(&"backend:casa".to_string()));

        // Check com amostra.
        let chk = ws.check_repo("r1", Some("100%".into())).await.unwrap();
        assert!(chk.ok, "{chk:?}");
        assert!(
            ws.get_repo("r1")
                .await
                .unwrap()
                .settings
                .last_check
                .unwrap()
                .ok
        );

        // Restauração: pasta não vazia recusa; dentro do projeto recusa; pasta nova restaura
        // sem as pastas excluídas.
        let busy = d.path().join("ocupada");
        std::fs::create_dir_all(&busy).unwrap();
        std::fs::write(busy.join("x"), "x").unwrap();
        let snap = snaps[0].id.clone();
        let e = ws.restore("r1", &snap, &busy, None).await.unwrap_err();
        assert_eq!(e.code(), "restore_refused");
        let e = ws
            .restore("r1", &snap, &d.path().join("Demo").join("Restaurado"), None)
            .await
            .unwrap_err();
        assert_eq!(e.code(), "restore_refused");
        let out = d.path().join("restaurado");
        let r = ws.restore("r1", &snap, &out, None).await.unwrap();
        // O restic conta arquivos e pastas: 3 arquivos + Content + .git.
        assert_eq!(r.files, 5);
        assert_eq!(
            std::fs::read_to_string(out.join("Content/Mapa.umap")).unwrap(),
            "mapa-v1"
        );
        assert!(!out.join("Saved").exists());
        assert!(!out.join(".git/lfs").exists());
        assert!(out.join(".git/HEAD").exists());

        // Teste de restauração: confere e não deixa a pasta temporária para trás.
        let t = ws.restore_test("r1", Some(snap.clone())).await.unwrap();
        assert!(t.ok, "{t:?}");
        assert_eq!(t.files, 5);
        let tmp = ws.home().tmp_path();
        assert!(
            std::fs::read_dir(&tmp)
                .map(|mut r| r.next().is_none())
                .unwrap_or(true),
            "sobrou algo em {}",
            tmp.display()
        );

        // Senha nunca exposta.
        let hist = serde_json::to_string(&ws.activity(100).await.unwrap()).unwrap();
        let repos = serde_json::to_string(&ws.list_repos().await.unwrap()).unwrap();
        let conf = std::fs::read_to_string(ws.home().config_path()).unwrap();
        for text in [&hist, &repos, &conf] {
            assert!(!text.contains(SENHA), "{text}");
        }

        // Repositório em uso não sai do cadastro.
        assert_eq!(
            ws.remove_repo("r1").await.unwrap_err().code(),
            "backup_repo_in_use"
        );
        ws.remove_repo("r1b").await.unwrap();
        assert_eq!(ws.secret_store().get("restic/r1b").unwrap(), None);
    }

    #[tokio::test]
    async fn retencao_simula_e_so_limpa_com_permissao() {
        let d = temp_dir();
        let (ws, _) = setup(d.path()).await;
        ws.add_repo(new_repo("r2", true, SENHA)).await.unwrap();
        ws.add_job(NewJob {
            id: Some("demo-r2".into()),
            source: JobSource::Project {
                project: "demo".into(),
            },
            format: JobFormat::Restic,
            repo: Some("r2".into()),
            zip_remote: None,
            zip_path: None,
            excludes: None,
        })
        .await
        .unwrap();
        let proj = d.path().join("Demo/Content/Mapa.umap");
        for v in ["v2", "v3"] {
            ws.run_job("demo-r2", false, None).await.unwrap();
            std::fs::write(&proj, v).unwrap();
        }
        ws.run_job("demo-r2", false, None).await.unwrap();

        assert_eq!(
            ws.forget("r2", false, None).await.unwrap_err().code(),
            "prune_refused"
        );
        ws.set_repo(RepoUpdate {
            id: "r2".into(),
            retention: Some(Retention {
                keep_last: 1,
                ..Default::default()
            }),
            ..Default::default()
        })
        .await
        .unwrap();
        let sim = ws.forget("r2", false, None).await.unwrap();
        assert_eq!((sim.keep, sim.remove, sim.applied), (1, 2, false));
        let all = ws.snapshots("r2", SnapshotFilter::default()).await.unwrap();
        assert_eq!(all.len(), 3, "simulação não remove nada");

        // Aplicar: recusa sem permissão e sem confirmação.
        assert_eq!(
            ws.forget("r2", true, Some("r2".into()))
                .await
                .unwrap_err()
                .code(),
            "prune_refused"
        );
        ws.set_repo(RepoUpdate {
            id: "r2".into(),
            allow_prune: Some(true),
            ..Default::default()
        })
        .await
        .unwrap();
        assert_eq!(
            ws.forget("r2", true, Some("outro".into()))
                .await
                .unwrap_err()
                .code(),
            "prune_refused"
        );
        // Repositório de teste em target/: aqui pode limpar.
        let done = ws.forget("r2", true, Some("r2".into())).await.unwrap();
        assert!(done.applied);
        assert_eq!(
            ws.snapshots("r2", SnapshotFilter::default())
                .await
                .unwrap()
                .len(),
            1
        );
    }

    #[tokio::test]
    async fn zip_do_dia_sem_sobrescrever_e_teto() {
        let d = temp_dir();
        let (ws, dest) = setup(d.path()).await;
        ws.add_job(NewJob {
            id: Some("demo-zip".into()),
            source: JobSource::Project {
                project: "demo".into(),
            },
            format: JobFormat::Zip,
            repo: None,
            zip_remote: Some("destino".into()),
            zip_path: Some("zips".into()),
            excludes: None,
        })
        .await
        .unwrap();
        let sim = ws.run_job("demo-zip", true, None).await.unwrap();
        assert_eq!(sim.files, 3);
        assert!(!dest.join("AxChemy/zips").exists());

        let run = ws.run_job("demo-zip", false, None).await.unwrap();
        assert!(!run.skipped);
        let name = format!("demo-{}.zip", &now()[..10]);
        let file = dest.join("AxChemy/zips").join(&name);
        let bytes = std::fs::read(&file).unwrap();
        assert_eq!(bytes.len() as u64, run.bytes_sent);
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        assert_eq!(z.len(), 3);
        assert!(z.by_name("Content/Mapa.umap").is_ok());

        // Segunda vez no mesmo dia: não sobrescreve.
        std::fs::write(d.path().join("Demo/Content/Mapa.umap"), "mudou").unwrap();
        let again = ws.run_job("demo-zip", false, None).await.unwrap();
        assert!(again.skipped, "{again:?}");
        assert_eq!(std::fs::metadata(&file).unwrap().len(), run.bytes_sent);

        // Teto de 24 h esgotado: nem começa.
        let store = ActivityStore::open(ws.home()).await.unwrap();
        store
            .record_transfer("destino", 5000, &now())
            .await
            .unwrap();
        store.close().await;
        ws.set_remote(crate::service_remote::RemoteUpdate {
            name: "destino".into(),
            daily_cap: Some("1k".into()),
            ..Default::default()
        })
        .await
        .unwrap();
        ws.add_repo(new_repo("r3", true, SENHA)).await.unwrap();
        ws.add_job(NewJob {
            id: Some("demo-r3".into()),
            source: JobSource::Project {
                project: "demo".into(),
            },
            format: JobFormat::Restic,
            repo: Some("r3".into()),
            zip_remote: None,
            zip_path: None,
            excludes: None,
        })
        .await
        .unwrap();
        let e = ws.run_job("demo-r3", false, None).await.unwrap_err();
        assert_eq!(e.code(), "daily_cap_reached", "{e}");
        let j = ws
            .list_jobs()
            .unwrap()
            .into_iter()
            .find(|j| j.job.id == "demo-r3")
            .unwrap();
        assert!(!j.job.last_run.unwrap().ok);
    }
}
