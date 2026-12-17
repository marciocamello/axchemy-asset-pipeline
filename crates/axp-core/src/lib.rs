//! Núcleo do AxChemy Asset Pipeline.
//!
//! Toda regra de negócio mora aqui. O app desktop (Tauri) e a CLI `axp` são clientes
//! finos deste crate (constituição, princípio I).

pub mod activity;
pub mod backend;
pub mod backup;
pub mod config;
pub mod error;
pub mod git;
pub mod home;
pub mod lfs;
pub mod location;
pub mod portable;
pub mod progress;
pub mod project;
pub mod project_ops;
pub mod rclone;
pub mod remote;
pub mod restic;
pub mod schedule;
pub mod scheduler;
pub mod secrets;
pub mod service;
pub mod service_backup;
pub mod service_project;
pub mod service_remote;
pub mod service_schedule;
pub mod settings;
pub mod tools;
pub mod unreal;
pub mod zipper;

#[cfg(test)]
mod testutil;

pub use error::{Error, ErrorInfo, Result};
pub use home::Home;
pub use service::Workspace;

/// Versão do núcleo, a mesma do workspace.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Informação básica exposta ao app e à CLI.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct AppInfo {
    pub name: &'static str,
    pub version: &'static str,
}

/// Nome e versão do núcleo.
pub fn app_info() -> AppInfo {
    AppInfo {
        name: "AxChemy Asset Pipeline",
        version: VERSION,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_info_usa_versao_do_workspace() {
        let info = app_info();
        assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
        assert!(!info.name.is_empty());
    }
}
