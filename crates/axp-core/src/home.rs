//! Pasta de dados do AxChemy (config e banco). Ver DECISIONS D-006 e D-033.
//!
//! Ordem: `--home`/`AXP_HOME` → pasta escolhida pelo usuário (arquivo de localização, ver
//! `location`) → em build de desenvolvimento, nenhuma (o app pede, a CLI explica) →
//! `%APPDATA%\AxChemy`. Nenhum caminho é embutido na compilação. O núcleo nunca lê variáveis
//! de ambiente por conta própria: quem chama passa os valores, e os testes usam sempre uma
//! `Home` explícita.

use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};

use crate::error::{Error, Result};

pub const CONFIG_FILE: &str = "config.json";
pub const DB_FILE: &str = "axchemy.db";
pub const APP_DIR: &str = "AxChemy";

/// De onde veio a pasta de dados.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HomeSource {
    /// `--home` ou `AXP_HOME`.
    Env,
    /// Escolhida pelo usuário (app ou `axp home set`).
    Chosen,
    /// `%APPDATA%\AxChemy`, o padrão do app instalado.
    AppData,
    /// Informada pelo código (testes, ferramentas).
    Explicit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Home {
    root: PathBuf,
    source: HomeSource,
    /// Build de desenvolvimento (debug): nada vai para o Agendador do Windows por padrão.
    dev: bool,
}

impl Home {
    /// Home numa pasta escolhida (testes, ferramentas).
    pub fn at(root: impl Into<PathBuf>) -> Self {
        Home {
            root: root.into(),
            source: HomeSource::Explicit,
            dev: false,
        }
    }

    /// Resolve a pasta de dados.
    ///
    /// - `env_value`: `--home` ou `AXP_HOME`, se houver.
    /// - `chosen`: a pasta escolhida pelo usuário (arquivo de localização), se houver.
    /// - `dev`: build de desenvolvimento. Sem as duas anteriores, não há padrão: erro
    ///   `home_not_set`, para o app pedir a pasta.
    pub fn resolve(
        env_value: Option<OsString>,
        chosen: Option<PathBuf>,
        dev: bool,
    ) -> Result<Self> {
        if let Some(v) = env_value.filter(|v| !v.is_empty()) {
            return Ok(Home {
                root: normalize(Path::new(&v)),
                source: HomeSource::Env,
                dev,
            });
        }
        if let Some(c) = chosen.filter(|c| !c.as_os_str().is_empty()) {
            return Ok(Home {
                root: normalize(&c),
                source: HomeSource::Chosen,
                dev,
            });
        }
        if dev {
            return Err(Error::HomeNotSet);
        }
        let base = dirs::config_dir().ok_or(Error::NoHome)?;
        Ok(Home {
            root: base.join(APP_DIR),
            source: HomeSource::AppData,
            dev,
        })
    }

    /// Marca a home como de desenvolvimento (ou não).
    pub fn with_dev(mut self, dev: bool) -> Self {
        self.dev = dev;
        self
    }

    pub fn is_dev(&self) -> bool {
        self.dev
    }

    /// Pasta do próprio usuário (escolhida ou padrão), fora de testes e de `AXP_HOME`.
    pub fn is_user_folder(&self) -> bool {
        matches!(self.source, HomeSource::Chosen | HomeSource::AppData)
    }

    /// App instalado de verdade: pasta do usuário e build de release.
    pub fn is_installed(&self) -> bool {
        self.is_user_folder() && !self.dev
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn source(&self) -> HomeSource {
        self.source
    }

    pub fn config_path(&self) -> PathBuf {
        self.root.join(CONFIG_FILE)
    }

    /// `rclone.conf` que o AxChemy usa (D-018). `None` = o padrão do próprio rclone.
    ///
    /// - `explicit`: o valor de `AXP_RCLONE_CONFIG`, se houver.
    /// - App instalado (D-034): o padrão do rclone.
    /// - Demais casos (`AXP_HOME`, desenvolvimento, testes): o `rclone.conf` fica dentro da
    ///   pasta de dados, para nunca tocar no real.
    pub fn rclone_config(&self, explicit: Option<OsString>) -> Option<PathBuf> {
        if let Some(v) = explicit.filter(|v| !v.is_empty()) {
            return Some(normalize(Path::new(&v)));
        }
        if self.is_installed() {
            None
        } else {
            Some(self.root.join("rclone.conf"))
        }
    }

    /// Pasta de trabalho temporário (clones de conferência, testes de conexão).
    pub fn tmp_path(&self) -> PathBuf {
        self.root.join("tmp")
    }

    pub fn db_path(&self) -> PathBuf {
        self.root.join(DB_FILE)
    }

    /// Cria a pasta se ainda não existir.
    pub fn ensure(&self) -> Result<()> {
        std::fs::create_dir_all(&self.root).map_err(|e| Error::io(&self.root, e))
    }
}

/// Remove `.` e resolve `..` só pelo texto do caminho (sem tocar no disco).
pub fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

impl HomeSource {
    pub fn as_str(self) -> &'static str {
        match self {
            HomeSource::Env => "--home / AXP_HOME",
            HomeSource::Chosen => "escolhida",
            HomeSource::AppData => "%APPDATA% (padrão)",
            HomeSource::Explicit => "explícita",
        }
    }
}

