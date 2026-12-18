//! `axp`: a CLI do AxChemy Asset Pipeline.
//!
//! Toda ação da interface tem um comando equivalente aqui (constituição, princípio II).
//! Com `--json`, a saída é um objeto estável: `{"ok":true,"data":...}` ou
//! `{"ok":false,"error":{"code":...,"message":...}}`.

use std::path::PathBuf;
use std::process::ExitCode;

use axp_core::backend::NewBackend;
use axp_core::lfs::{PlanAction, Source, TestStatus};
use axp_core::project::{NewProject, ProjectKind};
use axp_core::{ErrorInfo, Home, Workspace};
use clap::{Parser, Subcommand};
use serde::Serialize;

mod backup_cmd;
mod config_cmd;
mod project_cmd;
mod remote_cmd;
mod schedule_cmd;
mod settings_cmd;
use backup_cmd::BackupCmd;
use remote_cmd::RemoteCmd;
use schedule_cmd::ScheduleCmd;
use settings_cmd::SettingsCmd;

#[derive(Debug, Parser)]
#[command(
    name = "axp",
    version = axp_core::VERSION,
    about = "AxChemy Asset Pipeline: Git + LFS projects (any repository, Unreal included), LFS backends and three-layer backups"
)]
struct Cli {
    /// JSON output (stable, for agents and scripts)
    #[arg(long, global = true)]
    json: bool,

    /// Data folder (same as AXP_HOME; used by the scheduled tasks)
    #[arg(long, global = true, value_name = "FOLDER")]
    home: Option<PathBuf>,

    /// Shows the phases, the progress and every git/restic/rclone command on stderr
    #[arg(long, short = 'v', global = true)]
    verbose: bool,

    /// Appends the run's log to this file. With debugging on
    /// (`axp settings set --debug on`), the log has the full output of every command
    #[arg(long, global = true, value_name = "FILE")]
    log_file: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Shows the core name and version
    Info,
    /// Shows the data folder (config and database) in use, or chooses another (`axp home set`)
    Home {
        #[command(subcommand)]
        cmd: Option<HomeCmd>,
    },
    /// External tools (git, git-lfs, rclone, restic): version or how to install
    Tools,
    /// Settings: password vault, scheduler and the tasks' axp.exe
    #[command(subcommand)]
    Settings(SettingsCmd),
    /// Export and import the configuration (projects, backends, backups, history)
    #[command(subcommand)]
    Config(config_cmd::ConfigCmd),
    /// Projetos registrados
    #[command(subcommand)]
    Project(ProjectCmd),
    /// Action history
    #[command(subcommand)]
    Activity(ActivityCmd),
    /// LFS backends and the projects' .lfsconfig
    #[command(subcommand)]
    Lfs(LfsCmd),
    /// rclone remotes (Drive, SFTP, S3, local folder): setup, test, limits and copy
    #[command(subcommand)]
    Remote(RemoteCmd),
    /// Backups with Restic: repositories, jobs, snapshots, check and restore
    #[command(subcommand)]
    Backup(BackupCmd),
    /// Schedules in the Windows Task Scheduler (\AxChemy\ folder)
    #[command(subcommand)]
    Schedule(ScheduleCmd),
}

#[derive(Debug, Subcommand)]
enum LfsCmd {
    /// Registered backends (where the binaries live)
    #[command(subcommand)]
    Backend(BackendCmd),
    /// Shows the .lfsconfig, the backend and the LFS objects of a project
    Status {
        /// Project id
        project: String,
    },
    /// Applies a backend to the project; if objects already exist in another one, migrates and verifies first
    Use {
        /// Project id
        project: String,
        /// Backend id
        backend: String,
        /// Only shows the plan, without transferring or writing anything
        #[arg(long)]
        dry_run: bool,
        /// Name of the project's repository in a shared backend (default: the one the project
        /// already uses, or the project name)
        #[arg(long)]
        repo: Option<String>,
        /// Does not download from the source (e.g. GitHub LFS blocked): uses only the objects in the folder
        #[arg(long)]
        from_local: bool,
        /// With --from-local: writes the .lfsconfig even with objects that are neither in the folder
        /// nor at the destination
        #[arg(long, requires = "from_local")]
        accept_missing: bool,
    },
}

