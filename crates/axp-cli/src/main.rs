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
    about = "AxChemy Asset Pipeline: projetos Unreal com Git, backends LFS e backups em três camadas"
)]
struct Cli {
    /// Saída em JSON (estável, para agentes e scripts)
    #[arg(long, global = true)]
    json: bool,

    /// Pasta de dados (igual a AXP_HOME; usado pelas tarefas agendadas)
    #[arg(long, global = true, value_name = "PASTA")]
    home: Option<PathBuf>,

    /// Mostra no stderr as fases, o progresso e cada comando git/restic/rclone que roda
    #[arg(long, short = 'v', global = true)]
    verbose: bool,

    /// Grava o log da execução neste arquivo (acrescenta). Com a depuração ligada
    /// (`axp settings set --debug on`), o log traz a saída inteira de cada comando
    #[arg(long, global = true, value_name = "ARQUIVO")]
    log_file: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Mostra nome e versão do núcleo
    Info,
    /// Mostra a pasta de dados (config e banco) em uso, ou escolhe outra (`axp home set`)
    Home {
        #[command(subcommand)]
        cmd: Option<HomeCmd>,
    },
    /// Ferramentas externas (git, git-lfs, rclone, restic): versão ou como instalar
    Tools,
    /// Ajustes: cofre das senhas, agendador e axp.exe das tarefas
    #[command(subcommand)]
    Settings(SettingsCmd),
    /// Exportar e importar a configuração (projetos, backends, backups, histórico)
    #[command(subcommand)]
    Config(config_cmd::ConfigCmd),
    /// Projetos registrados
    #[command(subcommand)]
    Project(ProjectCmd),
    /// Histórico de ações
    #[command(subcommand)]
    Activity(ActivityCmd),
    /// Backends LFS e .lfsconfig dos projetos
    #[command(subcommand)]
    Lfs(LfsCmd),
    /// Remotes do rclone (Drive, SFTP, S3, pasta local): cadastro, teste, limites e cópia
    #[command(subcommand)]
    Remote(RemoteCmd),
    /// Backups com Restic: repositórios, trabalhos, snapshots, check e restauração
    #[command(subcommand)]
    Backup(BackupCmd),
    /// Agendamentos no Agendador de Tarefas do Windows (pasta \AxChemy\)
    #[command(subcommand)]
    Schedule(ScheduleCmd),
}

#[derive(Debug, Subcommand)]
enum LfsCmd {
    /// Backends cadastrados (onde ficam os binários)
    #[command(subcommand)]
    Backend(BackendCmd),
    /// Mostra o .lfsconfig, o backend e os objetos LFS de um projeto
    Status {
        /// Id do projeto
        project: String,
    },
    /// Aplica um backend ao projeto; se já houver objetos em outro, migra e confere antes
    Use {
        /// Id do projeto
        project: String,
        /// Id do backend
        backend: String,
        /// Só mostra o plano, sem transferir nem gravar nada
        #[arg(long)]
        dry_run: bool,
        /// Nome do repositório do projeto num backend compartilhado (padrão: o que o projeto
        /// já usa, ou o nome do projeto)
        #[arg(long)]
        repo: Option<String>,
        /// Não baixa da origem (ex.: LFS do GitHub bloqueado): usa só os objetos da pasta
        #[arg(long)]
        from_local: bool,
        /// Com --from-local: grava o .lfsconfig mesmo com objetos que não estão na pasta
        /// nem no destino
        #[arg(long, requires = "from_local")]
        accept_missing: bool,
    },
}

