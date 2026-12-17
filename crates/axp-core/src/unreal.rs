//! Leitura do `.uproject` de uma pasta de projeto Unreal. Só lê; nunca escreve.

use std::path::Path;

use serde::Serialize;

use crate::config::strip_bom;
use crate::error::{Error, Result};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UprojectInfo {
    /// Nome do arquivo, ex.: `MeuJogo.uproject`.
    pub file_name: String,
    /// Nome do projeto (o nome do arquivo sem extensão).
    pub name: String,
    /// `EngineAssociation` do arquivo, ex.: `5.4` ou um GUID de build local.
    pub engine: Option<String>,
}

pub fn inspect(dir: &Path) -> Result<UprojectInfo> {
    if !dir.is_dir() {
        return Err(Error::NotAFolder(dir.to_path_buf()));
    }
    let mut found: Vec<String> = std::fs::read_dir(dir)
        .map_err(|e| Error::io(dir, e))?
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().map(|t| t.is_file()).unwrap_or(false))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.to_ascii_lowercase().ends_with(".uproject"))
        .collect();
    found.sort();

    let file_name = match found.len() {
        0 => return Err(Error::NoUproject(dir.to_path_buf())),
        1 => found.remove(0),
        _ => {
            return Err(Error::ManyUprojects {
                path: dir.to_path_buf(),
                files: found.join(", "),
            });
        }
    };

    let path = dir.join(&file_name);
    let bytes = std::fs::read(&path).map_err(|e| Error::io(&path, e))?;
    let json: serde_json::Value = serde_json::from_slice(strip_bom(&bytes))
        .map_err(|source| Error::UprojectParse { path, source })?;
    let engine = json
        .get("EngineAssociation")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from);

    let name = file_name[..file_name.len() - ".uproject".len()].to_string();
    Ok(UprojectInfo {
        file_name,
        name,
        engine,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{fake_unreal_project, temp_dir};

    #[test]
    fn le_nome_e_engine() {
        let d = temp_dir();
        let p = fake_unreal_project(d.path(), "Jogo", Some("5.4"));
        let info = inspect(&p).unwrap();
        assert_eq!(info.name, "Jogo");
        assert_eq!(info.file_name, "Jogo.uproject");
        assert_eq!(info.engine.as_deref(), Some("5.4"));
    }

    #[test]
    fn engine_ausente_vira_none() {
        let d = temp_dir();
        let p = fake_unreal_project(d.path(), "Jogo", None);
        assert_eq!(inspect(&p).unwrap().engine, None);
    }

    #[test]
    fn sem_uproject_e_erro() {
        let d = temp_dir();
        assert_eq!(inspect(d.path()).unwrap_err().code(), "no_uproject");
    }

    #[test]
    fn pasta_inexistente_e_erro() {
        let d = temp_dir();
        assert_eq!(
            inspect(&d.path().join("nao-existe")).unwrap_err().code(),
            "not_a_folder"
        );
    }

    #[test]
    fn dois_uprojects_e_erro() {
        let d = temp_dir();
        let p = fake_unreal_project(d.path(), "A", None);
        std::fs::write(p.join("B.uproject"), "{}").unwrap();
        assert_eq!(inspect(&p).unwrap_err().code(), "many_uprojects");
    }
}