#[derive(Debug, Subcommand)]
enum BackendCmd {
    /// Adds a backend
    Add {
        /// Short id: lowercase letters, digits and '-' (e.g. home)
        id: String,
        /// local, forgejo (or gitea), github, azure or http
        #[arg(long)]
        kind: String,
        /// Display name
        #[arg(long)]
        name: Option<String>,
        /// local: store folder; each project gets <folder>\<repo>.git (e.g. X:\LFSStore).
        /// A folder ending in .git becomes a single-repository backend, as before
        #[arg(long)]
        path: Option<PathBuf>,
        /// forgejo: server address (e.g. https://git.local)
        #[arg(long)]
        server: Option<String>,
        /// forgejo/github: owner (one repository per project) or owner/name;
        /// azure: org/project or org/project/repo
        #[arg(long)]
        repo: Option<String>,
        /// http: full Batch API URL
        #[arg(long)]
        url: Option<String>,
        /// local: creates the store folder (or the bare repository, if it ends in .git)
        #[arg(long)]
        init: bool,
    },
    /// Lists the backends
    List,
    /// Shows a backend
    Show { id: String },
    /// Removes a backend from the list (refused if a project uses it; nothing is deleted in the store)
    Remove { id: String },
    /// Tests the connection to the backend
    Test { id: String },
}

#[derive(Debug, Subcommand)]
enum ProjectCmd {
    /// Registers a project: any Git repository, or an Unreal project (with a .uproject)
    Create {
        /// Short id: lowercase letters, digits and '-' (e.g. mygame)
        id: String,
        /// Project folder (root of the Git repository, or the folder with the .uproject)
        #[arg(long)]
        path: PathBuf,
        /// Display name (default: the .uproject name or the folder name)
        #[arg(long)]
        name: Option<String>,
        /// URL of the code's Git remote, on any server (https://..., ssh://...,
        /// git@server:owner/game.git). `--repo` is also accepted; `owner/name` becomes GitHub.
        #[arg(long, visible_alias = "repo", value_name = "URL")]
        remote: Option<String>,
        /// Main branch (default: main)
        #[arg(long)]
        branch: Option<String>,
        /// Kind of project: generic (any Git repository) or unreal (needs a .uproject).
        /// Default: unreal when the folder has a .uproject, otherwise generic
        #[arg(long, value_name = "KIND")]
        kind: Option<ProjectKind>,
    },
    /// Lists the registered projects
    List,
    /// Shows a project
    Show { id: String },
    /// Removes a project's registration (deletes no file)
    Remove { id: String },
    /// Opens the project folder in Explorer
    Open { id: String },
    /// Checks the LFS integrity (objects, SHA-256, pointers, backend); read-only
    Check {
        id: String,
        /// Does not compute SHA-256 (only checks that the objects exist)
        #[arg(long)]
        quick: bool,
    },
    /// Sends the missing LFS objects to the backend and verifies them; does not touch the code
    Sync {
        id: String,
        /// Only shows what would be sent and the state of the code
        #[arg(long)]
        dry_run: bool,
    },
    /// Recent commits and app actions on the project
    History {
        id: String,
        #[arg(long, default_value_t = 30)]
        limit: u32,
    },
    /// Restores a version into a new or empty folder (never overwrites) and verifies it by SHA-256
    Restore {
        id: String,
        /// Tag, branch, hash or main~3
        #[arg(long)]
        rev: String,
        /// Destination folder (new or empty, outside the project)
        #[arg(long)]
        to: PathBuf,
    },
    /// Prints instructions for AGENTS.md (cloud agents cannot reach the local store)
    Agents { id: String },
}