/// Confere uma pasta antes de ela virar a pasta de dados (D-033).
///
/// Precisa ser um caminho absoluto, não pode ser um arquivo e não pode ficar dentro de uma
/// pasta `target/` do Cargo (marcada por `CACHEDIR.TAG`), que o `cargo clean` apaga.
pub fn validate_data_dir(path: &Path) -> Result<PathBuf> {
    if path.as_os_str().is_empty() || !path.is_absolute() {
        return Err(Error::InvalidHome(format!(
            "'{}' não é um caminho absoluto",
            path.display()
        )));
    }
    let path = normalize(path);
    if path.exists() && !path.is_dir() {
        return Err(Error::InvalidHome(format!(
            "{} é um arquivo, não uma pasta",
            path.display()
        )));
    }
    if let Some(t) = path.ancestors().find(|a| a.join("CACHEDIR.TAG").is_file()) {
        return Err(Error::InvalidHome(format!(
            "{} fica dentro de {}, uma pasta de build que o `cargo clean` apaga",
            path.display(),
            t.display()
        )));
    }
    Ok(path)
}

/// Dados da home para exibir (CLI `axp home`, rodapé do app).
#[derive(Debug, Clone, serde::Serialize)]
pub struct HomeInfo {
    pub root: PathBuf,
    pub source: HomeSource,
    pub config: PathBuf,
    pub db: PathBuf,
}

impl From<&Home> for HomeInfo {
    fn from(h: &Home) -> Self {
        HomeInfo {
            root: h.root.clone(),
            source: h.source,
            config: h.config_path(),
            db: h.db_path(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_tem_prioridade() {
        let h = Home::resolve(Some("C:/x".into()), Some("C:/escolhida".into()), true).unwrap();
        assert_eq!(h.root(), Path::new("C:/x"));
        assert_eq!(h.source(), HomeSource::Env);
        assert!(h.is_dev());
    }

    #[test]
    fn env_vazio_e_ignorado() {
        let h = Home::resolve(Some("".into()), Some("C:/escolhida".into()), false).unwrap();
        assert_eq!(h.source(), HomeSource::Chosen);
        assert_eq!(h.root(), Path::new("C:/escolhida"));
        assert!(h.is_installed());
    }

    #[test]
    fn dev_sem_pasta_nao_tem_padrao() {
        let e = Home::resolve(None, None, true).unwrap_err();
        assert_eq!(e.code(), "home_not_set");
        let e = Home::resolve(Some("".into()), Some(PathBuf::new()), true).unwrap_err();
        assert_eq!(e.code(), "home_not_set");
    }

    #[test]
    fn release_sem_pasta_usa_appdata() {
        if let Ok(h) = Home::resolve(None, None, false) {
            assert_eq!(h.source(), HomeSource::AppData);
            assert!(h.root().ends_with(APP_DIR));
        }
    }

    #[test]
    fn rclone_conf_real_so_no_app_instalado() {
        let chosen = Home::resolve(None, Some("C:/d".into()), false).unwrap();
        assert_eq!(chosen.rclone_config(None), None);
        let dev = chosen.clone().with_dev(true);
        assert_eq!(
            dev.rclone_config(None),
            Some(Path::new("C:/d").join("rclone.conf"))
        );
        assert!(Home::at("C:/t").rclone_config(None).is_some());
    }

    #[test]
    fn normaliza_pontos() {
        assert_eq!(
            normalize(Path::new("C:/a/crates/axp-cli/../../target/x")),
            Path::new("C:/a/target/x")
        );
        let h = Home::resolve(None, Some("C:/a/b/../dev".into()), false).unwrap();
        assert_eq!(h.root(), Path::new("C:/a/dev"));
    }

    #[test]
    fn caminhos_de_config_e_banco() {
        let h = Home::at("C:/h");
        assert_eq!(h.config_path(), Path::new("C:/h").join(CONFIG_FILE));
        assert_eq!(h.db_path(), Path::new("C:/h").join(DB_FILE));
    }

    #[test]
    fn pasta_de_dados_validada() {
        let d = crate::testutil::temp_dir();
        // A própria pasta de testes fica dentro da target/ do Cargo.
        let e = validate_data_dir(&d.path().join("dados")).unwrap_err();
        assert_eq!(e.code(), "invalid_home");
        assert!(validate_data_dir(Path::new("relativa")).is_err());
        let f = d.path().join("arquivo.txt");
        std::fs::write(&f, "x").unwrap();
        assert!(validate_data_dir(&f).is_err());
    }
}
