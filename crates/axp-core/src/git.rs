//! Execução de `git` e `git lfs` como processos (constituição, princípio III).
//!
//! O `GitRunner` guarda variáveis de ambiente extras: em produção só `GIT_TERMINAL_PROMPT=0`
//! (nada de prompt preso num terminal invisível); nos testes, também a config do Git isolada
//! (`GIT_CONFIG_GLOBAL`, `GIT_CONFIG_NOSYSTEM`, `HOME`), para nunca ler a config real da máquina.

use std::ffi::OsString;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::error::{Error, Result};

#[derive(Debug, Clone)]
pub struct GitRunner {
    program: OsString,
    env: Vec<(OsString, OsString)>,
}

/// Saída de um comando git que terminou (com sucesso ou não).
#[derive(Debug, Clone)]
pub struct GitOutput {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

impl Default for GitRunner {
    fn default() -> Self {
        Self::system()
    }
}

impl GitRunner {
    /// `git` do PATH, sem prompt de terminal.
    pub fn system() -> Self {
        GitRunner {
            program: "git".into(),
            env: vec![("GIT_TERMINAL_PROMPT".into(), "0".into())],
        }
    }

    /// Acrescenta uma variável de ambiente a todo processo git.
    pub fn with_env(mut self, key: impl Into<OsString>, value: impl Into<OsString>) -> Self {
        self.env.push((key.into(), value.into()));
        self
    }

    fn command(&self, cwd: Option<&Path>, args: &[&str]) -> Command {
        let mut cmd = Command::new(&self.program);
        cmd.args(args);
        if let Some(dir) = cwd {
            cmd.current_dir(dir);
        }
        for (k, v) in &self.env {
            cmd.env(k, v);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        cmd
    }

    /// Roda e devolve a saída, mesmo se o git terminar com erro.
    pub fn run(&self, cwd: Option<&Path>, args: &[&str]) -> Result<GitOutput> {
        self.run_with_input(cwd, args, None)
    }

    /// Roda com `stdin` (usado pelo `git lfs smudge` do teste de conexão).
    pub fn run_with_input(
        &self,
        cwd: Option<&Path>,
        args: &[&str],
        input: Option<&[u8]>,
    ) -> Result<GitOutput> {
        let op = crate::progress::current();
        if let Some(op) = &op {
            op.command("git", args, cwd);
        }
        let started = std::time::Instant::now();
        let mut cmd = self.command(cwd, args);
        if op.as_ref().is_some_and(|o| o.debug()) {
            cmd.env("GIT_TRACE", "1");
        }
        cmd.stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

        let mut child = cmd.spawn().map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                Error::GitMissing
            } else {
                Error::io("git", e)
            }
        })?;
        if let (Some(data), Some(mut stdin)) = (input, child.stdin.take()) {
            // Se o git fechar a entrada antes, o erro aparece no stderr dele.
            let _ = stdin.write_all(data);
        }
        let out = child.wait_with_output().map_err(|e| Error::io("git", e))?;
        let out = GitOutput {
            success: out.status.success(),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        };
        if let Some(op) = &op {
            op.command_done(
                "git",
                out.success,
                &out.stdout,
                &out.stderr,
                started.elapsed().as_secs_f64(),
            );
        }
        Ok(out)
    }

    /// Roda e exige sucesso; devolve o stdout.
    pub fn ok(&self, cwd: Option<&Path>, args: &[&str]) -> Result<String> {
        let out = self.run(cwd, args)?;
        if out.success {
            Ok(out.stdout)
        } else {
            Err(Error::Git {
                command: describe(args),
                message: last_lines(&out.stderr),
            })
        }
    }

    /// Versões do git e do git-lfs (`git version 2.54.0...`, `git-lfs/3.7.1 ...`).
    /// `cwd` evita que o git procure repositório a partir do diretório do processo.
    pub fn versions(&self, cwd: &Path) -> Result<(String, String)> {
        let git = self.ok(Some(cwd), &["--version"])?.trim().to_string();
        let lfs = self.ok(Some(cwd), &["lfs", "version"])?.trim().to_string();
        Ok((git, lfs))
    }
}

/// `git lfs fetch --all ...`, para mensagens de erro.
pub(crate) fn describe(args: &[&str]) -> String {
    let shown: Vec<&str> = args
        .iter()
        .copied()
        .filter(|a| !a.starts_with("lfs.url=") && !a.starts_with("-c"))
        .collect();
    format!("git {}", shown.join(" "))
}

/// Últimas linhas relevantes do stderr do git (sem as dicas de log do git-lfs).
pub(crate) fn last_lines(stderr: &str) -> String {
    let lines: Vec<&str> = stderr
        .lines()
        .map(str::trim)
        .filter(|l| {
            !l.is_empty()
                && !l.starts_with("Errors logged to")
                && !l.starts_with("Use `git lfs logs")
        })
        .collect();
    let start = lines.len().saturating_sub(4);
    let text = lines[start..].join("\n");
    if text.is_empty() {
        "git exited with an error and no message".into()
    } else {
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{TestGit, temp_dir};

    #[test]
    fn git_e_git_lfs_respondem() {
        let d = temp_dir();
        let tg = TestGit::new(d.path());
        let (git, lfs) = tg.runner.versions(d.path()).unwrap();
        assert!(git.starts_with("git version"), "{git}");
        assert!(lfs.starts_with("git-lfs/"), "{lfs}");
    }

    #[test]
    fn config_do_git_fica_isolada() {
        let d = temp_dir();
        let tg = TestGit::new(d.path());
        let out = tg
            .runner
            .ok(
                Some(d.path()),
                &["config", "--show-origin", "--get", "user.name"],
            )
            .unwrap();
        // Vem do gitconfig temporário, não do ~/.gitconfig da máquina.
        assert!(out.contains("axp-test"), "{out}");
        assert!(out.contains("test-tmp"), "{out}");
    }

    #[test]
    fn erro_do_git_vira_error_git() {
        let d = temp_dir();
        let tg = TestGit::new(d.path());
        let err = tg
            .runner
            .ok(Some(d.path()), &["rev-parse", "--verify", "nada"])
            .unwrap_err();
        assert_eq!(err.code(), "git");
    }

    #[test]
    fn programa_ausente_vira_git_missing() {
        let r = GitRunner {
            program: "git-que-nao-existe-axp".into(),
            env: vec![],
        };
        assert_eq!(
            r.run(None, &["--version"]).unwrap_err().code(),
            "git_missing"
        );
    }

    #[test]
    fn describe_esconde_opcoes_c() {
        assert_eq!(
            describe(&["-c", "lfs.url=file:///x", "lfs", "push", "--all"]),
            "git lfs push --all"
        );
    }
}