#[derive(Debug, Subcommand)]
enum HomeCmd {
    /// Switches to this data folder (moves or deletes nothing in the previous folder)
    Set {
        /// Full path of the folder (created if missing; never inside a Cargo target/)
        pasta: PathBuf,
    },
}

#[derive(Debug, Subcommand)]
enum ActivityCmd {
    /// Lists the most recent actions
    List {
        /// How many actions to show
        #[arg(long, default_value_t = 20)]
        limit: u32,
    },
}

/// Development build: without a chosen folder there is no default (D-033).
const DEV: bool = cfg!(debug_assertions);

/// File that remembers the chosen folder: AXP_LOCATION_FILE, or the default (D-033).
fn location_file() -> Option<PathBuf> {
    std::env::var_os("AXP_LOCATION_FILE")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| axp_core::location::default_file(DEV))
}

/// Data folder: --home/AXP_HOME, the chosen folder or, outside development,
/// %APPDATA%\AxChemy (DECISIONS D-006, D-033).
fn resolve_home(flag: Option<PathBuf>) -> axp_core::Result<Home> {
    let env = flag
        .map(std::ffi::OsString::from)
        .or_else(|| std::env::var_os("AXP_HOME"));
    let chosen = match location_file() {
        Some(f) => axp_core::location::read(&f)?,
        None => None,
    };
    Home::resolve(env, chosen, DEV)
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    let json = cli.json;
    match run(cli).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            if json {
                println!(
                    "{}",
                    serde_json::json!({ "ok": false, "error": ErrorInfo::from(&e) })
                );
            } else {
                eprintln!("erro: {e}");
            }
            ExitCode::FAILURE
        }
    }
}

pub(crate) fn print_json<T: Serialize>(data: &T) {
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({ "ok": true, "data": data }))
            .expect("serialize output")
    );
}

async fn run(cli: Cli) -> axp_core::Result<()> {
    let json = cli.json;
    let Some(command) = cli.command else {
        use clap::CommandFactory;
        Cli::command()
            .print_help()
            .expect("falha ao imprimir a ajuda");
        println!();
        return Ok(());
    };

    if let Command::Info = command {
        let info = axp_core::app_info();
        if json {
            print_json(&info);
        } else {
            println!("{} {}", info.name, info.version);
        }
        return Ok(());
    }

    if let Command::Home {
        cmd: Some(HomeCmd::Set { pasta }),
    } = &command
    {
        let file = location_file().ok_or(axp_core::Error::NoHome)?;
        let dir = axp_core::location::write(&file, pasta)?;
        if json {
            print_json(&serde_json::json!({ "data_dir": dir, "location_file": file }));
        } else {
            println!("data folder: {}", dir.display());
            println!("(choice saved in {})", file.display());
        }
        return Ok(());
    }

    let home = resolve_home(cli.home.clone())?;
    // rclone.conf: AXP_RCLONE_CONFIG, ou dentro da pasta de dados quando ela não é a padrão,
    // ou o padrão do rclone (DECISIONS D-018).
    let rclone = axp_core::rclone::RcloneRunner::system(
        home.rclone_config(std::env::var_os("AXP_RCLONE_CONFIG")),
    );
    let mut ws = Workspace::new(home).with_rclone(rclone);
    // As tarefas agendadas chamam este mesmo executável.
    if let Ok(exe) = std::env::current_exe() {
        ws = ws.with_axp_path(exe);
    }
    // Registro geral do dia (D-042): cada execução do `axp`, inclusive as agendadas, com os
    // argumentos sem senhas, o tempo e o resultado.
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let title =
        axp_core::progress::redact(&raw.iter().map(String::as_str).collect::<Vec<_>>()).join(" ");
    let root = ws.home().root().to_path_buf();
    let started = std::time::Instant::now();
    let result = if !cli.verbose && cli.log_file.is_none() {
        dispatch(&ws, command, json).await
    } else {
        let sink = cli.verbose.then(verbose_sink);
        let debug = ws.app_settings().debug;
        let op = match &cli.log_file {
            Some(f) => {
                axp_core::progress::Op::to_file("axp", format!("axp {title}"), sink, f, debug)
            }
            None => axp_core::progress::Op::new("axp", format!("axp {title}"), sink, None, debug),
        };
        axp_core::progress::scope(op, dispatch(&ws, command, json)).await
    };
    let secs = started.elapsed().as_secs_f64();
    let entry = match &result {
        Ok(()) => (
            "info".to_string(),
            format!("cli: axp {title} · ok ({secs:.1} s)"),
        ),
        Err(e) => (
            "error".to_string(),
            format!("cli: axp {title} · failed ({secs:.1} s): {e}"),
        ),
    };
    let _ = axp_core::progress::app_log(&root, &[entry]);
    result
}