#[derive(Debug, Subcommand)]
enum BackendCmd {
    /// Cadastra um backend
    Add {
        /// Id curto: minúsculas, dígitos e '-' (ex.: casa)
        id: String,
        /// local, forgejo (ou gitea), github, azure ou http
        #[arg(long)]
        kind: String,
        /// Nome de exibição
        #[arg(long)]
        name: Option<String>,
        /// local: pasta do store; cada projeto ganha <pasta>\<repo>.git (ex.: X:\LFSStore).
        /// Uma pasta terminada em .git vira backend de um repositório só, como antes
        #[arg(long)]
        path: Option<PathBuf>,
        /// forgejo: endereço do servidor (ex.: https://git.local)
        #[arg(long)]
        server: Option<String>,
        /// forgejo/github: dono (um repositório por projeto) ou dono/nome;
        /// azure: org/projeto ou org/projeto/repo
        #[arg(long)]
        repo: Option<String>,
        /// http: URL completa da Batch API
        #[arg(long)]
        url: Option<String>,
        /// local: cria a pasta do store (ou o repositório bare, se terminar em .git)
        #[arg(long)]
        init: bool,
    },
    /// Lista os backends
    List,
    /// Mostra um backend
    Show { id: String },
    /// Tira um backend do cadastro (recusa se algum projeto usa; nada é apagado no store)
    Remove { id: String },
    /// Testa a conexão com o backend
    Test { id: String },
}

#[derive(Debug, Subcommand)]
enum ProjectCmd {
    /// Registra um projeto Unreal (a pasta precisa ter um .uproject)
    Create {
        /// Id curto: minúsculas, dígitos e '-' (ex.: meujogo)
        id: String,
        /// Pasta do projeto Unreal
        #[arg(long)]
        path: PathBuf,
        /// Nome de exibição (padrão: nome do .uproject)
        #[arg(long)]
        name: Option<String>,
        /// URL do remoto Git do código, de qualquer servidor (https://..., ssh://...,
        /// git@servidor:dono/jogo.git). `--repo` também é aceito; `dono/nome` vira GitHub.
        #[arg(long, visible_alias = "repo", value_name = "URL")]
        remote: Option<String>,
        /// Branch principal (padrão: main)
        #[arg(long)]
        branch: Option<String>,
        /// Kind of project: generic (any Git repository) or unreal (needs a .uproject).
        /// Default: unreal when the folder has a .uproject, otherwise generic
        #[arg(long, value_name = "KIND")]
        kind: Option<ProjectKind>,
    },
    /// Lista os projetos registrados
    List,
    /// Mostra um projeto
    Show { id: String },
    /// Remove o registro de um projeto (não apaga nenhum arquivo)
    Remove { id: String },
    /// Abre a pasta do projeto no Explorer
    Open { id: String },
    /// Verifica a integridade do LFS (objetos, SHA-256, ponteiros, backend); só lê
    Check {
        id: String,
        /// Não calcula SHA-256 (só confere se os objetos existem)
        #[arg(long)]
        quick: bool,
    },
    /// Envia ao backend os objetos LFS que faltam e confere; não mexe no código
    Sync {
        id: String,
        /// Só mostra o que seria enviado e o estado do código
        #[arg(long)]
        dry_run: bool,
    },
    /// Commits recentes e ações do app sobre o projeto
    History {
        id: String,
        #[arg(long, default_value_t = 30)]
        limit: u32,
    },
    /// Restaura uma versão numa pasta nova ou vazia (nunca sobrescreve) e confere por SHA-256
    Restore {
        id: String,
        /// Tag, branch, hash ou main~3
        #[arg(long)]
        rev: String,
        /// Pasta de destino (nova ou vazia, fora do projeto)
        #[arg(long)]
        to: PathBuf,
    },
    /// Imprime instruções para o AGENTS.md (agentes na nuvem não alcançam o store local)
    Agents { id: String },
}

#[derive(Debug, Subcommand)]
enum HomeCmd {
    /// Passa a usar esta pasta de dados (não move nem apaga nada da pasta anterior)
    Set {
        /// Caminho completo da pasta (criada se não existir; nunca dentro de uma target/ do Cargo)
        pasta: PathBuf,
    },
}

#[derive(Debug, Subcommand)]
enum ActivityCmd {
    /// Lista as ações mais recentes
    List {
        /// Quantas ações mostrar
        #[arg(long, default_value_t = 20)]
        limit: u32,
    },
}

/// Build de desenvolvimento: sem pasta escolhida não há padrão (D-033).
const DEV: bool = cfg!(debug_assertions);

/// Arquivo que lembra a pasta escolhida: AXP_LOCATION_FILE, ou o padrão (D-033).
fn location_file() -> Option<PathBuf> {
    std::env::var_os("AXP_LOCATION_FILE")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| axp_core::location::default_file(DEV))
}

