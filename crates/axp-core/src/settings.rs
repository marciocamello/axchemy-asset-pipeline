//! Ajustes do app no `config.json` v6 (D-034): onde ficam as senhas, qual agendador e qual
//! `axp.exe` as tarefas chamam. Item vazio = automático.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::config;
use crate::error::{Error, Result};
use crate::home::{Home, HomeInfo};
use crate::scheduler::Scheduler;
use crate::secrets::SecretStore;
use crate::service::Workspace;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SecretMode {
    /// Gerenciador de Credenciais do Windows.
    Windows,
    /// `secrets.json` na pasta de dados.
    File,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SchedulerMode {
    /// Agendador de Tarefas do Windows, pasta `\AxChemy\`.
    Windows,
    /// XML das tarefas em `<pasta de dados>\scheduler`; nada vai para o Windows.
    Folder,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secrets: Option<SecretMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scheduler: Option<SchedulerMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub axp_path: Option<PathBuf>,
    /// Modo de depuração: log com a saída inteira de cada comando e `GIT_TRACE` (B-008).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub debug: bool,
    /// Tema do app (spec 010, D-043). `None` = escuro.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<Theme>,
    /// Idioma da interface (spec 010, D-044). `None` = português (Brasil).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<Language>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    Dark,
    Light,
    /// Segue o tema do Windows.
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Language {
    #[default]
    #[serde(rename = "pt-BR")]
    PtBr,
    #[serde(rename = "en")]
    En,
}

fn parse_theme(v: &str) -> Result<Option<Theme>> {
    match v.trim() {
        "" | "auto" | "dark" => Ok(None),
        "light" => Ok(Some(Theme::Light)),
        "system" => Ok(Some(Theme::System)),
        o => Err(Error::InvalidSetting(format!(
            "theme '{o}': use dark, light or system"
        ))),
    }
}

fn parse_language(v: &str) -> Result<Option<Language>> {
    match v.trim() {
        "" | "auto" | "pt-BR" | "pt-br" | "pt" => Ok(None),
        "en" | "en-US" | "en-us" => Ok(Some(Language::En)),
        o => Err(Error::InvalidSetting(format!(
            "language '{o}': use pt-BR or en"
        ))),
    }
}

/// Senhas: Windows para a pasta do usuário (escolhida ou padrão); arquivo para `AXP_HOME` e
/// pastas explícitas (testes).
pub fn default_secret_mode(home: &Home) -> SecretMode {
    if home.is_user_folder() && cfg!(windows) {
        SecretMode::Windows
    } else {
        SecretMode::File
    }
}

/// Agendador do Windows só no app instalado; desenvolvimento e testes usam a pasta.
pub fn default_scheduler_mode(home: &Home) -> SchedulerMode {
    if home.is_installed() && cfg!(windows) {
        SchedulerMode::Windows
    } else {
        SchedulerMode::Folder
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ModeView<T> {
    /// `None` = automático.
    pub configured: Option<T>,
    pub automatic: T,
    pub effective: T,
    pub label: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AxpView {
    /// Caminho escolhido pelo usuário; `None` = detectar.
    pub configured: Option<PathBuf>,
    /// O que a detecção acha (ao lado do executável, ou `axp.exe` do PATH).
    pub detected: PathBuf,
    pub effective: PathBuf,
    pub found: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SettingsView {
    pub home: HomeInfo,
    pub dev: bool,
    pub secrets: ModeView<SecretMode>,
    pub scheduler: ModeView<SchedulerMode>,
    pub axp: AxpView,
    pub debug: bool,
    /// Onde ficam os logs das operações (`<pasta de dados>\logs`).
    pub logs_dir: PathBuf,
    pub theme: Theme,
    pub language: Language,
}

/// Mudanças: `None` = não mexe; `"auto"` = volta ao automático.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SettingsUpdate {
    #[serde(default)]
    pub secrets: Option<String>,
    #[serde(default)]
    pub scheduler: Option<String>,
    #[serde(default)]
    pub axp_path: Option<String>,
    #[serde(default)]
    pub debug: Option<bool>,
    /// dark | light | system
    #[serde(default)]
    pub theme: Option<String>,
    /// pt-BR | en
    #[serde(default)]
    pub language: Option<String>,
}

fn parse_secret(v: &str) -> Result<Option<SecretMode>> {
    match v.trim() {
        "auto" | "" => Ok(None),
        "windows" => Ok(Some(SecretMode::Windows)),
        "file" => Ok(Some(SecretMode::File)),
        o => Err(Error::InvalidSetting(format!(
            "passwords '{o}': use windows, file or auto"
        ))),
    }
}

fn parse_scheduler(v: &str) -> Result<Option<SchedulerMode>> {
    match v.trim() {
        "auto" | "" => Ok(None),
        "windows" => Ok(Some(SchedulerMode::Windows)),
        "folder" => Ok(Some(SchedulerMode::Folder)),
        o => Err(Error::InvalidSetting(format!(
            "scheduler '{o}': use windows, folder or auto"
        ))),
    }
}

fn parse_axp(v: &str) -> Result<Option<PathBuf>> {
    let v = v.trim().trim_matches('"');
    if v.is_empty() || v == "auto" {
        return Ok(None);
    }
    let p = Path::new(v);
    if !p.is_absolute() {
        return Err(Error::InvalidSetting(format!(
            "axp '{v}': enter the full path of axp.exe"
        )));
    }
    if !p.is_file() {
        return Err(Error::InvalidSetting(format!(
            "axp '{v}': the file does not exist"
        )));
    }
    Ok(Some(crate::home::normalize(p)))
}

impl Workspace {
    /// Ajustes gravados; config ilegível conta como "tudo automático".
    pub fn app_settings(&self) -> AppSettings {
        config::load(&self.home)
            .map(|c| c.settings)
            .unwrap_or_default()
    }

    pub fn secret_mode(&self) -> SecretMode {
        self.app_settings()
            .secrets
            .unwrap_or_else(|| default_secret_mode(&self.home))
    }

    pub fn scheduler_mode(&self) -> SchedulerMode {
        self.app_settings()
            .scheduler
            .unwrap_or_else(|| default_scheduler_mode(&self.home))
    }

    pub fn secret_store(&self) -> SecretStore {
        SecretStore::for_mode(self.secret_mode(), &self.home)
    }

    pub fn scheduler(&self) -> Scheduler {
        Scheduler::for_mode(self.scheduler_mode(), &self.home)
    }

    /// `axp.exe` achado sem ajuste: o informado pelo cliente, ou ao lado do executável atual,
    /// ou `axp.exe` do PATH.
    pub fn detected_axp(&self) -> PathBuf {
        if let Some(p) = &self.axp {
            return p.clone();
        }
        let name = if cfg!(windows) { "axp.exe" } else { "axp" };
        std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(|d| d.join(name)))
            .filter(|p| p.is_file())
            .unwrap_or_else(|| PathBuf::from(name))
    }

    /// `axp.exe` das tarefas: o configurado, senão o detectado.
    pub fn axp_path(&self) -> PathBuf {
        self.app_settings()
            .axp_path
            .unwrap_or_else(|| self.detected_axp())
    }

    pub fn settings(&self) -> SettingsView {
        let s = self.app_settings();
        let secrets = s.secrets.unwrap_or_else(|| default_secret_mode(&self.home));
        let scheduler = s
            .scheduler
            .unwrap_or_else(|| default_scheduler_mode(&self.home));
        let detected = self.detected_axp();
        let effective = s.axp_path.clone().unwrap_or_else(|| detected.clone());
        SettingsView {
            home: HomeInfo::from(&self.home),
            dev: self.home.is_dev(),
            secrets: ModeView {
                configured: s.secrets,
                automatic: default_secret_mode(&self.home),
                effective: secrets,
                label: SecretStore::for_mode(secrets, &self.home).info().label,
            },
            scheduler: ModeView {
                configured: s.scheduler,
                automatic: default_scheduler_mode(&self.home),
                effective: scheduler,
                label: Scheduler::for_mode(scheduler, &self.home).info().label,
            },
            axp: AxpView {
                configured: s.axp_path,
                detected,
                found: effective.is_file(),
                effective,
            },
            debug: s.debug,
            logs_dir: crate::progress::logs_dir(self.home.root()),
            theme: s.theme.unwrap_or_default(),
            language: s.language.unwrap_or_default(),
        }
    }

    /// Nova operação com log em `<pasta de dados>\logs` e o modo de depuração dos ajustes.
    pub fn op(
        &self,
        id: impl Into<String>,
        title: impl Into<String>,
        sink: Option<crate::progress::Sink>,
    ) -> crate::progress::Op {
        let dir = crate::progress::logs_dir(self.home.root());
        crate::progress::Op::new(id, title, sink, Some(&dir), self.app_settings().debug)
    }

    /// Grava os ajustes. Não migra senhas nem tarefas: quem troca o modo é avisado na tela.
    pub fn set_settings(&self, update: SettingsUpdate) -> Result<SettingsView> {
        let mut c = config::load(&self.home)?;
        if let Some(v) = &update.secrets {
            c.settings.secrets = parse_secret(v)?;
        }
        if let Some(v) = &update.scheduler {
            c.settings.scheduler = parse_scheduler(v)?;
        }
        if let Some(v) = &update.axp_path {
            c.settings.axp_path = parse_axp(v)?;
        }
        if let Some(v) = update.debug {
            c.settings.debug = v;
        }
        if let Some(v) = &update.theme {
            c.settings.theme = parse_theme(v)?;
        }
        if let Some(v) = &update.language {
            c.settings.language = parse_language(v)?;
        }
        config::save(&self.home, &c)?;
        Ok(self.settings())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::temp_home;

    #[test]
    fn pasta_explicita_usa_arquivo_e_agendador_de_pasta() {
        let (_d, home) = temp_home();
        let ws = Workspace::new(home);
        let v = ws.settings();
        assert_eq!(v.secrets.effective, SecretMode::File);
        assert_eq!(v.scheduler.effective, SchedulerMode::Folder);
        assert!(matches!(ws.secret_store(), SecretStore::File(_)));
        assert!(matches!(ws.scheduler(), Scheduler::Folder(_)));
    }

    #[test]
    fn padroes_pela_origem_da_pasta() {
        let chosen = Home::resolve(None, Some("C:/d".into()), false).unwrap();
        let dev = chosen.clone().with_dev(true);
        if cfg!(windows) {
            assert_eq!(default_secret_mode(&chosen), SecretMode::Windows);
            assert_eq!(default_secret_mode(&dev), SecretMode::Windows);
            assert_eq!(default_scheduler_mode(&chosen), SchedulerMode::Windows);
        }
        assert_eq!(default_scheduler_mode(&dev), SchedulerMode::Folder);
        let env = Home::resolve(Some("C:/e".into()), None, false).unwrap();
        assert_eq!(default_secret_mode(&env), SecretMode::File);
        assert_eq!(default_scheduler_mode(&env), SchedulerMode::Folder);
    }

    #[test]
    fn grava_e_volta_ao_automatico() {
        let (d, home) = temp_home();
        let ws = Workspace::new(home.clone());
        let axp = d.path().join("axp.exe");
        std::fs::write(&axp, "").unwrap();
        let v = ws
            .set_settings(SettingsUpdate {
                secrets: Some("file".into()),
                scheduler: Some("folder".into()),
                axp_path: Some(axp.display().to_string()),
                debug: Some(true),
                theme: Some("light".into()),
                language: Some("en".into()),
            })
            .unwrap();
        assert!(v.debug && ws.op("t", "T", None).debug());
        assert_eq!((v.theme, v.language), (Theme::Light, Language::En));
        assert!(v.logs_dir.ends_with("logs"));
        assert_eq!(v.secrets.configured, Some(SecretMode::File));
        assert_eq!(v.axp.configured.as_deref(), Some(axp.as_path()));
        assert!(v.axp.found);
        assert_eq!(ws.axp_path(), axp);
        let text = std::fs::read_to_string(home.config_path()).unwrap();
        assert!(text.contains("\"settings\""), "{text}");

        let v = ws
            .set_settings(SettingsUpdate {
                axp_path: Some("auto".into()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(v.axp.configured, None);
        assert_eq!(v.secrets.configured, Some(SecretMode::File));
        assert_eq!(v.theme, Theme::Light, "outros ajustes ficam");
        let v = ws
            .set_settings(SettingsUpdate {
                theme: Some("dark".into()),
                language: Some("pt-BR".into()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!((v.theme, v.language), (Theme::Dark, Language::PtBr));
        let text = std::fs::read_to_string(home.config_path()).unwrap();
        assert!(!text.contains("\"theme\""), "padrão não é gravado: {text}");
    }

    #[test]
    fn recusa_valores_invalidos() {
        let (_d, home) = temp_home();
        let ws = Workspace::new(home);
        for u in [
            SettingsUpdate {
                secrets: Some("nuvem".into()),
                ..Default::default()
            },
            SettingsUpdate {
                scheduler: Some("cron".into()),
                ..Default::default()
            },
            SettingsUpdate {
                axp_path: Some("axp.exe".into()),
                ..Default::default()
            },
            SettingsUpdate {
                theme: Some("rosa".into()),
                ..Default::default()
            },
            SettingsUpdate {
                language: Some("fr".into()),
                ..Default::default()
            },
            SettingsUpdate {
                axp_path: Some("C:/nao/existe/axp.exe".into()),
                ..Default::default()
            },
        ] {
            assert_eq!(ws.set_settings(u).unwrap_err().code(), "invalid_setting");
        }
    }
}