/// `--verbose`: phases, progress (at most every 2 s) and log on stderr.
fn verbose_sink() -> axp_core::progress::Sink {
    use axp_core::progress::{EventKind, human_bytes};
    let last = std::sync::Mutex::new(std::time::Instant::now());
    std::sync::Arc::new(move |e: &axp_core::progress::OpEvent| match e.kind {
        EventKind::Start | EventKind::End => {}
        EventKind::Phase => {
            let total = match (e.total, e.bytes_total) {
                (0, 0) => String::new(),
                (t, 0) => format!(" ({t})"),
                (t, b) => format!(" ({t}, {})", human_bytes(b)),
            };
            eprintln!("» {}{total}", e.label);
        }
        EventKind::Progress => {
            let mut l = last.lock().expect("progress clock");
            let finished = e.total > 0 && e.done >= e.total;
            if l.elapsed() < std::time::Duration::from_secs(2) && !finished {
                return;
            }
            *l = std::time::Instant::now();
            let pct = (e.bytes_done * 100)
                .checked_div(e.bytes_total)
                .or_else(|| (e.done * 100).checked_div(e.total))
                .map(|p| format!("{p:>3}% "))
                .unwrap_or_default();
            let items = if e.total > 0 {
                format!("{}/{}", e.done, e.total)
            } else {
                e.done.to_string()
            };
            let bytes = if e.bytes_total > 0 {
                format!(
                    " · {} of {}",
                    human_bytes(e.bytes_done),
                    human_bytes(e.bytes_total)
                )
            } else {
                String::new()
            };
            eprintln!("  {pct}{items}{bytes}");
        }
        EventKind::Log => {
            if let Some(line) = &e.line {
                eprintln!("  {line}");
            }
        }
    })
}

async fn dispatch(ws: &Workspace, command: Command, json: bool) -> axp_core::Result<()> {
    match command {
        Command::Info => unreachable!(),
        Command::Home { cmd: Some(_) } => unreachable!(),
        Command::Settings(cmd) => settings_cmd::run(ws, cmd, json)?,
        Command::Config(cmd) => config_cmd::run(ws, cmd, json).await?,
        Command::Tools => {
            let info = ws.tools().await;
            if json {
                print_json(&info);
            } else {
                for t in &info.tools {
                    match &t.version {
                        Some(v) => println!("ok     {:<8} {v}", t.id),
                        None => println!(
                            "falta  {:<8} instale: {}  ({})",
                            t.id, t.install, t.needed_for
                        ),
                    }
                }
            }
        }
        Command::Home { cmd: None } => {
            let info = axp_core::home::HomeInfo::from(ws.home());
            if json {
                print_json(&info);
            } else {
                println!("folder: {}", info.root.display());
                println!("source: {}", info.source.as_str());
                println!("config: {}", info.config.display());
                println!("banco:  {}", info.db.display());
            }
        }
        Command::Project(cmd) => project(ws, cmd, json).await?,
        Command::Lfs(cmd) => lfs(ws, cmd, json).await?,
        Command::Remote(cmd) => remote_cmd::run(ws, cmd, json).await?,
        Command::Backup(cmd) => backup_cmd::run(ws, cmd, json).await?,
        Command::Schedule(cmd) => schedule_cmd::run(ws, cmd, json).await?,
        Command::Activity(ActivityCmd::List { limit }) => {
            let list = ws.activity(limit).await?;
            if json {
                print_json(&list);
            } else if list.is_empty() {
                println!("No actions recorded yet.");
            } else {
                for a in list {
                    println!(
                        "{}  {:<5}  {:<16}  {}\n      {}",
                        a.at,
                        format!("{:?}", a.status).to_lowercase(),
                        a.action,
                        a.detail,
                        a.cli
                    );
                }
            }
        }
    }
    Ok(())
}

