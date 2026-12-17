//! Erros do núcleo. Cada variante tem um código estável (`code()`) para a saída `--json`
//! da CLI e para o app.

use std::path::PathBuf;

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("não foi possível determinar a pasta de dados; defina AXP_HOME")]
    NoHome,

    #[error(
        "pasta de dados não escolhida: abra o app para escolher, ou use `axp home set <pasta>`, `--home <pasta>` ou AXP_HOME"
    )]
    HomeNotSet,

    #[error("pasta de dados recusada: {0}")]
    InvalidHome(String),

    #[error("ajuste inválido: {0}")]
    InvalidSetting(String),

    #[error("erro de E/S em {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("config inválida em {path}: {source}")]
    ConfigParse {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },

    #[error(
        "config em {path} tem versão {found}, mas esta versão do AxChemy só entende até a {supported}"
    )]
    ConfigVersion {
        path: PathBuf,
        found: u64,
        supported: u32,
    },

    #[error(
        "id inválido '{0}': use de 1 a 40 caracteres, minúsculas, dígitos e '-', começando por letra"
    )]
    InvalidId(String),

    #[error("remoto Git inválido: {0}")]
    InvalidRepo(String),

    #[error("branch inválida '{0}'")]
    InvalidBranch(String),

    #[error("a pasta {0} não existe ou não é uma pasta")]
    NotAFolder(PathBuf),

    #[error("a pasta {0} não tem arquivo .uproject; não parece um projeto Unreal")]
    NoUproject(PathBuf),

    #[error("a pasta {path} tem mais de um .uproject ({files}); deixe só um")]
    ManyUprojects { path: PathBuf, files: String },

    #[error("não foi possível ler {path}: {source}")]
    UprojectParse {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },

    #[error("já existe um projeto com o id '{0}'")]
    DuplicateId(String),

    #[error("a pasta {path} já está registrada no projeto '{id}'")]
    DuplicatePath { path: PathBuf, id: String },

    #[error("projeto '{0}' não encontrado")]
    ProjectNotFound(String),

    #[error("git não encontrado; instale o Git for Windows (com Git LFS) e reabra o app")]
    GitMissing,

    #[error("{command} falhou: {message}")]
    Git { command: String, message: String },

    #[error("backend inválido: {0}")]
    InvalidBackend(String),

    #[error("já existe um backend com o id '{0}'")]
    DuplicateBackend(String),

    #[error("backend '{0}' não encontrado")]
    BackendNotFound(String),

    #[error("o backend '{id}' está em uso por: {projects}")]
    BackendInUse { id: String, projects: String },

    #[error(
        "o repositório LFS {url} já é do projeto '{project}'; escolha outro nome de repositório"
    )]
    LfsUrlInUse { url: String, project: String },

    #[error("migração parou no passo '{step}': {message}. O .lfsconfig não foi alterado")]
    MigrationFailed { step: String, message: String },

    #[error("rclone não encontrado; instale com `winget install Rclone.Rclone` e reabra o app")]
    RcloneMissing,

    #[error("{command} falhou: {message}")]
    Rclone { command: String, message: String },

    #[error("remote inválido: {0}")]
    InvalidRemote(String),

    #[error("já existe um remote chamado '{0}'")]
    DuplicateRemote(String),

    #[error("remote '{0}' não encontrado")]
    RemoteNotFound(String),

    #[error("o token do remote '{0}' venceu; reautorize no navegador antes de copiar")]
    TokenExpired(String),

    #[error("o remote '{name}' já enviou {used} nas últimas 24 h (teto {cap}); tente mais tarde")]
    DailyCapReached {
        name: String,
        used: String,
        cap: String,
    },

    #[error("restic não encontrado; instale com `winget install restic.restic` e reabra o app")]
    ResticMissing,

    #[error("{command} falhou: {message}")]
    Restic { command: String, message: String },

    #[error("senha errada para o repositório '{0}'")]
    WrongPassword(String),

    #[error("não há repositório Restic em {0}; cadastre com --init para criar")]
    RepoMissing(String),

    #[error("repositório de backup inválido: {0}")]
    InvalidBackupRepo(String),

    #[error("já existe um repositório de backup com o id '{0}'")]
    DuplicateBackupRepo(String),

    #[error("repositório de backup '{0}' não encontrado")]
    BackupRepoNotFound(String),

    #[error("trabalho de backup inválido: {0}")]
    InvalidJob(String),

    #[error("trabalho de backup '{0}' não encontrado")]
    JobNotFound(String),

    #[error("agendamento inválido: {0}")]
    InvalidSchedule(String),

    #[error("já existe um agendamento com o id '{0}'")]
    DuplicateSchedule(String),

    #[error("agendamento '{0}' não encontrado")]
    ScheduleNotFound(String),

    #[error("'{0}' é usado pelos agendamentos: {1}")]
    UsedBySchedule(String, String),

    #[error("Agendador de Tarefas: {0}")]
    Scheduler(String),

    #[error("o repositório '{0}' está em uso por: {1}")]
    BackupRepoInUse(String, String),

    #[error("a senha do repositório '{0}' não está guardada; cadastre de novo informando a senha")]
    SecretMissing(String),

    #[error("cofre de senhas: {0}")]
    Secret(String),

    #[error("a pasta {0} não é a raiz de um repositório Git")]
    NotAGitRepo(PathBuf),

    #[error("versão '{0}' não encontrada no repositório (use uma tag, branch ou hash de commit)")]
    InvalidRevision(String),

    #[error("restauração recusada: {0}")]
    RestoreRefused(String),

    #[error("limpeza recusada: {0}")]
    PruneRefused(String),

    #[error("arquivo de configuração exportada inválido: {0}")]
    InvalidBackupFile(String),

    #[error("senha do arquivo exportado incorreta ou ausente")]
    BackupFilePassword,

    #[error("erro no banco local: {0}")]
    Db(#[from] sqlx::Error),

    #[error("erro ao preparar o banco local: {0}")]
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