/// Pasta de dados: --home/AXP_HOME, a pasta escolhida ou, fora do desenvolvimento,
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
            .expect("serializar saída")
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
            println!("pasta de dados: {}", dir.display());
            println!("(escolha gravada em {})", file.display());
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
            format!("cli: axp {title} · falhou ({secs:.1} s): {e}"),
        ),
    };
    let _ = axp_core::progress::app_log(&root, &[entry]);
    result
}

/// `--verbose`: fases, progresso (no máximo a cada 2 s) e log no stderr.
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
            let mut l = last.lock().expect("relógio do progresso");
            let finished = e.total > 0 && e.done >= e.total;
            if l.elapsed() < std::time::Duration::from_secs(2) && !finished {
                return;
            }
            *l = std::time::Instant::now();
            let pct = if e.bytes_total > 0 {
                format!("{:>3}% ", e.bytes_done * 100 / e.bytes_total)
            } else if e.total > 0 {
                format!("{:>3}% ", e.done * 100 / e.total)
            } else {
                String::new()
            };
            let items = if e.total > 0 {
                format!("{}/{}", e.done, e.total)
            } else {
                e.done.to_string()
            };
            let bytes = if e.bytes_total > 0 {
                format!(
                    " · {} de {}",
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
                println!("pasta:  {}", info.root.display());
                println!("origem: {}", info.source.as_str());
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
                println!("Nenhuma ação registrada ainda.");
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
                    "Projeto '{}' registrado: {} ({})",
                    p.id,
                    p.name,
                    p.path.display()
                );
                if let Some(w) = &created.warning {
                    eprintln!("aviso: {w}");
                }
            }
        }
        ProjectCmd::List => {
            let list = ws.list_projects()?;
            if json {
                print_json(&list);
            } else if list.is_empty() {
                println!("Nenhum projeto. Use: axp project create <id> --path <pasta>");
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
                println!("nome:     {}", p.name);
                println!("pasta:    {}", p.path.display());
                println!("kind:     {}", p.kind.as_str());
                if let Some(u) = &p.uproject {
                    println!("uproject: {u}");
                    println!("engine:   {}", p.engine.as_deref().unwrap_or("-"));
                }
                println!(
                    "código:   {} ({})",
                    p.code.remote.as_deref().unwrap_or("sem remoto Git"),
                    p.code.branch
                );
                println!("criado:   {}", p.created_at);
                match &p.lfs {
                    Some(l) => {
                        println!("LFS:      backend {} (axp lfs status {})", l.backend, p.id)
                    }
                    None => println!("LFS:      não configurado (axp lfs use {} <backend>)", p.id),
                }
            }
        }
        ProjectCmd::Remove { id } => {
            let removed = ws.remove_project(&id).await?;
            if json {
                print_json(&removed);
            } else {
                println!(
                    "Registro de '{}' removido. Nenhum arquivo em {} foi tocado.",
                    removed.project.id,
                    removed.project.path.display()
                );
                if let Some(w) = &removed.warning {
                    eprintln!("aviso: {w}");
                }
            }
        }
        cmd => project_cmd::run(ws, cmd, json).await?,
    }
    Ok(())
}

/// 1536 → "1,5 KB".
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
        format!("{v:.1} {}", UNITS[i]).replace('.', ",")
    }
}

