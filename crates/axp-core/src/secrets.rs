//! Cofre de senhas (D-025).
//!
//! - Gerenciador de Credenciais do Windows, credencial genérica com alvo `axp/<chave>`: padrão
//!   para a pasta de dados do usuário (escolhida ou `%APPDATA%\AxChemy`).
//! - `<pasta de dados>\secrets.json`: se o usuário escolher, e sempre com `AXP_HOME` ou pasta
//!   explícita (testes). Nenhum teste toca o cofre real do Windows (D-025, D-034).
//!
//! Senhas nunca vão para logs, mensagens de erro ou histórico.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::error::{Error, Result};
use crate::home::Home;
use crate::settings::{SecretMode, default_secret_mode};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecretStore {
    /// Gerenciador de Credenciais do Windows.
    Windows,
    /// Arquivo JSON (desenvolvimento e testes).
    File(PathBuf),
}

/// Onde as senhas estão, para mostrar na tela.
#[derive(Debug, Clone, Serialize)]
pub struct SecretStoreInfo {
    /// `windows` ou `file`.
    pub kind: &'static str,
    pub label: String,
}

const PREFIX: &str = "axp/";

impl SecretStore {
    /// Cofre padrão para a pasta de dados (sem ajuste do usuário).
    pub fn for_home(home: &Home) -> Self {
        Self::for_mode(default_secret_mode(home), home)
    }

    pub fn for_mode(mode: SecretMode, home: &Home) -> Self {
        match mode {
            SecretMode::Windows if cfg!(windows) => SecretStore::Windows,
            _ => SecretStore::File(home.root().join("secrets.json")),
        }
    }

    pub fn info(&self) -> SecretStoreInfo {
        match self {
            SecretStore::Windows => SecretStoreInfo {
                kind: "windows",
                label: "Windows Credential Manager".into(),
            },
            SecretStore::File(p) => SecretStoreInfo {
                kind: "file",
                label: format!("{} (file in the data folder)", p.display()),
            },
        }
    }

    pub fn get(&self, key: &str) -> Result<Option<String>> {
        match self {
            SecretStore::Windows => win::read(&format!("{PREFIX}{key}")),
            SecretStore::File(p) => Ok(read_file(p)?.remove(key)),
        }
    }

    pub fn set(&self, key: &str, value: &str) -> Result<()> {
        if value.is_empty() {
            return Err(Error::Secret("empty password".into()));
        }
        match self {
            SecretStore::Windows => win::write(&format!("{PREFIX}{key}"), value),
            SecretStore::File(p) => {
                let mut all = read_file(p)?;
                all.insert(key.to_string(), value.to_string());
                write_file(p, &all)
            }
        }
    }

    /// Tira a senha do cofre (só a do próprio app).
    pub fn remove(&self, key: &str) -> Result<()> {
        match self {
            SecretStore::Windows => win::delete(&format!("{PREFIX}{key}")),
            SecretStore::File(p) => {
                let mut all = read_file(p)?;
                if all.remove(key).is_some() {
                    write_file(p, &all)?;
                }
                Ok(())
            }
        }
    }
}

fn read_file(p: &Path) -> Result<BTreeMap<String, String>> {
    match std::fs::read_to_string(p) {
        Ok(text) => serde_json::from_str(&text)
            .map_err(|e| Error::Secret(format!("{} is invalid: {e}", p.display()))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(e) => Err(Error::io(p, e)),
    }
}

fn write_file(p: &Path, all: &BTreeMap<String, String>) -> Result<()> {
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir).map_err(|e| Error::io(dir, e))?;
    }
    let text = serde_json::to_string_pretty(all).expect("serialize secrets");
    std::fs::write(p, text + "\n").map_err(|e| Error::io(p, e))
}

#[cfg(windows)]
mod win {
    use windows_sys::Win32::Foundation::{ERROR_NOT_FOUND, GetLastError};
    use windows_sys::Win32::Security::Credentials::{
        CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredDeleteW, CredFree,
        CredReadW, CredWriteW,
    };