async fn project(ws: &Workspace, cmd: ProjectCmd, json: bool) -> axp_core::Result<()> {
    match cmd {
        ProjectCmd::Create {
            id,
            path,
            name,
            remote,
            branch,
            kind,
        } => {
            let created = ws
                .create_project(NewProject {
                    id,
                    path,
                    name,
                    remote,
                    branch,
                    kind,
                })
                .await?;
            if json {
                print_json(&created);
            } else {
                let p = &created.project;
                println!(
                    "Project '{}' registered: {} ({})",
                    p.id,
                    p.name,
                    p.path.display()
                );
                if let Some(w) = &created.warning {
                    eprintln!("warning: {w}");
                }
            }
        }
        ProjectCmd::List => {
            let list = ws.list_projects()?;
            if json {
                print_json(&list);
            } else if list.is_empty() {
                println!("No projects. Use: axp project create <id> --path <folder>");
            } else {
                for p in list {
                    println!(
                        "{:<20} {:<28} {:<8} {:<8} {}",
                        p.id,
                        p.name,
                        p.kind.as_str(),
                        p.engine.as_deref().unwrap_or("-"),
                        p.path.display()
                    );
                }
            }
        }
        ProjectCmd::Show { id } => {
            let p = ws.get_project(&id)?;
            if json {
                print_json(&p);
            } else {
                println!("id:       {}", p.id);
                println!("name:     {}", p.name);
                println!("folder:   {}", p.path.display());
                println!("kind:     {}", p.kind.as_str());
                if let Some(u) = &p.uproject {
                    println!("uproject: {u}");
                    println!("engine:   {}", p.engine.as_deref().unwrap_or("-"));
                }
                println!(
                    "code:     {} ({})",
                    p.code.remote.as_deref().unwrap_or("no Git remote"),
                    p.code.branch
                );
                println!("criado:   {}", p.created_at);
                match &p.lfs {
                    Some(l) => {
                        println!("LFS:      backend {} (axp lfs status {})", l.backend, p.id)
                    }
                    None => println!("LFS:      not configured (axp lfs use {} <backend>)", p.id),
                }
            }
        }
        ProjectCmd::Remove { id } => {
            let removed = ws.remove_project(&id).await?;
            if json {
                print_json(&removed);
            } else {
                println!(
                    "Registration of '{}' removed. No file in {} was touched.",
                    removed.project.id,
                    removed.project.path.display()
                );
                if let Some(w) = &removed.warning {
                    eprintln!("warning: {w}");
                }
            }
        }
        cmd => project_cmd::run(ws, cmd, json).await?,
    }
    Ok(())
}

/// 1536 → "1.5 KB".
pub(crate) fn human_bytes(n: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = n as f64;
    let mut i = 0;
    while v >= 1024.0 && i < UNITS.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{n} B")
    } else {
        format!("{v:.1} {}", UNITS[i])
    }
}

fn source_label(s: &Source) -> String {
    match s {
        Source::Url(u) => u.clone(),
        Source::Origin => "default endpoint of the origin remote".into(),
        Source::LocalOnly => "only the objects on disk".into(),
    }
}

