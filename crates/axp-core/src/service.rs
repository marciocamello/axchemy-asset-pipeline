//! Casos de uso usados pela CLI e pelo app (constituição, princípios I e II).
//!
//! Regra de gravação (princípio V): primeiro valida tudo, depois grava a config de forma
//! atômica e só então registra no histórico. Se o histórico falhar, o registro continua valendo
//! e a falha volta como aviso.

use std::path::{Path, PathBuf};

use serde::Serialize;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::activity::{Activity, ActivityStatus, ActivityStore, NewActivity};
use crate::backend::{self, Backend, BackendKind, NewBackend};
use crate::config;
use crate::error::{Error, Result};
use crate::git::GitRunner;
use crate::home::{Home, HomeInfo};
use crate::lfs::{self, LfsStatus, MigrationOutcome, MigrationPlan, PlanAction, TestResult};
use crate::project::{self, LfsBinding, NewProject, Project, ProjectKind};
use crate::rclone::RcloneRunner;
use crate::unreal::UprojectInfo;

/// Hora atual em UTC, RFC 3339.
pub fn now() -> String {
    OffsetDateTime::now_utc()
        .replace_nanosecond(0)
        .unwrap_or_else(|_| OffsetDateTime::now_utc())
        .format(&Rfc3339)
        .unwrap_or_default()
}