    use crate::error::{Error, Result};

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub fn read(target: &str) -> Result<Option<String>> {
        let t = wide(target);
        let mut p: *mut CREDENTIALW = std::ptr::null_mut();
        // SAFETY: `t` é UTF-16 terminado em zero; `p` recebe um bloco que liberamos com CredFree.
        let ok = unsafe { CredReadW(t.as_ptr(), CRED_TYPE_GENERIC, 0, &mut p) };
        if ok == 0 {
            // SAFETY: leitura do último erro da thread.
            let err = unsafe { GetLastError() };
            if err == ERROR_NOT_FOUND {
                return Ok(None);
            }
            return Err(Error::Secret(format!("CredReadW failed (error {err})")));
        }
        // SAFETY: `p` é válido até CredFree; o blob tem `CredentialBlobSize` bytes.
        let value = unsafe {
            let c = &*p;
            let bytes = std::slice::from_raw_parts(c.CredentialBlob, c.CredentialBlobSize as usize);
            let v = String::from_utf8(bytes.to_vec());
            CredFree(p as *const _);
            v
        };
        value
            .map(Some)
            .map_err(|_| Error::Secret("credential is not UTF-8".into()))
    }

    pub fn write(target: &str, value: &str) -> Result<()> {
        let mut t = wide(target);
        let mut user = wide("axchemy");
        let mut blob = value.as_bytes().to_vec();
        let cred = CREDENTIALW {
            Flags: 0,
            Type: CRED_TYPE_GENERIC,
            TargetName: t.as_mut_ptr(),
            Comment: std::ptr::null_mut(),
            LastWritten: unsafe { std::mem::zeroed() },
            CredentialBlobSize: blob.len() as u32,
            CredentialBlob: blob.as_mut_ptr(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            AttributeCount: 0,
            Attributes: std::ptr::null_mut(),
            TargetAlias: std::ptr::null_mut(),
            UserName: user.as_mut_ptr(),
        };
        // SAFETY: todos os ponteiros apontam para buffers vivos até o fim da chamada.
        let ok = unsafe { CredWriteW(&cred, 0) };
        if ok == 0 {
            // SAFETY: leitura do último erro da thread.
            let err = unsafe { GetLastError() };
            return Err(Error::Secret(format!("CredWriteW failed (error {err})")));
        }
        Ok(())
    }

    pub fn delete(target: &str) -> Result<()> {
        let t = wide(target);
        // SAFETY: `t` é UTF-16 terminado em zero.
        let ok = unsafe { CredDeleteW(t.as_ptr(), CRED_TYPE_GENERIC, 0) };
        if ok == 0 {
            // SAFETY: leitura do último erro da thread.
            let err = unsafe { GetLastError() };
            if err != ERROR_NOT_FOUND {
                return Err(Error::Secret(format!("CredDeleteW failed (error {err})")));
            }
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod win {
    use crate::error::{Error, Result};

    pub fn read(_: &str) -> Result<Option<String>> {
        Err(Error::Secret(
            "the system vault is only available on Windows".into(),
        ))
    }
    pub fn write(_: &str, _: &str) -> Result<()> {
        Err(Error::Secret(
            "the system vault is only available on Windows".into(),
        ))
    }
    pub fn delete(_: &str) -> Result<()> {
        Err(Error::Secret(
            "the system vault is only available on Windows".into(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::temp_dir;

    #[test]
    fn pasta_de_teste_nunca_usa_o_cofre_do_windows() {
        let d = temp_dir();
        let s = SecretStore::for_home(&Home::at(d.path()));
        assert_eq!(s, SecretStore::File(d.path().join("secrets.json")));
        assert_eq!(s.info().kind, "file");
    }

    #[test]
    fn grava_le_e_tira_do_arquivo() {
        let d = temp_dir();
        let s = SecretStore::for_home(&Home::at(d.path()));
        assert_eq!(s.get("restic/a").unwrap(), None);
        s.set("restic/a", "senha 1").unwrap();
        s.set("restic/b", "senha 2").unwrap();
        assert_eq!(s.get("restic/a").unwrap().as_deref(), Some("senha 1"));
        s.remove("restic/a").unwrap();
        assert_eq!(s.get("restic/a").unwrap(), None);
        assert_eq!(s.get("restic/b").unwrap().as_deref(), Some("senha 2"));
        assert!(s.set("restic/c", "").is_err());
    }
}
