//! App desktop do AxChemy Asset Pipeline.
//!
//! Os comandos Tauri são finos: chamam o `axp-core` e devolvem o resultado
//! (constituição, princípio I). Cada comando tem um equivalente na CLI `axp` (princípio II).

use std::path::PathBuf;

use axp_core::activity::Activity;
use axp_core::activity::ScheduleRun;
use axp_core::backend::{self, BackendKind, NewBackend};
use axp_core::backup::{NewJob, NewRepo};
use axp_core::lfs::{LfsStatus, MigrationPlan, TestResult};
use axp_core::portable::{ExportOptions, Exported, ImportOptions, ImportPreview, Imported};
use axp_core::progress::{Op, OpEvent, Sink, scope};
use axp_core::project::{self, NewProject, Project, ProjectKind};
use axp_core::project_ops::{IntegrityReport, SyncOutcome, SyncPlan, VersionRestore};
use axp_core::rclone::{RcloneRunner, RemoteView};
use axp_core::remote::{self, NewRemote};
use axp_core::restic::{ProgressFn, Snapshot};
use axp_core::schedule::{NewSchedule, RunOrigin};
use axp_core::service::{
    BackendAdded, BackendRemoved, BackendView, Created, FolderInspection, LfsApplied, MachineInfo,
};
use axp_core::service_backup::{
    BackupInfo, CheckDone, ForgetDone, JobDone, JobView, RepoDone, RepoUpdate, RepoView,
    RestoreDone, RestoreTest, RunDone, SnapshotFilter,
};
use axp_core::service_project::{Done, ProjectHistory};
use axp_core::service_remote::{
    CopyDone, RcloneInfo, RemoteDone, RemoteRemoved, RemoteStatus, RemoteUpdate,
};
use axp_core::service_schedule::{
    ScheduleDone, ScheduleInfo, ScheduleRunDone, ScheduleUpdate, ScheduleView,
};
use axp_core::settings::{SettingsUpdate, SettingsView};
use axp_core::tools::ToolsInfo;
use axp_core::{ErrorInfo, Home, Workspace};
use tauri::Emitter;
use tauri::State;

type CmdResult<T> = Result<T, ErrorInfo>;

/// Operação acompanhada no painel de atividade (evento `op-event`), com log em
/// `<pasta de dados>\logs` (B-008, D-042).
fn track(app: &tauri::AppHandle, ws: &Workspace, kind: &str, title: String) -> Op {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let app = app.clone();
    let sink: Sink = std::sync::Arc::new(move |e: &OpEvent| {
        let _ = app.emit("op-event", e);
    });
    ws.op(format!("{kind}-{n}"), title, Some(sink))
}