async fn lfs(ws: &Workspace, cmd: LfsCmd, json: bool) -> axp_core::Result<()> {
    match cmd {
        LfsCmd::Backend(BackendCmd::Add {
            id,
            kind,
            name,
            path,
            server,
            repo,
            url,
            init,
        }) => {
            let added = ws
                .add_backend(NewBackend {
                    id,
                    kind,
                    name,
                    path,
                    server,
                    repo,
                    url,
                    init,
                })
                .await?;
            if json {
                print_json(&added);
            } else {
                let b = &added.backend;
                println!("Backend '{}' added: {} ({})", b.id, b.name, b.url);
                if added.initialized {
                    println!(
                        "{}",
                        if b.is_shared() {
                            "Store folder created."
                        } else {
                            "Bare repository created."
                        }
                    );
                }
                if b.is_shared() {
                    println!("Each project gets its own repository: {}", b.url);
                }
                if let Some(w) = &added.warning {
                    eprintln!("warning: {w}");
                }
            }
        }
        LfsCmd::Backend(BackendCmd::List) => {
            let list = ws.list_backends()?;
            if json {
                print_json(&list);
            } else if list.is_empty() {
                println!(
                    "No backends. Use: axp lfs backend add <id> --kind local --path <folder> --init"
                );
            } else {
                for v in list {
                    let users = if v.projects.is_empty() {
                        "-".to_string()
                    } else {
                        v.projects.join(",")
                    };
                    println!(
                        "{:<16} {:<8} {:<20} {}",
                        v.backend.id,
                        v.backend.kind.as_str(),
                        users,
                        v.backend.url
                    );
                }
            }
        }
        LfsCmd::Backend(BackendCmd::Show { id }) => {
            let v = ws.get_backend(&id)?;
            if json {
                print_json(&v);
            } else {
                let b = &v.backend;
                println!("id:       {}", b.id);
                println!("name:     {}", b.name);
                println!("kind:     {}", b.kind.as_str());
                println!("lfs.url:  {}", b.url);
                if v.repos.is_empty() {
                    println!("projetos: -");
                }
                for r in &v.repos {
                    println!(
                        "project:  {} → {}",
                        r.project,
                        r.url.as_deref().unwrap_or("(no repository)")
                    );
                }
                println!("criado:   {}", b.created_at);
            }
        }
        LfsCmd::Backend(BackendCmd::Remove { id }) => {
            let r = ws.remove_backend(&id).await?;
            if json {
                print_json(&r);
            } else {
                println!(
                    "Backend '{}' removed from the list. Nothing was deleted at {}.",
                    r.backend.id, r.backend.url
                );
            }
        }
        LfsCmd::Backend(BackendCmd::Test { id }) => {
            let t = ws.test_backend(&id).await?;
            if json {
                print_json(&t);
            } else {
                let label = match t.status {
                    TestStatus::Ok => "ok",
                    TestStatus::Auth => "credencial",
                    TestStatus::Unreachable => "unreachable",
                    TestStatus::NotBare => "not bare",
                    TestStatus::Missing => "does not exist",
                    TestStatus::Error => "erro",
                };
                println!("{label}: {}", t.message);
            }
        }
        LfsCmd::Status { project } => {
            let st = ws.lfs_status(&project).await?;
            if json {
                print_json(&st);
            } else {
                println!(
                    "lfs.url:  {}",
                    st.lfsconfig.url.as_deref().unwrap_or("(no .lfsconfig)")
                );
                println!(
                    "backend:  {}",
                    match (&st.backend, &st.lfsconfig.url) {
                        (Some(b), _) => b.clone(),
                        (None, Some(_)) => "URL not registered".into(),
                        (None, None) => "-".into(),
                    }
                );
                println!(
                    "git:      {}",
                    if st.git_repo {
                        "own repository"
                    } else {
                        "no Git repository"
                    }
                );
                println!("objects:  {} ({})", st.objects, human_bytes(st.bytes));
                if st.lfsconfig.bom {
                    println!(
                        "warning:  the .lfsconfig was saved with a BOM; `axp lfs use` rewrites it without one"
                    );
                }
            }
        }
        LfsCmd::Use {
            project,
            backend,
            dry_run,
            repo,
            from_local,
            accept_missing,
        } => {
            if dry_run {
                let plan = ws.lfs_plan(&project, &backend, repo.as_deref()).await?;
                if json {
                    print_json(&plan);
                } else {
                    println!("from:     {}", source_label(&plan.from));
                    println!("to:       {}", plan.to_url);
                    println!("objects:  {} ({})", plan.objects, human_bytes(plan.bytes));
                    if plan.local_missing > 0 {
                        println!(
                            "in folder: {} objects missing (only at the source); if it is blocked, use --from-local",
                            plan.local_missing
                        );
                    }
                    println!(
                        "action:   {}",
                        match plan.action {
                            PlanAction::Nothing =>
                                "nothing to do, the project already uses this backend",
                            PlanAction::WriteConfig => "write the .lfsconfig (no objects to move)",
                            PlanAction::Migrate =>
                                "download everything, verify SHA-256, send, verify at the destination and only then write the .lfsconfig",
                        }
                    );
                    println!("Nothing was transferred or written (--dry-run).");
                }
            } else {
                let opts = axp_core::lfs::MigrateOptions {
                    from_local,
                    accept_missing,
                };
                let applied = ws
                    .lfs_use(&project, &backend, repo.as_deref(), opts)
                    .await?;
                if json {
                    print_json(&applied);
                } else if applied.outcome.blocked {
                    for s in &applied.outcome.steps {
                        println!("ok  {:<17} {}", s.step, s.detail);
                    }
                    println!(
                        "\n{} objects are neither in the folder nor at the destination:",
                        applied.outcome.missing.len()
                    );
                    for m in applied.outcome.missing.iter().take(50) {
                        println!("  {} {} ({})", &m.oid[..12], m.name, human_bytes(m.size));
                    }
                    println!(
                        "\nThe .lfsconfig was NOT changed. The objects in the folder are already at the destination.\n\
                         To switch anyway (those files have no content in the new backend), run again with --accept-missing."
                    );
                } else {
                    for s in &applied.outcome.steps {
                        println!("ok  {:<17} {}", s.step, s.detail);
                    }
                    if applied.outcome.steps.is_empty() {
                        println!(
                            "Nothing to do: the project already uses '{}'.",
                            applied.backend
                        );
                    }
                    if !applied.commit_hint.is_empty() {
                        println!("\nThe .lfsconfig changed. To record it in Git:");
                        for c in &applied.commit_hint {
                            println!("  {c}");
                        }
                    }
                    if let Some(w) = &applied.warning {
                        eprintln!("warning: {w}");
                    }
                }
                if applied.outcome.blocked {
                    // Saída 3: nada errado, mas o .lfsconfig não foi trocado.
                    std::process::exit(3);
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn definicao_da_cli_e_valida() {
        Cli::command().debug_assert();
    }

    #[test]
    fn aceita_info_com_json() {
        let cli = Cli::try_parse_from(["axp", "info", "--json"]).unwrap();
        assert!(cli.json);
        assert!(matches!(cli.command, Some(Command::Info)));
    }

    #[test]
    fn lfs_use_aceita_dry_run() {
        let cli =
            Cli::try_parse_from(["axp", "lfs", "use", "meujogo", "casa", "--dry-run"]).unwrap();
        assert!(matches!(
            cli.command,
            Some(Command::Lfs(LfsCmd::Use { dry_run: true, .. }))
        ));
        assert!(Cli::try_parse_from(["axp", "lfs", "backend", "add", "x"]).is_err());
    }

    #[test]
    fn bytes_legiveis() {
        assert_eq!(human_bytes(512), "512 B");
        assert_eq!(human_bytes(1536), "1.5 KB");
        assert_eq!(human_bytes(5 * 1024 * 1024 * 1024), "5.0 GB");
    }

    #[test]
    fn project_create_exige_path() {
        assert!(Cli::try_parse_from(["axp", "project", "create", "meujogo"]).is_err());
        assert!(
            Cli::try_parse_from(["axp", "project", "create", "meujogo", "--path", "x"]).is_ok()
        );
    }
}