#[derive(Debug, Clone, Serialize)]
pub struct Created {
    pub project: Project,
    pub cli: String,
    /// Preenchido se o projeto foi gravado mas o histórico falhou.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Removed {
    pub project: Project,
    pub cli: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

/// Resultado de inspecionar uma pasta antes de registrar (wizard, passo Origem).
#[derive(Debug, Clone, Serialize)]
pub struct FolderInspection {
    pub path: std::path::PathBuf,
    /// Detected kind (B-011): `unreal` when the folder has a `.uproject`, otherwise `generic`.
    pub kind: ProjectKind,
    /// Display name suggested: the `.uproject` name or the folder name.
    pub name: String,
    /// The `.uproject` read from the folder (Unreal projects only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uproject: Option<UprojectInfo>,
    pub suggested_id: String,
    /// Id do projeto que já usa esta pasta, se houver.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registered_as: Option<String>,
    /// A pasta é a raiz de um repositório Git.
    pub git_repo: bool,
    /// `git remote get-url origin`, se houver (spec 008).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub git_remote: Option<String>,
    /// Branch atual (o checkout de agora), se houver.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub git_branch: Option<String>,
    /// Branch principal sugerida: a padrão do `origin` (`origin/HEAD`), senão `main` ou
    /// `master` se existirem, senão a atual.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub git_default_branch: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MachineInfo {
    pub name: String,
    pub home: HomeInfo,
    pub version: &'static str,
}

/// Backend com os projetos que o usam.
#[derive(Debug, Clone, Serialize)]
pub struct BackendView {
    #[serde(flatten)]
    pub backend: Backend,
    pub projects: Vec<String>,
    /// Um repositório por projeto (`{repo}` na URL, D-040).
    pub shared: bool,
    /// Repositório de cada projeto neste backend.
    pub repos: Vec<ProjectRepo>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectRepo {
    pub project: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

fn backend_view(c: &config::Config, b: &Backend) -> BackendView {
    let repos = c
        .projects
        .iter()
        .filter_map(|p| {
            let l = p.lfs.as_ref().filter(|l| l.backend == b.id)?;
            Some(ProjectRepo {
                project: p.id.clone(),
                repo: l.repo.clone(),
                url: b.url_for(l.repo.as_deref()).ok(),
            })
        })
        .collect();
    BackendView {
        projects: backend::users(c, &b.id),
        shared: b.is_shared(),
        repos,
        backend: b.clone(),
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct BackendAdded {
    pub backend: Backend,
    pub cli: String,
    /// O repositório bare do store local foi criado agora (`--init`).
    pub initialized: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BackendRemoved {
    pub backend: Backend,
    pub cli: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

/// Resultado de `lfs use`: o que foi feito e o comando para o usuário commitar o `.lfsconfig`.
#[derive(Debug, Clone, Serialize)]
pub struct LfsApplied {
    #[serde(flatten)]
    pub outcome: MigrationOutcome,
    pub backend: String,
    /// Repositório do projeto no backend compartilhado.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    pub cli: String,
    /// Comandos para commitar o `.lfsconfig` (o app não faz commit, D-016).
    pub commit_hint: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

#[derive(Clone)]
pub struct Workspace {
    pub(crate) home: Home,
    pub(crate) git: GitRunner,
    /// rclone com o `rclone.conf` escolhido (D-018).
    pub(crate) rclone: RcloneRunner,
    /// Programa usado no `rclone authorize` (os testes trocam por um rclone falso).
    pub(crate) rclone_authorize: Option<RcloneRunner>,
    /// `axp.exe` gravado nas tarefas agendadas (spec 006). `None` = ao lado do executável atual.
    pub(crate) axp: Option<PathBuf>,
}

/// Roda trabalho bloqueante (processos git) fora da thread do runtime, levando junto a
/// operação atual (progresso e log, `progress`).
pub(crate) async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    let op = crate::progress::current();
    tokio::task::spawn_blocking(move || crate::progress::with_op(op, f))
        .await
        .map_err(|e| Error::io("task", std::io::Error::other(e.to_string())))?
}

impl Workspace {
    pub fn new(home: Home) -> Self {
        Self::with_git(home, GitRunner::system())
    }

    /// Com um `GitRunner` próprio (os testes isolam a config do Git por ele).
    pub fn with_git(home: Home, git: GitRunner) -> Self {
        let rclone = RcloneRunner::system(home.rclone_config(None));
        Workspace {
            home,
            git,
            rclone,
            rclone_authorize: None,
            axp: None,
        }
    }

    /// Caminho do `axp.exe` que as tarefas agendadas chamam.
    pub fn with_axp_path(mut self, axp: PathBuf) -> Self {
        self.axp = Some(axp);
        self
    }

    /// Troca o rclone (outro `rclone.conf`, variáveis de teste).
    pub fn with_rclone(mut self, rclone: RcloneRunner) -> Self {
        self.rclone = rclone;
        self
    }

    /// Só para testes: programa do `rclone authorize`.
    pub fn with_rclone_authorize(mut self, runner: RcloneRunner) -> Self {
        self.rclone_authorize = Some(runner);
        self
    }

    pub fn home(&self) -> &Home {
        &self.home
    }

    /// `machine_name` vem do cliente (ex.: variável COMPUTERNAME).
    pub fn machine_info(&self, machine_name: Option<String>) -> MachineInfo {
        MachineInfo {
            name: machine_name
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "This PC".into()),
            home: HomeInfo::from(&self.home),
            version: crate::VERSION,
        }
    }

    pub fn list_projects(&self) -> Result<Vec<Project>> {
        Ok(config::load(&self.home)?.projects)
    }

    pub fn get_project(&self, id: &str) -> Result<Project> {
        let c = config::load(&self.home)?;
        project::get(&c, id).cloned()
    }

    /// Wizard, Source step. `kind` forces a kind; `None` detects it.
    pub fn inspect_folder(&self, path: &Path) -> Result<FolderInspection> {
        self.inspect_folder_as(path, None)
    }

    pub fn inspect_folder_as(
        &self,
        path: &Path,
        kind: Option<ProjectKind>,
    ) -> Result<FolderInspection> {
        let path = project::absolute(path)?;
        let info = project::detect(&path, kind)?;
        let c = config::load(&self.home)?;
        // Só lê: raiz do repositório, remoto `origin` e branch atual (nada é alterado).
        let git_repo = self
            .git
            .ok(Some(&path), &["rev-parse", "--show-toplevel"])
            .map(|top| project::same_path(Path::new(top.trim()), &path))
            .unwrap_or(false);
        let read = |args: &[&str]| {
            self.git
                .ok(Some(&path), args)
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        };
        let (git_remote, git_branch, git_default_branch) = if git_repo {
            let current = read(&["symbolic-ref", "--quiet", "--short", "HEAD"]);
            let exists = |r: &str| read(&["rev-parse", "--verify", "--quiet", r]).is_some();
            let default = read(&[
                "symbolic-ref",
                "--quiet",
                "--short",
                "refs/remotes/origin/HEAD",
            ])
            .map(|r| r.strip_prefix("origin/").unwrap_or(&r).to_string())
            .or_else(|| {
                ["main", "master"]
                    .into_iter()
                    .find(|b| {
                        exists(&format!("refs/heads/{b}"))
                            || exists(&format!("refs/remotes/origin/{b}"))
                    })
                    .map(str::to_string)
            })
            .or_else(|| current.clone());
            (read(&["remote", "get-url", "origin"]), current, default)
        } else {
            (None, None, None)
        };
        Ok(FolderInspection {
            registered_as: project::find_by_path(&c, &path).map(|p| p.id.clone()),
            suggested_id: project::suggest_id(&info.name),
            kind: info.kind,
            name: info.name,
            uproject: info.uproject,
            path,
            git_repo,
            git_remote,
            git_branch,
            git_default_branch,
        })
    }

    pub async fn create_project(&self, new: NewProject) -> Result<Created> {
        let mut c = config::load(&self.home)?;
        let at = now();
        let mut project = project::create(&mut c, &new, &at)?;
        // Se o .lfsconfig já aponta para um backend cadastrado, o projeto nasce ligado a ele.
        // Só lê o arquivo; nada roda no repositório.
        let bound = lfs::read_lfsconfig(&project.path)
            .ok()
            .and_then(|f| f.url)
            .and_then(|url| backend::find_by_url(&c, &url).map(|(b, r)| (b.id.clone(), r)));
        if let Some((id, repo)) = bound {
            project.lfs = Some(LfsBinding { backend: id, repo });
            if let Some(p) = c.projects.iter_mut().find(|p| p.id == project.id) {
                p.lfs = project.lfs.clone();
            }
        }
        config::save(&self.home, &c)?;

        // O histórico guarda o caminho absoluto, para o comando ser reproduzível.
        let cli = project::create_command(&NewProject {
            path: project.path.clone(),
            ..new
        });
        let warning = self
            .log(
                NewActivity {
                    status: ActivityStatus::Ok,
                    action: "project create".into(),
                    detail: format!("{} · {}", project.name, project.path.display()),
                    cli: cli.clone(),
                },
                &at,
            )
            .await;
        Ok(Created {
            project,
            cli,
            warning,
        })
    }

    pub async fn remove_project(&self, id: &str) -> Result<Removed> {
        let mut c = config::load(&self.home)?;
        let project = project::remove(&mut c, id)?;
        config::save(&self.home, &c)?;

        let cli = format!("axp project remove {id}");
        let warning = self
            .log(
                NewActivity {
                    status: ActivityStatus::Info,
                    action: "project remove".into(),
                    detail: format!("{} · registration removed, files untouched", project.name),
                    cli: cli.clone(),
                },
                &now(),
            )
            .await;
        Ok(Removed {
            project,
            cli,
            warning,
        })
    }

    // -----------------------------------------------------------------------------------------
    // Backends LFS (spec 003)

    pub fn list_backends(&self) -> Result<Vec<BackendView>> {
        let c = config::load(&self.home)?;
        Ok(c.backends.iter().map(|b| backend_view(&c, b)).collect())
    }

    pub fn get_backend(&self, id: &str) -> Result<BackendView> {
        let c = config::load(&self.home)?;
        Ok(backend_view(&c, backend::get(&c, id)?))
    }

    /// Valida, cria o store local se pedido (`init`) e só então grava a config.
    pub async fn add_backend(&self, new: NewBackend) -> Result<BackendAdded> {
        let mut c = config::load(&self.home)?;
        let at = now();
        let b = backend::create(&mut c, &new, &at)?;
        let mut initialized = false;
        if new.init {
            match b.local_path() {
                Some(store) if b.is_shared() => {
                    initialized = !store.is_dir();
                    std::fs::create_dir_all(&store).map_err(|e| Error::io(&store, e))?;
                }
                Some(store) => {
                    let git = self.git.clone();
                    initialized = blocking(move || lfs::init_local_store(&git, &store)).await?;
                }
                None => {
                    return Err(Error::InvalidBackend(
                        "--init only applies to a local store".into(),
                    ));
                }
            }
        }
        config::save(&self.home, &c)?;
        let cli = backend::add_command(&new, b.kind);
        let warning = self
            .log(
                NewActivity {
                    status: ActivityStatus::Ok,
                    action: "lfs backend add".into(),
                    detail: format!("{} · {}", b.name, b.url),
                    cli: cli.clone(),
                },
                &at,
            )
            .await;
        Ok(BackendAdded {
            backend: b,
            cli,
            initialized,
            warning,
        })
    }

    /// Tira o backend do cadastro. Nada é apagado no store.
    pub async fn remove_backend(&self, id: &str) -> Result<BackendRemoved> {
        let mut c = config::load(&self.home)?;
        let b = backend::remove(&mut c, id)?;
        config::save(&self.home, &c)?;
        let cli = format!("axp lfs backend remove {id}");
        let warning = self
            .log(
                NewActivity {
                    status: ActivityStatus::Info,
                    action: "lfs backend remove".into(),
                    detail: format!(
                        "{} · removed from the list, objects in the store untouched",
                        b.name
                    ),
                    cli: cli.clone(),
                },
                &now(),
            )
            .await;
        Ok(BackendRemoved {
            backend: b,
            cli,
            warning,
        })
    }

    pub async fn test_backend(&self, id: &str) -> Result<TestResult> {
        let b = backend::get(&config::load(&self.home)?, id)?.clone();
        let git = self.git.clone();
        let tmp = self.home.tmp_path();
        blocking(move || match (b.kind, b.local_path()) {
            (BackendKind::Local, Some(store)) if b.is_shared() => {
                Ok(lfs::test_store_folder(&store))
            }
            (BackendKind::Local, Some(store)) => lfs::test_local(&git, &store),
            (BackendKind::Local, None) => Ok(TestResult {
                status: lfs::TestStatus::Error,
                message: format!("invalid local store URL: {}", b.url),
            }),
            // Compartilhado: testa o servidor com um repositório de exemplo.
            _ => lfs::test_http(&git, &tmp, &b.url.replace(backend::REPO, "axp-teste")),
        })
        .await
    }

    pub async fn lfs_status(&self, project_id: &str) -> Result<LfsStatus> {
        let c = config::load(&self.home)?;
        let p = project::get(&c, project_id)?.clone();
        let git = self.git.clone();
        blocking(move || {
            lfs::status(&git, &p.path, |url| {
                backend::find_by_url(&c, url).map(|(b, _)| b.id.clone())
            })
        })
        .await
    }

    /// Repositório e `lfs.url` do projeto no backend. Sem `repo`: o que o projeto já usa
    /// nesse backend, o do `.lfsconfig` atual se for deste backend, ou o nome do projeto.
    /// Recusa uma URL que já é de outro projeto (D-040).
    fn lfs_target(
        c: &config::Config,
        p: &Project,
        b: &Backend,
        repo: Option<&str>,
    ) -> Result<(Option<String>, String)> {
        let repo = if !b.is_shared() {
            None
        } else if let Some(r) = repo.map(str::trim).filter(|r| !r.is_empty()) {
            Some(backend::validate_repo(r)?)
        } else {
            let bound = p
                .lfs
                .as_ref()
                .filter(|l| l.backend == b.id)
                .and_then(|l| l.repo.clone());
            let current = || {
                lfs::read_lfsconfig(&p.path)
                    .ok()
                    .and_then(|f| f.url)
                    .and_then(|u| b.match_url(&u).flatten())
            };
            Some(
                bound
                    .or_else(current)
                    .unwrap_or_else(|| backend::suggest_repo(&p.name)),
            )
        };
        let url = b.url_for(repo.as_deref())?;
        if let Some(other) = backend::url_owner(c, &url, &p.id) {
            return Err(Error::LfsUrlInUse {
                url,
                project: other,
            });
        }
        Ok((repo, url))
    }

    /// O que `lfs use` faria, sem transferir nem gravar nada ("Simular migração").
    pub async fn lfs_plan(
        &self,
        project_id: &str,
        backend_id: &str,
        repo: Option<&str>,
    ) -> Result<MigrationPlan> {
        let c = config::load(&self.home)?;
        let p = project::get(&c, project_id)?.clone();
        let b = backend::get(&c, backend_id)?;
        let (_, url) = Self::lfs_target(&c, &p, b, repo)?;
        let git = self.git.clone();
        blocking(move || lfs::plan(&git, &p.path, &url)).await
    }

    /// Aplica o backend ao projeto: grava o `.lfsconfig` ou migra os objetos e confere antes.
    pub async fn lfs_use(
        &self,
        project_id: &str,
        backend_id: &str,
        repo: Option<&str>,
        opts: lfs::MigrateOptions,
    ) -> Result<LfsApplied> {
        let c = config::load(&self.home)?;
        let p = project::get(&c, project_id)?.clone();
        let b = backend::get(&c, backend_id)?.clone();
        let (repo, url) = Self::lfs_target(&c, &p, &b, repo)?;
        let cli = format!(
            "axp lfs use {project_id} {backend_id}{}{}{}",
            repo.as_deref()
                .map(|r| format!(" --repo {r}"))
                .unwrap_or_default(),
            if opts.from_local { " --from-local" } else { "" },
            if opts.accept_missing {
                " --accept-missing"
            } else {
                ""
            }
        );
        let at = now();

        let git = self.git.clone();
        let tmp = self.home.tmp_path();
        let path = p.path.clone();
        // Store compartilhado: o repositório bare deste projeto nasce agora, se faltar.
        let new_store = (b.is_shared() && b.kind == BackendKind::Local)
            .then(|| backend::path_from_file_url(&url))
            .flatten();
        let result = blocking(move || {
            let plan = lfs::plan(&git, &path, &url)?;
            if let Some(store) = new_store.filter(|_| plan.action != PlanAction::Nothing) {
                lfs::init_local_store(&git, &store)?;
            }
            lfs::migrate(&git, &tmp, &path, &plan, opts)
        })
        .await;

        let outcome = match result {
            Ok(o) => o,
            Err(e) => {
                self.log(
                    NewActivity {
                        status: ActivityStatus::Error,
                        action: "lfs use".into(),
                        detail: format!("{} → {} · {e}", p.name, b.name),
                        cli,
                    },
                    &at,
                )
                .await;
                return Err(e);
            }
        };

        if outcome.blocked {
            let warning = self
                .log(
                    NewActivity {
                        status: ActivityStatus::Error,
                        action: "lfs use".into(),
                        detail: format!(
                            "{} → {} · .lfsconfig not written: {} objects are neither in the folder nor at the destination",
                            p.name,
                            b.name,
                            outcome.missing.len()
                        ),
                        cli: cli.clone(),
                    },
                    &at,
                )
                .await;
            return Ok(LfsApplied {
                outcome,
                backend: backend_id.to_string(),
                repo,
                cli,
                commit_hint: Vec::new(),
                warning,
            });
        }

        // Vínculo só depois do .lfsconfig gravado (princípio V). Relê a config para não
        // sobrescrever mudanças feitas enquanto a migração rodava.
        let mut c = config::load(&self.home)?;
        if let Some(proj) = c.projects.iter_mut().find(|x| x.id == project_id) {
            proj.lfs = Some(LfsBinding {
                backend: backend_id.to_string(),
                repo: repo.clone(),
            });
        }
        config::save(&self.home, &c)?;

        let plan = &outcome.plan;
        let detail = match plan.action {
            PlanAction::Nothing => format!("{} already uses {}", p.name, b.name),
            PlanAction::WriteConfig => format!("{} → {} · .lfsconfig written", p.name, b.name),
            PlanAction::Migrate => format!(
                "{} → {} · {} objects migrated and verified by SHA-256",
                p.name, b.name, plan.objects
            ),
        };
        let commit_hint = if plan.git_repo && outcome.lfsconfig.is_some() {
            let dir = p.path.display().to_string();
            vec![
                format!("git -C \"{dir}\" add .lfsconfig"),
                format!(
                    "git -C \"{dir}\" commit -m \"LFS: use the {backend_id} backend\" -- .lfsconfig"
                ),
            ]
        } else {
            Vec::new()
        };
        let warning = self
            .log(
                NewActivity {
                    status: ActivityStatus::Ok,
                    action: "lfs use".into(),
                    detail,
                    cli: cli.clone(),
                },
                &at,
            )
            .await;
        Ok(LfsApplied {
            outcome,
            backend: backend_id.to_string(),
            repo,
            cli,
            commit_hint,
            warning,
        })
    }

    pub async fn activity(&self, limit: u32) -> Result<Vec<Activity>> {
        // Sem banco ainda: histórico vazio, sem criar arquivo só para ler.
        if !self.home.db_path().exists() {
            return Ok(Vec::new());
        }
        let store = ActivityStore::open(&self.home).await?;
        let list = store.list(limit).await;
        store.close().await;
        list
    }

    pub(crate) async fn log(&self, entry: NewActivity, at: &str) -> Option<String> {
        let result = async {
            let store = ActivityStore::open(&self.home).await?;
            let r = store.record(entry, at).await;
            store.close().await;
            r
        }
        .await;
        result
            .err()
            .map(|e| format!("action done, but the history failed: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{fake_unreal_project, temp_dir, temp_home};

    #[tokio::test]
    async fn cria_lista_e_registra_atividade() {
        let (_h, home) = temp_home();
        let d = temp_dir();
        let path = fake_unreal_project(d.path(), "MeuJogo", Some("5.4"));
        let tg = crate::testutil::TestGit::new(d.path());
        let ws = Workspace::with_git(home, tg.runner.clone());

        let insp = ws.inspect_folder(&path).unwrap();
        assert_eq!(insp.suggested_id, "meu-jogo");
        assert!(insp.registered_as.is_none());
        assert!(!insp.git_repo);
        assert!(insp.git_remote.is_none());

        let created = ws
            .create_project(NewProject {
                id: "meujogo".into(),
                path: path.clone(),
                remote: Some("dono/meujogo".into()),
                ..Default::default()
            })
            .await
            .unwrap();
        assert!(created.warning.is_none());
        assert!(
            created
                .cli
                .starts_with("axp project create meujogo --path ")
        );

        assert_eq!(ws.list_projects().unwrap().len(), 1);
        assert_eq!(ws.get_project("meujogo").unwrap().name, "MeuJogo");
        assert_eq!(
            ws.inspect_folder(&path).unwrap().registered_as.as_deref(),
            Some("meujogo")
        );

        let act = ws.activity(10).await.unwrap();
        assert_eq!(act.len(), 1);
        assert_eq!(act[0].action, "project create");
        assert_eq!(act[0].cli, created.cli);
    }

    #[tokio::test]
    async fn falha_de_validacao_nao_grava_nada() {
        let (_h, home) = temp_home();
        let d = temp_dir();
        let ws = Workspace::new(home.clone());
        let err = ws
            .create_project(NewProject {
                id: "x".into(),
                path: d.path().into(),
                ..Default::default()
            })
            .await
            .unwrap_err();
        // No .uproject and no Git: not a project (B-011).
        assert_eq!(err.code(), "not_a_git_repo");
        assert!(!home.config_path().exists());
        assert!(!home.db_path().exists());
    }

    #[tokio::test]
    async fn remove_mantem_arquivos() {
        let (_h, home) = temp_home();
        let d = temp_dir();
        let path = fake_unreal_project(d.path(), "Jogo", None);
        let ws = Workspace::new(home);
        ws.create_project(NewProject {
            id: "jogo".into(),
            path: path.clone(),
            ..Default::default()
        })
        .await
        .unwrap();
        ws.remove_project("jogo").await.unwrap();
        assert!(ws.list_projects().unwrap().is_empty());
        assert!(path.join("Jogo.uproject").exists());
        assert_eq!(ws.activity(10).await.unwrap().len(), 2);
    }

    #[tokio::test]
    async fn inspecao_le_o_remoto_e_a_branch_do_git() {
        let d = temp_dir();
        let (ws, tg) = ws_com_git(d.path()).await;
        let path = fake_unreal_project(d.path(), "ComGit", None);
        let git = |args: &[&str]| tg.runner.ok(Some(&path), args).unwrap();
        git(&["init", "--quiet", "-b", "develop"]);
        git(&["remote", "add", "origin", "git@git.local:time/comgit.git"]);
        let insp = ws.inspect_folder(&path).unwrap();
        assert!(insp.git_repo);
        assert_eq!(
            insp.git_remote.as_deref(),
            Some("git@git.local:time/comgit.git")
        );
        assert_eq!(insp.git_branch.as_deref(), Some("develop"));
        // Sem commits nem main/master: a sugestão é a atual.
        assert_eq!(insp.git_default_branch.as_deref(), Some("develop"));

        // Checkout numa branch de trabalho com main existindo: sugere main.
        git(&["commit", "--quiet", "--allow-empty", "-m", "x"]);
        git(&["branch", "main"]);
        git(&["switch", "--quiet", "-c", "085-uma-feature"]);
        let insp = ws.inspect_folder(&path).unwrap();
        assert_eq!(insp.git_branch.as_deref(), Some("085-uma-feature"));
        assert_eq!(insp.git_default_branch.as_deref(), Some("main"));

        // origin/HEAD manda: é a branch padrão do remoto.
        git(&["update-ref", "refs/remotes/origin/develop", "HEAD"]);
        git(&[
            "symbolic-ref",
            "refs/remotes/origin/HEAD",
            "refs/remotes/origin/develop",
        ]);
        let insp = ws.inspect_folder(&path).unwrap();
        assert_eq!(insp.git_default_branch.as_deref(), Some("develop"));
    }

    async fn ws_com_git(d: &std::path::Path) -> (Workspace, crate::testutil::TestGit) {
        let tg = crate::testutil::TestGit::new(d);
        let ws = Workspace::with_git(Home::at(d.join("home")), tg.runner.clone());
        (ws, tg)
    }

    #[tokio::test]
    async fn backend_local_com_init_teste_e_remocao() {
        let d = temp_dir();
        let (ws, _tg) = ws_com_git(d.path()).await;
        let store = d.path().join("LFS Store").join("meujogo.git");
        let added = ws
            .add_backend(NewBackend {
                id: "casa".into(),
                kind: "local".into(),
                path: Some(store.clone()),
                init: true,
                ..Default::default()
            })
            .await
            .unwrap();
        assert!(added.initialized);
        assert!(added.backend.url.starts_with("file:///"));
        assert!(added.cli.contains("--init"));
        assert_eq!(ws.list_backends().unwrap().len(), 1);

        let t = ws.test_backend("casa").await.unwrap();
        assert_eq!(t.status, lfs::TestStatus::Ok, "{}", t.message);

        ws.remove_backend("casa").await.unwrap();
        assert!(ws.list_backends().unwrap().is_empty());
        assert!(store.join("HEAD").exists(), "o store não é apagado");
        let acts: Vec<_> = ws
            .activity(10)
            .await
            .unwrap()
            .into_iter()
            .map(|a| a.action)
            .collect();
        assert_eq!(acts, ["lfs backend remove", "lfs backend add"]);
    }

    #[tokio::test]
    async fn projeto_com_lfsconfig_de_backend_cadastrado_nasce_ligado() {
        let d = temp_dir();
        let (ws, _tg) = ws_com_git(d.path()).await;
        let added = ws
            .add_backend(NewBackend {
                id: "casa".into(),
                kind: "http".into(),
                url: Some("https://lfs.example.invalid/meujogo".into()),
                ..Default::default()
            })
            .await
            .unwrap();
        let path = fake_unreal_project(d.path(), "Meujogo", Some("5.4"));
        std::fs::write(
            path.join(".lfsconfig"),
            format!("[lfs]\n\turl = {}\n", added.backend.url),
        )
        .unwrap();
        let other = fake_unreal_project(&d.path().join("outro"), "Outro", Some("5.4"));

        let a = ws
            .create_project(NewProject {
                id: "meujogo".into(),
                path,
                ..Default::default()
            })
            .await
            .unwrap();
        let b = ws
            .create_project(NewProject {
                id: "outro".into(),
                path: other,
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(
            a.project.lfs.as_ref().map(|l| l.backend.as_str()),
            Some("casa")
        );
        assert!(b.project.lfs.is_none());
        assert_eq!(
            ws.get_project("meujogo").unwrap().lfs.unwrap().backend,
            "casa"
        );
        assert_eq!(ws.list_backends().unwrap()[0].projects, ["meujogo"]);
    }

    #[tokio::test]
    async fn init_falhando_nao_grava_backend() {
        let d = temp_dir();
        let (ws, _tg) = ws_com_git(d.path()).await;
        // Repositório único (pasta .git) já com outro conteúdo: o init recusa.
        let cheia = d.path().join("cheia.git");
        std::fs::create_dir_all(&cheia).unwrap();
        std::fs::write(cheia.join("x.txt"), "x").unwrap();
        let err = ws
            .add_backend(NewBackend {
                id: "casa".into(),
                kind: "local".into(),
                path: Some(cheia),
                init: true,
                ..Default::default()
            })
            .await
            .unwrap_err();
        assert_eq!(err.code(), "invalid_backend");
        assert!(ws.list_backends().unwrap().is_empty());
    }

    #[tokio::test]
    async fn lfs_use_migra_vincula_e_recusa_remover_backend_em_uso() {
        let d = temp_dir();
        let (ws, tg) = ws_com_git(d.path()).await;
        let a = tg.bare(&d.path().join("A.git"));
        let proj = tg.lfs_repo(
            &d.path().join("Jogo"),
            &backend::file_url(&a),
            &[("a.bin", 4000)],
        );
        std::fs::write(proj.join("Jogo.uproject"), r#"{"FileVersion":3}"#).unwrap();
        ws.create_project(NewProject {
            id: "jogo".into(),
            path: proj.clone(),
            ..Default::default()
        })
        .await
        .unwrap();
        for (id, store) in [("velho", &a), ("novo", &d.path().join("B.git"))] {
            ws.add_backend(NewBackend {
                id: id.into(),
                kind: "local".into(),
                path: Some(store.to_path_buf()),
                init: true,
                ..Default::default()
            })
            .await
            .unwrap();
        }

        let st = ws.lfs_status("jogo").await.unwrap();
        assert_eq!(st.backend.as_deref(), Some("velho"));
        assert_eq!(st.objects, 1);

        let plan = ws.lfs_plan("jogo", "novo", None).await.unwrap();
        assert_eq!(plan.action, PlanAction::Migrate);

        let applied = ws
            .lfs_use("jogo", "novo", None, Default::default())
            .await
            .unwrap();
        assert_eq!(applied.outcome.steps.len(), 5);
        assert_eq!(applied.commit_hint.len(), 2);
        assert_eq!(
            ws.lfs_status("jogo").await.unwrap().backend.as_deref(),
            Some("novo")
        );
        assert_eq!(ws.get_project("jogo").unwrap().lfs.unwrap().backend, "novo");
        let err = ws.remove_backend("novo").await.unwrap_err();
        assert_eq!(err.code(), "backend_in_use");
        assert_eq!(ws.activity(1).await.unwrap()[0].action, "lfs use");
    }

    #[tokio::test]
    async fn store_compartilhado_da_um_repositorio_para_cada_projeto() {
        let d = temp_dir();
        let (ws, tg) = ws_com_git(d.path()).await;
        let origem = tg.bare(&d.path().join("origem.git"));
        let store = d.path().join("Store");
        let added = ws
            .add_backend(NewBackend {
                id: "casa".into(),
                kind: "local".into(),
                path: Some(store.clone()),
                init: true,
                ..Default::default()
            })
            .await
            .unwrap();
        assert!(added.initialized && store.is_dir());
        assert!(added.backend.url.ends_with("/Store/{repo}.git"));
        assert_eq!(
            ws.test_backend("casa").await.unwrap().status,
            lfs::TestStatus::Ok
        );

        for (id, name) in [("um", "JogoUm"), ("dois", "JogoDois")] {
            let proj = tg.lfs_repo(
                &d.path().join(name),
                &backend::file_url(&origem),
                &[(&format!("{id}.bin"), 3000)],
            );
            std::fs::write(proj.join(format!("{name}.uproject")), "{}").unwrap();
            ws.create_project(NewProject {
                id: id.into(),
                path: proj,
                ..Default::default()
            })
            .await
            .unwrap();
        }
        let a = ws
            .lfs_use("um", "casa", None, Default::default())
            .await
            .unwrap();
        assert_eq!(a.repo.as_deref(), Some("JogoUm"));
        assert!(store.join("JogoUm.git").join("HEAD").is_file());
        assert_eq!(tg.store_objects(&store.join("JogoUm.git")).len(), 1);

        // Mesmo nome de repositório de outro projeto: recusado antes de mexer em algo.
        let err = ws
            .lfs_use("dois", "casa", Some("JogoUm"), Default::default())
            .await
            .unwrap_err();
        assert_eq!(err.code(), "lfs_url_in_use");
        let err = ws
            .lfs_plan("dois", "casa", Some("jogoum"))
            .await
            .unwrap_err();
        assert_eq!(err.code(), "lfs_url_in_use");

        let b = ws
            .lfs_use("dois", "casa", None, Default::default())
            .await
            .unwrap();
        assert_eq!(b.repo.as_deref(), Some("JogoDois"));
        assert_eq!(tg.store_objects(&store.join("JogoDois.git")).len(), 1);
        assert_eq!(tg.store_objects(&store.join("JogoUm.git")).len(), 1);

        let view = ws.get_backend("casa").unwrap();
        assert!(view.shared);
        assert_eq!(view.projects, ["um", "dois"]);
        assert_eq!(view.repos[1].repo.as_deref(), Some("JogoDois"));
        // De novo: nada a fazer, mesmo repositório.
        let again = ws
            .lfs_use("dois", "casa", None, Default::default())
            .await
            .unwrap();
        assert_eq!(again.outcome.plan.action, PlanAction::Nothing);
        assert_eq!(
            ws.lfs_status("dois").await.unwrap().backend.as_deref(),
            Some("casa")
        );
    }

    #[tokio::test]
    async fn lfs_use_com_erro_registra_atividade_de_erro() {
        let d = temp_dir();
        let (ws, tg) = ws_com_git(d.path()).await;
        let a = tg.bare(&d.path().join("A.git"));
        let proj = tg.lfs_repo(
            &d.path().join("Jogo"),
            &backend::file_url(&a),
            &[("a.bin", 10)],
        );
        std::fs::write(proj.join("Jogo.uproject"), r#"{"FileVersion":3}"#).unwrap();
        ws.create_project(NewProject {
            id: "jogo".into(),
            path: proj,
            ..Default::default()
        })
        .await
        .unwrap();
        // Backend cadastrado sem --init: a pasta não existe.
        ws.add_backend(NewBackend {
            id: "nada".into(),
            kind: "local".into(),
            path: Some(d.path().join("nao-existe.git")),
            ..Default::default()
        })
        .await
        .unwrap();
        let err = ws
            .lfs_use("jogo", "nada", None, Default::default())
            .await
            .unwrap_err();
        assert_eq!(err.code(), "migration_failed");
        let last = &ws.activity(1).await.unwrap()[0];
        assert_eq!(
            (last.action.as_str(), last.status),
            ("lfs use", ActivityStatus::Error)
        );
        assert!(ws.get_project("jogo").unwrap().lfs.is_none());
    }

    #[test]
    fn hora_em_rfc3339() {
        let t = now();
        assert!(t.ends_with('Z'), "{t}");
        assert!(OffsetDateTime::parse(&t, &Rfc3339).is_ok());
    }
}