fn err(e: axp_core::Error) -> ErrorInfo {
    ErrorInfo::from(&e)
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

/// Pasta de dados: AXP_HOME, a pasta escolhida ou, fora do desenvolvimento, %APPDATA%\AxChemy.
/// No desenvolvimento sem pasta escolhida, pede a pasta antes de abrir a janela (D-033).
fn resolve_home() -> axp_core::Result<Home> {
    let file = location_file();
    let chosen = match &file {
        Some(f) => axp_core::location::read(f)?,
        None => None,
    };
    match Home::resolve(std::env::var_os("AXP_HOME"), chosen, DEV) {
        Err(axp_core::Error::HomeNotSet) => {
            let file = file.ok_or(axp_core::Error::NoHome)?;
            loop {
                let Some(dir) = rfd::FileDialog::new()
                    .set_title("AxChemy: escolha a pasta de dados (config, banco e histórico)")
                    .pick_folder()
                else {
                    return Err(axp_core::Error::HomeNotSet);
                };
                match axp_core::location::write(&file, &dir) {
                    Ok(dir) => return Home::resolve(None, Some(dir), DEV),
                    Err(e) => {
                        rfd::MessageDialog::new()
                            .set_level(rfd::MessageLevel::Warning)
                            .set_title("AxChemy")
                            .set_description(e.to_string())
                            .show();
                    }
                }
            }
        }
        other => other,
    }
}

/// Nome e versão do núcleo.
#[tauri::command]
fn app_info() -> axp_core::AppInfo {
    axp_core::app_info()
}

/// `axp home` + nome da máquina.
#[tauri::command]
fn machine_info(ws: State<'_, Workspace>) -> MachineInfo {
    ws.machine_info(std::env::var("COMPUTERNAME").ok())
}

/// `axp project list`
#[tauri::command]
fn project_list(ws: State<'_, Workspace>) -> CmdResult<Vec<Project>> {
    ws.list_projects().map_err(err)
}

/// `axp project show <id>`
#[tauri::command]
fn project_get(ws: State<'_, Workspace>, id: String) -> CmdResult<Project> {
    ws.get_project(&id).map_err(err)
}

/// Passo Origem do wizard: lê o `.uproject` da pasta escolhida.
#[tauri::command]
fn folder_inspect(
    ws: State<'_, Workspace>,
    path: PathBuf,
    kind: Option<ProjectKind>,
) -> CmdResult<FolderInspection> {
    ws.inspect_folder_as(&path, kind).map_err(err)
}

/// O comando `axp` que o wizard vai executar, para mostrar na Revisão.
#[tauri::command]
fn project_create_command(input: NewProject) -> String {
    project::create_command(&input)
}

/// `axp project create ...`
#[tauri::command]
async fn project_create(ws: State<'_, Workspace>, input: NewProject) -> CmdResult<Created> {
    ws.create_project(input).await.map_err(err)
}

/// `axp activity list --limit <n>`
#[tauri::command]
async fn activity_list(ws: State<'_, Workspace>, limit: u32) -> CmdResult<Vec<Activity>> {
    ws.activity(limit).await.map_err(err)
}

/// `axp lfs backend list`
#[tauri::command]
fn backend_list(ws: State<'_, Workspace>) -> CmdResult<Vec<BackendView>> {
    ws.list_backends().map_err(err)
}

/// O comando `axp lfs backend add ...` equivalente ao formulário.
#[tauri::command]
fn backend_add_command(input: NewBackend) -> CmdResult<String> {
    let kind = BackendKind::parse(&input.kind).map_err(err)?;
    Ok(backend::add_command(&input, kind))
}

/// `axp lfs backend add ...`
#[tauri::command]
async fn backend_add(ws: State<'_, Workspace>, input: NewBackend) -> CmdResult<BackendAdded> {
    ws.add_backend(input).await.map_err(err)
}

/// `axp lfs backend remove <id>`
#[tauri::command]
async fn backend_remove(ws: State<'_, Workspace>, id: String) -> CmdResult<BackendRemoved> {
    ws.remove_backend(&id).await.map_err(err)
}

/// `axp lfs backend test <id>`
#[tauri::command]
async fn backend_test(
    app: tauri::AppHandle,
    ws: State<'_, Workspace>,
    id: String,
) -> CmdResult<TestResult> {
    let op = track(&app, &ws, "backend-test", format!("Testar o backend {id}"));
    scope(op, ws.test_backend(&id)).await.map_err(err)
}

/// `axp project open <id>`: abre a pasta no Explorer.
#[tauri::command]
fn project_open(ws: State<'_, Workspace>, id: String) -> CmdResult<String> {
    let dir = ws.project_folder(&id).map_err(err)?;
    std::process::Command::new("explorer")
        .arg(&dir)
        .spawn()
        .map_err(|e| err(axp_core::Error::io(&dir, e)))?;
    Ok(dir.display().to_string())
}

/// `axp project check <id> [--quick]`
#[tauri::command]
async fn project_check(
    app: tauri::AppHandle,
    ws: State<'_, Workspace>,
    id: String,
    sha: bool,
) -> CmdResult<Done<IntegrityReport>> {
    let op = track(
        &app,
        &ws,
        "check",
        format!("Verificar a integridade de {id}"),
    );
    scope(op, ws.project_check(&id, sha)).await.map_err(err)
}

/// `axp project sync <id> --dry-run`
#[tauri::command]
async fn project_sync_plan(
    app: tauri::AppHandle,
    ws: State<'_, Workspace>,
    id: String,
) -> CmdResult<SyncPlan> {
    let op = track(
        &app,
        &ws,
        "sync-plan",
        format!("Ver o que falta sincronizar em {id}"),
    );
    scope(op, ws.project_sync_plan(&id)).await.map_err(err)
}

/// `axp project sync <id>`
#[tauri::command]
async fn project_sync(
    app: tauri::AppHandle,
    ws: State<'_, Workspace>,
    id: String,
) -> CmdResult<Done<SyncOutcome>> {
    let op = track(&app, &ws, "sync", format!("Sincronizar o LFS de {id}"));
    scope(op, ws.project_sync(&id)).await.map_err(err)
}

/// `axp project history <id>`
#[tauri::command]
async fn project_history(
    ws: State<'_, Workspace>,
    id: String,
    limit: u32,
) -> CmdResult<ProjectHistory> {
    ws.project_history(&id, limit).await.map_err(err)
}

/// `axp project restore <id> --rev <rev> --to <pasta>`
#[tauri::command]
async fn project_restore(
    app: tauri::AppHandle,
    ws: State<'_, Workspace>,
    id: String,
    rev: String,
    dest: String,
) -> CmdResult<Done<VersionRestore>> {
    let op = track(&app, &ws, "restore", format!("Restaurar {rev} de {id}"));
    scope(
        op,
        ws.project_restore(&id, &rev, std::path::Path::new(&dest)),
    )
    .await
    .map_err(err)
}

/// `axp project agents <id>`
#[tauri::command]
fn project_agents(ws: State<'_, Workspace>, id: String) -> CmdResult<String> {
    ws.project_agents(&id).map_err(err)
}

/// `axp lfs status <projeto>`
#[tauri::command]
async fn lfs_status(ws: State<'_, Workspace>, project: String) -> CmdResult<LfsStatus> {
    ws.lfs_status(&project).await.map_err(err)
}

/// `axp lfs use <projeto> <backend> --dry-run`
#[tauri::command]
async fn lfs_plan(
    app: tauri::AppHandle,
    ws: State<'_, Workspace>,
    project: String,
    backend: String,
    repo: Option<String>,
) -> CmdResult<MigrationPlan> {
    let op = track(
        &app,
        &ws,
        "lfs-plan",
        format!("Simular a migração de {project} para {backend}"),
    );
    scope(op, ws.lfs_plan(&project, &backend, repo.as_deref()))
        .await
        .map_err(err)
}

/// `axp lfs use <projeto> <backend>` (a parte pesada roda em thread separada no núcleo).
#[tauri::command]
async fn lfs_use(
    app: tauri::AppHandle,
    ws: State<'_, Workspace>,
    project: String,
    backend: String,
    repo: Option<String>,
    from_local: Option<bool>,
    accept_missing: Option<bool>,
) -> CmdResult<LfsApplied> {
    let opts = axp_core::lfs::MigrateOptions {
        from_local: from_local.unwrap_or(false),
        accept_missing: accept_missing.unwrap_or(false),
    };
    let op = track(
        &app,
        &ws,
        "lfs-use",
        format!("Migrar o LFS de {project} para {backend}"),
    );
    scope(op, ws.lfs_use(&project, &backend, repo.as_deref(), opts))
        .await
        .map_err(err)
}

/* ------------------------- remotes do rclone (spec 004) ------------------------- */

/// `axp remote info`
#[tauri::command]
async fn rclone_info(ws: State<'_, Workspace>) -> CmdResult<RcloneInfo> {
    Ok(ws.rclone_info().await)
}

/// `axp remote list`
#[tauri::command]
async fn remote_list(ws: State<'_, Workspace>) -> CmdResult<Vec<RemoteView>> {
    ws.list_remotes().await.map_err(err)
}

/// Comando `axp remote add` equivalente (sem segredos), para mostrar antes de cadastrar.
#[tauri::command]
fn remote_add_command(input: NewRemote) -> String {
    remote::add_command(&input)
}

/// `axp remote add`
#[tauri::command]
async fn remote_add(ws: State<'_, Workspace>, input: NewRemote) -> CmdResult<RemoteDone> {
    ws.add_remote(input).await.map_err(err)
}

/// `axp remote set`
#[tauri::command]
async fn remote_set(ws: State<'_, Workspace>, input: RemoteUpdate) -> CmdResult<RemoteDone> {
    ws.set_remote(input).await.map_err(err)
}

/// `axp remote remove`
#[tauri::command]
async fn remote_remove(ws: State<'_, Workspace>, name: String) -> CmdResult<RemoteRemoved> {
    ws.remove_remote(&name).await.map_err(err)
}

/// `axp remote test`
#[tauri::command]
async fn remote_test(
    app: tauri::AppHandle,
    ws: State<'_, Workspace>,
    name: String,
) -> CmdResult<remote::TestResult> {
    let op = track(&app, &ws, "remote-test", format!("Testar o remote {name}"));
    scope(op, ws.test_remote(&name)).await.map_err(err)
}

/// `axp remote status`
#[tauri::command]
async fn remote_status(ws: State<'_, Workspace>, name: String) -> CmdResult<RemoteStatus> {
    ws.remote_status(&name).await.map_err(err)
}

/// `axp remote authorize` (abre o navegador; espera até 5 minutos)
#[tauri::command]
async fn remote_authorize(
    app: tauri::AppHandle,
    ws: State<'_, Workspace>,
    name: String,
) -> CmdResult<RemoteDone> {
    let op = track(
        &app,
        &ws,
        "remote-auth",
        format!("Autorizar o remote {name}"),
    );
    scope(op, ws.authorize_remote(&name)).await.map_err(err)
}

/// `axp remote copy`
#[tauri::command]
async fn remote_copy(
    app: tauri::AppHandle,
    ws: State<'_, Workspace>,
    src: PathBuf,
    name: String,
    to: Option<String>,
    dry_run: bool,
) -> CmdResult<CopyDone> {
    let op = track(
        &app,
        &ws,
        "copy",
        format!("Copiar {} para {name}", src.display()),
    );
    scope(op, ws.copy_to_remote(&src, &name, to.as_deref(), dry_run))
        .await
        .map_err(err)
}

/* --------------------------- backups com Restic (spec 005) --------------------------- */

/// `axp backup info`
#[tauri::command]
async fn backup_info(ws: State<'_, Workspace>) -> CmdResult<BackupInfo> {
    Ok(ws.backup_info().await)
}

/// `axp backup repo list`
#[tauri::command]
async fn backup_repo_list(ws: State<'_, Workspace>) -> CmdResult<Vec<RepoView>> {
    ws.list_repos().await.map_err(err)
}

/// `axp backup repo add` (a senha chega só pelo IPC e vai direto para o cofre)
#[tauri::command]
async fn backup_repo_add(
    app: tauri::AppHandle,
    ws: State<'_, Workspace>,
    input: NewRepo,
) -> CmdResult<RepoDone> {
    let op = track(
        &app,
        &ws,
        "repo-add",
        format!("Cadastrar o repositório {}", input.id),
    );
    scope(op, ws.add_repo(input)).await.map_err(err)
}

/// Lê a primeira linha de um arquivo de senha (importação). A senha não volta para a tela.
#[tauri::command]
async fn backup_repo_add_from_file(
    ws: State<'_, Workspace>,
    mut input: NewRepo,
    file: PathBuf,
) -> CmdResult<RepoDone> {
    let text = std::fs::read_to_string(&file).map_err(|source| {
        err(axp_core::Error::Io {
            path: file.clone(),
            source,
        })
    })?;
    input.password = text
        .lines()
        .next()
        .unwrap_or_default()
        .trim_end_matches('\r')
        .to_string();
    ws.add_repo(input).await.map_err(err)
}

/// `axp backup repo set`
#[tauri::command]
async fn backup_repo_set(ws: State<'_, Workspace>, input: RepoUpdate) -> CmdResult<RepoDone> {
    ws.set_repo(input).await.map_err(err)
}

/// `axp backup repo remove`
#[tauri::command]
async fn backup_repo_remove(ws: State<'_, Workspace>, id: String) -> CmdResult<String> {
    ws.remove_repo(&id).await.map_err(err)
}

/// `axp backup job list`
#[tauri::command]
fn backup_job_list(ws: State<'_, Workspace>) -> CmdResult<Vec<JobView>> {
    ws.list_jobs().map_err(err)
}

/// Comando `axp backup job add` equivalente.
#[tauri::command]
fn backup_job_add_command(input: NewJob) -> String {
    Workspace::add_job_command(&input)
}

/// `axp backup job add`
#[tauri::command]
async fn backup_job_add(ws: State<'_, Workspace>, input: NewJob) -> CmdResult<JobDone> {
    ws.add_job(input).await.map_err(err)
}

/// `axp backup job remove`
#[tauri::command]
async fn backup_job_remove(ws: State<'_, Workspace>, id: String) -> CmdResult<String> {
    ws.remove_job(&id).await.map_err(err)
}

/// `axp backup run` (progresso no evento `backup-progress`)
#[tauri::command]
async fn backup_run(
    app: tauri::AppHandle,
    ws: State<'_, Workspace>,
    job: String,
    dry_run: bool,
) -> CmdResult<RunDone> {
    let name = job.clone();
    let op = track(
        &app,
        &ws,
        "backup",
        format!(
            "{} o backup {job}",
            if dry_run { "Simular" } else { "Rodar" }
        ),
    );
    let progress: ProgressFn = std::sync::Arc::new(move |p| {
        let _ = app.emit(
            "backup-progress",
            serde_json::json!({ "job": name, "progress": p }),
        );
    });
    scope(op, ws.run_job(&job, dry_run, Some(progress)))
        .await
        .map_err(err)
}

/// `axp backup snapshots`
#[tauri::command]
async fn backup_snapshots(
    ws: State<'_, Workspace>,
    repo: String,
    filter: SnapshotFilter,
) -> CmdResult<Vec<Snapshot>> {
    ws.snapshots(&repo, filter).await.map_err(err)
}

/// `axp config export` (spec 010).
#[tauri::command]
async fn config_export(
    app: tauri::AppHandle,
    ws: State<'_, Workspace>,
    file: PathBuf,
    history: bool,
    password: Option<String>,
) -> CmdResult<Exported> {
    let op = track(
        &app,
        &ws,
        "config-export",
        "Exportar a configuração".to_string(),
    );
    let opts = ExportOptions {
        history,
        secrets_password: password.filter(|p| !p.is_empty()),
        machine: std::env::var("COMPUTERNAME").ok(),
    };
    scope(op, ws.config_export(&file, opts)).await.map_err(err)
}

/// `axp config import` (prévia, sem mudar nada).
#[tauri::command]
async fn config_inspect(
    ws: State<'_, Workspace>,
    file: PathBuf,
    overwrite: bool,
    password: Option<String>,
) -> CmdResult<ImportPreview> {
    ws.config_inspect(
        &file,
        overwrite,
        password.as_deref().filter(|p| !p.is_empty()),
    )
    .await
    .map_err(err)
}

/// `axp config import --apply`.
#[tauri::command]
async fn config_import(
    app: tauri::AppHandle,
    ws: State<'_, Workspace>,
    file: PathBuf,
    overwrite: bool,
    history: bool,
    password: Option<String>,
) -> CmdResult<Imported> {
    let op = track(
        &app,
        &ws,
        "config-import",
        "Importar a configuração".to_string(),
    );
    let opts = ImportOptions {
        overwrite,
        history,
        password: password.filter(|p| !p.is_empty()),
    };
    scope(op, ws.config_import(&file, opts)).await.map_err(err)
}

/// `axp backup check`
#[tauri::command]
async fn backup_check(
    app: tauri::AppHandle,
    ws: State<'_, Workspace>,
    repo: String,
    subset: Option<String>,
) -> CmdResult<CheckDone> {
    let op = track(
        &app,
        &ws,
        "restic-check",
        format!("Conferir o repositório {repo}"),
    );
    scope(op, ws.check_repo(&repo, subset)).await.map_err(err)
}

/// `axp backup restore`
#[tauri::command]
async fn backup_restore(
    app: tauri::AppHandle,
    ws: State<'_, Workspace>,
    repo: String,
    snapshot: String,
    target: PathBuf,
    include: Option<String>,
) -> CmdResult<RestoreDone> {
    let op = track(
        &app,
        &ws,
        "restic-restore",
        format!("Restaurar o snapshot {snapshot}"),
    );
    scope(op, ws.restore(&repo, &snapshot, &target, include))
        .await
        .map_err(err)
}

/// `axp backup restore-test`
#[tauri::command]
async fn backup_restore_test(
    app: tauri::AppHandle,
    ws: State<'_, Workspace>,
    repo: String,
    snapshot: Option<String>,
) -> CmdResult<RestoreTest> {
    let op = track(
        &app,
        &ws,
        "restore-test",
        format!("Testar a restauração de {repo}"),
    );
    scope(op, ws.restore_test(&repo, snapshot))
        .await
        .map_err(err)
}

/// `axp backup forget` (simula; aplicar exige permissão no repositório e confirmação)
#[tauri::command]
async fn backup_forget(
    app: tauri::AppHandle,
    ws: State<'_, Workspace>,
    repo: String,
    apply: bool,
    confirm: Option<String>,
) -> CmdResult<ForgetDone> {
    let op = track(
        &app,
        &ws,
        "forget",
        format!(
            "{} snapshots antigos de {repo}",
            if apply {
                "Apagar"
            } else {
                "Simular a limpeza de"
            }
        ),
    );
    scope(op, ws.forget(&repo, apply, confirm))
        .await
        .map_err(err)
}

/* ------------------------------ ajustes (spec 007) ------------------------------ */

/// `axp tools`
#[tauri::command]
async fn tools_info(ws: State<'_, Workspace>) -> CmdResult<ToolsInfo> {
    Ok(ws.tools().await)
}

/// `axp settings show`
#[tauri::command]
fn settings_get(ws: State<'_, Workspace>) -> SettingsView {
    ws.settings()
}

/// `axp settings set`
#[tauri::command]
fn settings_set(ws: State<'_, Workspace>, input: SettingsUpdate) -> CmdResult<SettingsView> {
    ws.set_settings(input).map_err(err)
}

/// `axp home set <pasta>`: grava a escolha e reinicia o app com a nova pasta.
#[tauri::command]
fn home_set(app: tauri::AppHandle, path: String) -> CmdResult<()> {
    let file = location_file().ok_or_else(|| err(axp_core::Error::NoHome))?;
    axp_core::location::write(&file, std::path::Path::new(&path)).map_err(err)?;
    app.restart()
}

/* ------------------------------ agendamentos (spec 006) ------------------------------ */

/// `axp schedule info`
#[tauri::command]
fn schedule_info(ws: State<'_, Workspace>) -> CmdResult<ScheduleInfo> {
    ws.schedule_info().map_err(err)
}

/// `axp schedule list`
#[tauri::command]
async fn schedule_list(ws: State<'_, Workspace>) -> CmdResult<Vec<ScheduleView>> {
    ws.list_schedules().await.map_err(err)
}

/// Comando `axp schedule add` equivalente.
#[tauri::command]
fn schedule_add_command(input: NewSchedule) -> String {
    Workspace::add_schedule_command(&input)
}

/// `axp schedule add`
#[tauri::command]
async fn schedule_add(ws: State<'_, Workspace>, input: NewSchedule) -> CmdResult<ScheduleDone> {
    ws.add_schedule(input).await.map_err(err)
}

/// `axp schedule set|enable|disable`
#[tauri::command]
async fn schedule_set(ws: State<'_, Workspace>, input: ScheduleUpdate) -> CmdResult<ScheduleDone> {
    ws.set_schedule(input).await.map_err(err)
}

/// `axp schedule remove`
#[tauri::command]
async fn schedule_remove(ws: State<'_, Workspace>, id: String) -> CmdResult<String> {
    ws.remove_schedule(&id).await.map_err(err)
}

/// `axp schedule run` ("Executar agora")
#[tauri::command]
async fn schedule_run(
    app: tauri::AppHandle,
    ws: State<'_, Workspace>,
    id: String,
) -> CmdResult<ScheduleRunDone> {
    let op = track(
        &app,
        &ws,
        "schedule-run",
        format!("Executar o agendamento {id}"),
    );
    scope(op, ws.run_schedule(&id, RunOrigin::Manual))
        .await
        .map_err(err)
}

/// Abre no Explorer a pasta dos logs ou um log dela (nada fora da pasta dos logs).
#[tauri::command]
fn logs_open(ws: State<'_, Workspace>, file: Option<String>) -> CmdResult<String> {
    let dir = axp_core::progress::logs_dir(ws.home().root());
    std::fs::create_dir_all(&dir).map_err(|e| err(axp_core::Error::io(&dir, e)))?;
    let target = match file {
        Some(f) => {
            let p = PathBuf::from(&f);
            if p.parent() != Some(dir.as_path()) || !p.is_file() {
                return Err(err(axp_core::Error::InvalidSetting(format!(
                    "{f} não é um log desta pasta de dados"
                ))));
            }
            p
        }
        None => dir,
    };
    let mut cmd = std::process::Command::new("explorer");
    if target.is_file() {
        cmd.arg(format!("/select,{}", target.display()));
    } else {
        cmd.arg(&target);
    }
    cmd.spawn()
        .map_err(|e| err(axp_core::Error::io(&target, e)))?;
    Ok(target.display().to_string())
}

#[derive(serde::Deserialize)]
struct AppLogLine {
    level: String,
    line: String,
}

/// Registro geral do app (B-008): a interface manda, em lote, os comandos chamados, o tempo,
/// os erros e as falhas da própria tela. Nunca recebe argumentos com senha.
#[tauri::command]
fn app_log(ws: State<'_, Workspace>, lines: Vec<AppLogLine>) -> CmdResult<()> {
    let lines: Vec<(String, String)> = lines.into_iter().map(|l| (l.level, l.line)).collect();
    axp_core::progress::app_log(ws.home().root(), &lines)
        .map(|_| ())
        .map_err(|e| {
            err(axp_core::Error::io(
                axp_core::progress::logs_dir(ws.home().root()),
                e,
            ))
        })
}

#[derive(serde::Serialize)]
struct AppLogTail {
    file: String,
    text: String,
}

/// As últimas linhas do registro do dia, para copiar e mandar quando algo der errado.
#[tauri::command]
fn app_log_tail(ws: State<'_, Workspace>, lines: Option<usize>) -> AppLogTail {
    let (file, text) = axp_core::progress::app_log_tail(ws.home().root(), lines.unwrap_or(400));
    AppLogTail {
        file: file.display().to_string(),
        text,
    }
}

/// `axp schedule runs`
#[tauri::command]
async fn schedule_runs(
    ws: State<'_, Workspace>,
    id: Option<String>,
    limit: u32,
) -> CmdResult<Vec<ScheduleRun>> {
    ws.schedule_runs(id.as_deref(), limit).await.map_err(err)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let home = match resolve_home() {
        Ok(h) => h,
        Err(e) => {
            // Sem pasta de dados não há o que abrir (ex.: o seletor foi cancelado).
            rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Error)
                .set_title("AxChemy")
                .set_description(e.to_string())
                .show();
            return;
        }
    };
    // rclone.conf: AXP_RCLONE_CONFIG, ou dentro da pasta de dados fora do app instalado
    // (sempre o caso em desenvolvimento), ou o padrão do rclone (DECISIONS D-018, D-034).
    let rclone = RcloneRunner::system(home.rclone_config(std::env::var_os("AXP_RCLONE_CONFIG")));
    let _ = axp_core::progress::app_log(
        home.root(),
        &[(
            "info".into(),
            format!(
                "=== app aberto · versão {} · pasta de dados {}",
                env!("CARGO_PKG_VERSION"),
                home.root().display()
            ),
        )],
    );
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(Workspace::new(home).with_rclone(rclone))
        .invoke_handler(tauri::generate_handler![
            app_info,
            app_log,
            app_log_tail,
            config_export,
            config_inspect,
            config_import,
            machine_info,
            project_list,
            project_get,
            folder_inspect,
            project_create_command,
            project_create,
            activity_list,
            backend_list,
            backend_add_command,
            backend_add,
            backend_remove,
            backend_test,
            lfs_status,
            lfs_plan,
            lfs_use,
            rclone_info,
            remote_list,
            remote_add_command,
            remote_add,
            remote_set,
            remote_remove,
            remote_test,
            remote_status,
            remote_authorize,
            remote_copy,
            backup_info,
            backup_repo_list,
            backup_repo_add,
            backup_repo_add_from_file,
            backup_repo_set,
            backup_repo_remove,
            backup_job_list,
            backup_job_add_command,
            backup_job_add,
            backup_job_remove,
            backup_run,
            backup_snapshots,
            backup_check,
            backup_restore,
            backup_restore_test,
            backup_forget,
            schedule_info,
            schedule_list,
            schedule_add_command,
            schedule_add,
            schedule_set,
            logs_open,
            schedule_remove,
            schedule_run,
            schedule_runs,
            settings_get,
            tools_info,
            project_open,
            project_check,
            project_sync_plan,
            project_sync,
            project_history,
            project_restore,
            project_agents,
            settings_set,
            home_set,
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o app");
}