fn source_label(s: &Source) -> String {
    match s {
        Source::Url(u) => u.clone(),
        Source::Origin => "endpoint padrão do remote origin".into(),
        Source::LocalOnly => "só os objetos no disco".into(),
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
                println!("Backend '{}' cadastrado: {} ({})", b.id, b.name, b.url);
                if added.initialized {
                    println!(
                        "{}",
                        if b.is_shared() {
                            "Pasta do store criada."
                        } else {
                            "Repositório bare criado."
                        }
                    );
                }
                if b.is_shared() {
                    println!("Cada projeto ganha o próprio repositório: {}", b.url);
                }
                if let Some(w) = &added.warning {
                    eprintln!("aviso: {w}");
                }
            }
        }
        LfsCmd::Backend(BackendCmd::List) => {
            let list = ws.list_backends()?;
            if json {
                print_json(&list);
            } else if list.is_empty() {
                println!(
                    "Nenhum backend. Use: axp lfs backend add <id> --kind local --path <pasta> --init"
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
                println!("nome:     {}", b.name);
                println!("tipo:     {}", b.kind.as_str());
                println!("lfs.url:  {}", b.url);
                if v.repos.is_empty() {
                    println!("projetos: -");
                }
                for r in &v.repos {
                    println!(
                        "projeto:  {} → {}",
                        r.project,
                        r.url.as_deref().unwrap_or("(sem repositório)")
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
                    "Backend '{}' tirado do cadastro. Nada foi apagado em {}.",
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
                    TestStatus::Unreachable => "fora do ar",
                    TestStatus::NotBare => "não é bare",
                    TestStatus::Missing => "não existe",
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
                    st.lfsconfig.url.as_deref().unwrap_or("(sem .lfsconfig)")
                );
                println!(
                    "backend:  {}",
                    match (&st.backend, &st.lfsconfig.url) {
                        (Some(b), _) => b.clone(),
                        (None, Some(_)) => "URL não cadastrada".into(),
                        (None, None) => "-".into(),
                    }
                );
                println!(
                    "git:      {}",
                    if st.git_repo {
                        "repositório próprio"
                    } else {
                        "sem repositório Git"
                    }
                );
                println!("objetos:  {} ({})", st.objects, human_bytes(st.bytes));
                if st.lfsconfig.bom {
                    println!(
                        "aviso:    o .lfsconfig foi gravado com BOM; `axp lfs use` regrava sem BOM"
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
                    println!("de:       {}", source_label(&plan.from));
                    println!("para:     {}", plan.to_url);
                    println!("objetos:  {} ({})", plan.objects, human_bytes(plan.bytes));
                    if plan.local_missing > 0 {
                        println!(
                            "na pasta: faltam {} objetos (só na origem); se ela estiver bloqueada, use --from-local",
                            plan.local_missing
                        );
                    }
                    println!(
                        "ação:     {}",
                        match plan.action {
                            PlanAction::Nothing => "nada a fazer, o projeto já usa este backend",
                            PlanAction::WriteConfig =>
                                "gravar o .lfsconfig (sem objetos para mover)",
                            PlanAction::Migrate =>
                                "baixar tudo, conferir SHA-256, enviar, conferir no destino e só então gravar o .lfsconfig",
                        }
                    );
                    println!("Nada foi transferido nem gravado (--dry-run).");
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
                        "\n{} objetos não estão na pasta nem no destino:",
                        applied.outcome.missing.len()
                    );
                    for m in applied.outcome.missing.iter().take(50) {
                        println!("  {} {} ({})", &m.oid[..12], m.name, human_bytes(m.size));
                    }
                    println!(
                        "\nO .lfsconfig NÃO foi alterado. Os objetos da pasta já estão no destino.\n\
                         Para trocar mesmo assim (esses arquivos ficam sem conteúdo no novo backend), rode de novo com --accept-missing."
                    );
                } else {
                    for s in &applied.outcome.steps {
                        println!("ok  {:<17} {}", s.step, s.detail);
                    }
                    if applied.outcome.steps.is_empty() {
                        println!("Nada a fazer: o projeto já usa '{}'.", applied.backend);
                    }
                    if !applied.commit_hint.is_empty() {
                        println!("\nO .lfsconfig mudou. Para registrar no Git:");
                        for c in &applied.commit_hint {
                            println!("  {c}");
                        }
                    }
                    if let Some(w) = &applied.warning {
                        eprintln!("aviso: {w}");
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
        assert_eq!(human_bytes(1536), "1,5 KB");
        assert_eq!(human_bytes(5 * 1024 * 1024 * 1024), "5,0 GB");
    }

    #[test]
    fn project_create_exige_path() {
        assert!(Cli::try_parse_from(["axp", "project", "create", "meujogo"]).is_err());
        assert!(
            Cli::try_parse_from(["axp", "project", "create", "meujogo", "--path", "x"]).is_ok()
        );
    }
}
