//! Core errors. Each variant has a stable code (`code()`) for the CLI `--json` output
//! and for the app. Messages are in English (B-010, D-050).

use std::path::PathBuf;

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("could not determine the data folder; set AXP_HOME")]
    NoHome,

    #[error(
        "data folder not chosen: open the app to choose it, or use `axp home set <folder>`, `--home <folder>` or AXP_HOME"
    )]
    HomeNotSet,

    #[error("data folder refused: {0}")]
    InvalidHome(String),

    #[error("invalid setting: {0}")]
    InvalidSetting(String),

    #[error("I/O error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("invalid config at {path}: {source}")]
    ConfigParse {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },

    #[error(
        "config at {path} has version {found}, but this version of AxChemy only understands up to {supported}"
    )]
    ConfigVersion {
        path: PathBuf,
        found: u64,
        supported: u32,
    },

    #[error(
        "invalid id '{0}': use 1 to 40 characters, lowercase letters, digits and '-', starting with a letter"
    )]
    InvalidId(String),

    #[error("invalid Git remote: {0}")]
    InvalidRepo(String),

    #[error("invalid branch '{0}'")]
    InvalidBranch(String),

    #[error("{0} does not exist or is not a folder")]
    NotAFolder(PathBuf),

    #[error("the folder {0} has no .uproject file; it does not look like an Unreal project")]
    NoUproject(PathBuf),

    #[error("the folder {path} has more than one .uproject ({files}); keep only one")]
    ManyUprojects { path: PathBuf, files: String },

    #[error("could not read {path}: {source}")]
    UprojectParse {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },

    #[error("a project with the id '{0}' already exists")]
    DuplicateId(String),

    #[error("the folder {path} is already registered as project '{id}'")]
    DuplicatePath { path: PathBuf, id: String },

    #[error("project '{0}' not found")]
    ProjectNotFound(String),

    #[error("git not found; install Git for Windows (with Git LFS) and reopen the app")]
    GitMissing,

    #[error("{command} failed: {message}")]
    Git { command: String, message: String },

    #[error("invalid backend: {0}")]
    InvalidBackend(String),

    #[error("a backend with the id '{0}' already exists")]
    DuplicateBackend(String),

    #[error("backend '{0}' not found")]
    BackendNotFound(String),

    #[error("backend '{id}' is in use by: {projects}")]
    BackendInUse { id: String, projects: String },

    #[error(
        "the LFS repository {url} already belongs to project '{project}'; choose another repository name"
    )]
    LfsUrlInUse { url: String, project: String },

    #[error("migration stopped at step '{step}': {message}. The .lfsconfig was not changed")]
    MigrationFailed { step: String, message: String },

    #[error("rclone not found; install it with `winget install Rclone.Rclone` and reopen the app")]
    RcloneMissing,

    #[error("{command} failed: {message}")]
    Rclone { command: String, message: String },

    #[error("invalid remote: {0}")]
    InvalidRemote(String),

    #[error("a remote named '{0}' already exists")]
    DuplicateRemote(String),

    #[error("remote '{0}' not found")]
    RemoteNotFound(String),

    #[error("the token of remote '{0}' expired; authorize it again in the browser before copying")]
    TokenExpired(String),

    #[error(
        "remote '{name}' already uploaded {used} in the last 24 h (cap {cap}); try again later"
    )]
    DailyCapReached {
        name: String,
        used: String,
        cap: String,
    },

    #[error("restic not found; install it with `winget install restic.restic` and reopen the app")]
    ResticMissing,

    #[error("{command} failed: {message}")]
    Restic { command: String, message: String },

    #[error("wrong password for repository '{0}'")]
    WrongPassword(String),

    #[error("there is no Restic repository at {0}; add it with --init to create one")]
    RepoMissing(String),

    #[error("invalid backup repository: {0}")]
    InvalidBackupRepo(String),

    #[error("a backup repository with the id '{0}' already exists")]
    DuplicateBackupRepo(String),

    #[error("backup repository '{0}' not found")]
    BackupRepoNotFound(String),

    #[error("invalid backup job: {0}")]
    InvalidJob(String),

    #[error("backup job '{0}' not found")]
    JobNotFound(String),

    #[error("invalid schedule: {0}")]
    InvalidSchedule(String),

    #[error("a schedule with the id '{0}' already exists")]
    DuplicateSchedule(String),

    #[error("schedule '{0}' not found")]
    ScheduleNotFound(String),

    #[error("'{0}' is used by the schedules: {1}")]
    UsedBySchedule(String, String),

    #[error("Task Scheduler: {0}")]
    Scheduler(String),

    #[error("repository '{0}' is in use by: {1}")]
    BackupRepoInUse(String, String),

    #[error("the password of repository '{0}' is not stored; add it again with the password")]
    SecretMissing(String),

    #[error("password vault: {0}")]
    Secret(String),

    #[error("the folder {0} is not the root of a Git repository")]
    NotAGitRepo(PathBuf),

    #[error("version '{0}' not found in the repository (use a tag, branch or commit hash)")]
    InvalidRevision(String),

    #[error("restore refused: {0}")]
    RestoreRefused(String),

    #[error("cleanup refused: {0}")]
    PruneRefused(String),

    #[error("invalid exported configuration file: {0}")]
    InvalidBackupFile(String),

    #[error("wrong or missing password for the exported file")]
    BackupFilePassword,

    #[error("local database error: {0}")]
    Db(#[from] sqlx::Error),

    #[error("error preparing the local database: {0}")]
    Migrate(#[from] sqlx::migrate::MigrateError),
}

impl Error {
    /// Código estável, usado na saída JSON. Não renomear sem registrar em DECISIONS.
    pub fn code(&self) -> &'static str {
        match self {
            Error::NoHome => "no_home",
            Error::HomeNotSet => "home_not_set",
            Error::InvalidHome(_) => "invalid_home",
            Error::InvalidSetting(_) => "invalid_setting",
            Error::ResticMissing => "restic_missing",
            Error::Restic { .. } => "restic",
            Error::WrongPassword(_) => "wrong_password",
            Error::RepoMissing(_) => "repo_missing",
            Error::InvalidBackupRepo(_) => "invalid_backup_repo",
            Error::DuplicateBackupRepo(_) => "duplicate_backup_repo",
            Error::BackupRepoNotFound(_) => "backup_repo_not_found",
            Error::InvalidJob(_) => "invalid_job",
            Error::JobNotFound(_) => "job_not_found",
            Error::InvalidSchedule(_) => "invalid_schedule",
            Error::DuplicateSchedule(_) => "duplicate_schedule",
            Error::ScheduleNotFound(_) => "schedule_not_found",
            Error::UsedBySchedule(..) => "used_by_schedule",
            Error::Scheduler(_) => "scheduler",
            Error::BackupRepoInUse(..) => "backup_repo_in_use",
            Error::SecretMissing(_) => "secret_missing",
            Error::Secret(_) => "secret",
            Error::RestoreRefused(_) => "restore_refused",
            Error::NotAGitRepo(_) => "not_a_git_repo",
            Error::InvalidRevision(_) => "invalid_revision",
            Error::PruneRefused(_) => "prune_refused",
            Error::InvalidBackupFile(_) => "invalid_backup_file",
            Error::BackupFilePassword => "backup_file_password",
            Error::Io { .. } => "io",
            Error::ConfigParse { .. } => "config_parse",
            Error::ConfigVersion { .. } => "config_version",
            Error::InvalidId(_) => "invalid_id",
            Error::InvalidRepo(_) => "invalid_repo",
            Error::InvalidBranch(_) => "invalid_branch",
            Error::NotAFolder(_) => "not_a_folder",
            Error::NoUproject(_) => "no_uproject",
            Error::ManyUprojects { .. } => "many_uprojects",
            Error::UprojectParse { .. } => "uproject_parse",
            Error::DuplicateId(_) => "duplicate_id",
            Error::DuplicatePath { .. } => "duplicate_path",
            Error::ProjectNotFound(_) => "project_not_found",
            Error::GitMissing => "git_missing",
            Error::Git { .. } => "git",
            Error::InvalidBackend(_) => "invalid_backend",
            Error::DuplicateBackend(_) => "duplicate_backend",
            Error::BackendNotFound(_) => "backend_not_found",
            Error::BackendInUse { .. } => "backend_in_use",
            Error::LfsUrlInUse { .. } => "lfs_url_in_use",
            Error::MigrationFailed { .. } => "migration_failed",
            Error::RcloneMissing => "rclone_missing",
            Error::Rclone { .. } => "rclone",
            Error::InvalidRemote(_) => "invalid_remote",
            Error::DuplicateRemote(_) => "duplicate_remote",
            Error::RemoteNotFound(_) => "remote_not_found",
            Error::TokenExpired(_) => "token_expired",
            Error::DailyCapReached { .. } => "daily_cap_reached",
            Error::Db(_) => "db",
            Error::Migrate(_) => "db_migrate",
        }
    }

    pub fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Error::Io {
            path: path.into(),
            source,
        }
    }
}

/// Forma serializável de um erro, para JSON e para o app.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ErrorInfo {
    pub code: &'static str,
    pub message: String,
}

impl From<&Error> for ErrorInfo {
    fn from(e: &Error) -> Self {
        ErrorInfo {
            code: e.code(),
            message: e.to_string(),
        }
    }
}
