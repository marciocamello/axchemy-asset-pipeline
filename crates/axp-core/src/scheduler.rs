//! Onde as tarefas ficam (D-028).
//!
//! - `Windows`: Agendador de Tarefas do Windows, pasta `\AxChemy\`, por `schtasks.exe`. Padrão no
//!   app instalado.
//! - `Folder`: `<pasta de dados>\scheduler\AxChemy\<id>.xml`. Padrão com `AXP_HOME`, pasta
//!   explícita e desenvolvimento: testes e desenvolvimento nunca registram nada no Windows
//!   (D-028, D-034).
//!
//! O nome da tarefa é sempre `\AxChemy\` + id validado (`schedule::validate_id`).

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;

use crate::error::{Error, Result};
use crate::home::Home;
use crate::schedule::{self, utf16_bytes};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scheduler {
    Windows { program: PathBuf, tmp: PathBuf },
    Folder(PathBuf),
}

#[derive(Debug, Clone, Serialize)]
pub struct SchedulerInfo {
    /// `windows` ou `folder`.
    pub kind: &'static str,
    pub label: String,
    /// Pasta das tarefas (`\AxChemy\` no Windows).
    pub location: String,
}

impl Scheduler {
    /// Agendador padrão para a pasta de dados (sem ajuste do usuário).
    pub fn for_home(home: &Home) -> Self {
        Self::for_mode(crate::settings::default_scheduler_mode(home), home)
    }

    pub fn for_mode(mode: crate::settings::SchedulerMode, home: &Home) -> Self {
        match mode {
            crate::settings::SchedulerMode::Windows if cfg!(windows) => Scheduler::Windows {
                program: PathBuf::from("schtasks.exe"),
                tmp: home.root().join("tmp"),
            },
            _ => Scheduler::Folder(home.root().join("scheduler")),
        }
    }

    pub fn info(&self) -> SchedulerInfo {
        match self {
            Scheduler::Windows { .. } => SchedulerInfo {
                kind: "windows",
                label: "Windows Task Scheduler".into(),
                location: schedule::TASK_FOLDER.into(),
            },
            Scheduler::Folder(dir) => SchedulerInfo {
                kind: "folder",
                label: "Tasks folder (nothing goes to the Windows Task Scheduler)".into(),
                location: dir.join("AxChemy").display().to_string(),
            },
        }
    }

    fn file(dir: &Path, id: &str) -> PathBuf {
        dir.join("AxChemy").join(format!("{id}.xml"))
    }

    /// Cria ou substitui a tarefa `\AxChemy\<id>`.
    pub fn register(&self, id: &str, xml: &str) -> Result<()> {
        schedule::validate_id(id)?;
        let bytes = utf16_bytes(xml);
        match self {
            Scheduler::Folder(dir) => {
                let f = Self::file(dir, id);
                if let Some(p) = f.parent() {
                    std::fs::create_dir_all(p).map_err(|e| Error::io(p, e))?;
                }
                std::fs::write(&f, bytes).map_err(|e| Error::io(&f, e))
            }
            Scheduler::Windows { program, tmp } => {
                std::fs::create_dir_all(tmp).map_err(|e| Error::io(tmp, e))?;
                // XML temporário do próprio app; apagado logo depois (AGENTS.md).
                let f = tmp.join(format!("schedule-{id}.xml"));
                std::fs::write(&f, bytes).map_err(|e| Error::io(&f, e))?;
                let r = run(program, &schedule::schtasks_create(id, &f));
                let _ = std::fs::remove_file(&f);
                r.map(|_| ())
            }
        }
    }

    /// Tira a tarefa `\AxChemy\<id>`. Se ela já não existe, não é erro.
    pub fn unregister(&self, id: &str) -> Result<()> {
        schedule::validate_id(id)?;
        match self {
            Scheduler::Folder(dir) => {
                let f = Self::file(dir, id);
                match std::fs::remove_file(&f) {
                    Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(Error::io(&f, e)),
                    _ => Ok(()),
                }
            }
            Scheduler::Windows { program, .. } => {
                if !self.exists(id)? {
                    return Ok(());
                }
                run(program, &schedule::schtasks_delete(id)).map(|_| ())
            }
        }
    }

    pub fn exists(&self, id: &str) -> Result<bool> {
        schedule::validate_id(id)?;
        match self {
            Scheduler::Folder(dir) => Ok(Self::file(dir, id).is_file()),
            Scheduler::Windows { program, .. } => {
                Ok(run(program, &schedule::schtasks_query(id)).is_ok())
            }
        }
    }

    /// XML registrado (só o agendador de pasta; usado nos testes e na tela de desenvolvimento).
    pub fn read_folder_xml(&self, id: &str) -> Option<String> {
        let Scheduler::Folder(dir) = self else {
            return None;
        };
        let bytes = std::fs::read(Self::file(dir, id)).ok()?;
        let units: Vec<u16> = bytes
            .get(2..)?
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        String::from_utf16(&units).ok()
    }
}

fn run(program: &Path, args: &[String]) -> Result<String> {
    let mut cmd = Command::new(program);
    cmd.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd
        .output()
        .map_err(|e| Error::Scheduler(format!("could not run {}: {e}", program.display())))?;
    let text = |b: &[u8]| String::from_utf8_lossy(b).trim().to_string();
    if out.status.success() {
        Ok(text(&out.stdout))
    } else {
        let msg = [text(&out.stderr), text(&out.stdout)]
            .into_iter()
            .find(|s| !s.is_empty())
            .unwrap_or_else(|| format!("exited with {}", out.status));
        Err(Error::Scheduler(msg))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::temp_home;

    #[test]
    fn pasta_de_teste_nunca_usa_o_agendador_do_windows() {
        let (_d, home) = temp_home();
        let s = Scheduler::for_home(&home);
        assert!(matches!(s, Scheduler::Folder(_)));
        assert_eq!(s.info().kind, "folder");
        let dev = Home::resolve(None, Some(home.root().to_path_buf()), true).unwrap();
        assert!(matches!(Scheduler::for_home(&dev), Scheduler::Folder(_)));
        let env = Home::resolve(Some(home.root().into()), None, false).unwrap();
        assert!(matches!(Scheduler::for_home(&env), Scheduler::Folder(_)));
    }

    #[test]
    fn registra_le_e_tira_da_pasta() {
        let (_d, home) = temp_home();
        let s = Scheduler::for_home(&home);
        assert!(!s.exists("bk-x").unwrap());
        s.register("bk-x", "<Task>é</Task>").unwrap();
        assert!(s.exists("bk-x").unwrap());
        assert_eq!(s.read_folder_xml("bk-x").unwrap(), "<Task>é</Task>");
        s.unregister("bk-x").unwrap();
        assert!(!s.exists("bk-x").unwrap());
        s.unregister("bk-x").unwrap();
        // Nome fora do padrão nunca vira caminho nem nome de tarefa.
        assert!(s.register(r"..\..\x", "<Task/>").is_err());
        assert!(s.unregister(r"\Microsoft\Windows\x").is_err());
    }
}
