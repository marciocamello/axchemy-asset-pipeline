//! Arquivo de localização: lembra a pasta de dados escolhida pelo usuário (D-033).
//!
//! Conteúdo: `{"data_dir": "<pasta>"}`. O caminho do arquivo é decidido por quem chama:
//! `AXP_LOCATION_FILE`, ou `default_file` (ao lado do executável em desenvolvimento, ou
//! `%APPDATA%\AxChemy\location.json` no app instalado).

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::home::{APP_DIR, validate_data_dir};

pub const DEV_FILE: &str = "axp-location.json";
pub const FILE: &str = "location.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Location {
    data_dir: PathBuf,
}

/// Arquivo de localização padrão. `None` se não for possível determinar.
pub fn default_file(dev: bool) -> Option<PathBuf> {
    if dev {
        std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(|d| d.join(DEV_FILE)))
    } else {
        dirs::config_dir().map(|d| d.join(APP_DIR).join(FILE))
    }
}

/// Pasta escolhida, se o arquivo existir e for válido.
pub fn read(file: &Path) -> Result<Option<PathBuf>> {
    let text = match std::fs::read(file) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(Error::io(file, e)),
    };
    let loc: Location = serde_json::from_slice(crate::config::strip_bom(&text))
        .map_err(|e| Error::InvalidHome(format!("{} inválido: {e}", file.display())))?;
    Ok(Some(loc.data_dir).filter(|d| !d.as_os_str().is_empty()))
}

/// Confere a pasta e grava a escolha. Devolve a pasta normalizada.
pub fn write(file: &Path, data_dir: &Path) -> Result<PathBuf> {
    let dir = validate_data_dir(data_dir)?;
    write_raw(file, &dir)?;
    Ok(dir)
}

fn write_raw(file: &Path, dir: &Path) -> Result<()> {
    if let Some(p) = file.parent() {
        std::fs::create_dir_all(p).map_err(|e| Error::io(p, e))?;
    }
    let text = serde_json::to_string_pretty(&Location {
        data_dir: dir.to_path_buf(),
    })
    .expect("serializar localização");
    std::fs::write(file, text + "\n").map_err(|e| Error::io(file, e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ausente_e_none() {
        let d = crate::testutil::temp_dir();
        assert_eq!(read(&d.path().join("nada.json")).unwrap(), None);
    }

    #[test]
    fn recusa_pasta_dentro_da_target() {
        let d = crate::testutil::temp_dir();
        let file = d.path().join(FILE);
        assert_eq!(
            write(&file, &d.path().join("dados")).unwrap_err().code(),
            "invalid_home"
        );
        assert!(!file.exists());
    }

    #[test]
    fn grava_e_le_de_volta() {
        let d = crate::testutil::temp_dir();
        let file = d.path().join("sub").join(FILE);
        write_raw(&file, Path::new("C:/Dados AxChemy")).unwrap();
        assert_eq!(
            read(&file).unwrap(),
            Some(PathBuf::from("C:/Dados AxChemy"))
        );
    }

    #[test]
    fn le_o_que_foi_gravado_a_mao() {
        let d = crate::testutil::temp_dir();
        let file = d.path().join(FILE);
        std::fs::write(&file, "{\"data_dir\": \"C:/dados\"}").unwrap();
        assert_eq!(read(&file).unwrap(), Some(PathBuf::from("C:/dados")));
        std::fs::write(&file, "lixo").unwrap();
        assert_eq!(read(&file).unwrap_err().code(), "invalid_home");
    }
}
