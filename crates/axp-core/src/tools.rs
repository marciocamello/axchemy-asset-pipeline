//! Ferramentas externas que o app usa e como instalá-las (spec 008).

use serde::Serialize;

use crate::service::{Workspace, blocking};

#[derive(Debug, Clone, Serialize)]
pub struct Tool {
    /// `git`, `git-lfs`, `rclone`, `restic`.
    pub id: &'static str,
    pub label: &'static str,
    /// Para que o app usa.
    pub purpose: &'static str,
    /// Versão encontrada; `None` = não encontrada.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Comando de instalação no Windows.
    pub install: &'static str,
    /// Página oficial.
    pub url: &'static str,
    /// Sem ela, o que deixa de funcionar.
    pub needed_for: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct ToolsInfo {
    pub tools: Vec<Tool>,
    pub missing: usize,
}

impl Workspace {
    /// Versões de git, git-lfs, rclone e restic. Só lê (`--version`).
    pub async fn tools(&self) -> ToolsInfo {
        let git = self.git.clone();
        let cwd = self.home.root().to_path_buf();
        let (git_v, lfs_v) = blocking(move || {
            // Um diretório que existe evita o git procurar repositório a partir do processo.
            let dir = if cwd.is_dir() {
                cwd
            } else {
                std::env::temp_dir()
            };
            let g = git.ok(Some(&dir), &["--version"]).ok();
            let l = git.ok(Some(&dir), &["lfs", "version"]).ok();
            Ok((g, l))
        })
        .await
        .unwrap_or((None, None));
        let first_line = |s: Option<String>| {
            s.and_then(|v| v.lines().next().map(|l| l.trim().to_string()))
                .filter(|v| !v.is_empty())
        };
        let rclone = self.rclone_info().await.version;
        let restic = self.backup_info().await.restic;
        let tools = vec![
            Tool {
                id: "git",
                label: "Git",
                purpose: "version control for the code",
                version: first_line(git_v),
                install: "winget install --id Git.Git -e",
                url: "https://git-scm.com/download/win",
                needed_for: "projects, LFS backends and migration",
            },
            Tool {
                id: "git-lfs",
                label: "Git LFS",
                purpose: "large files (assets) outside Git",
                version: first_line(lfs_v),
                install: "winget install --id GitHub.GitLFS -e",
                url: "https://git-lfs.com",
                needed_for: "LFS backends, connection test and migration",
            },
            Tool {
                id: "rclone",
                label: "rclone",
                purpose: "transport to Drive, SFTP, S3 and folders",
                version: first_line(rclone),
                install: "winget install --id Rclone.Rclone -e",
                url: "https://rclone.org/downloads/",
                needed_for: "remotes, copies and backups",
            },
            Tool {
                id: "restic",
                label: "restic",
                purpose: "encrypted backups with history",
                version: first_line(restic),
                install: "winget install --id restic.restic -e",
                url: "https://restic.net",
                needed_for: "layer 2 and 3 backups",
            },
        ];
        let missing = tools.iter().filter(|t| t.version.is_none()).count();
        ToolsInfo { tools, missing }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{TestGit, temp_dir};

    #[tokio::test]
    async fn lista_as_quatro_ferramentas_com_instalacao() {
        let d = temp_dir();
        let tg = TestGit::new(d.path());
        let rclone = crate::rclone::RcloneRunner::system(Some(d.path().join("rclone.conf")))
            .with_program(d.path().join("nao-existe-rclone.exe"));
        let ws = Workspace::with_git(crate::Home::at(d.path().join("home")), tg.runner)
            .with_rclone(rclone);
        let info = ws.tools().await;
        let ids: Vec<_> = info.tools.iter().map(|t| t.id).collect();
        assert_eq!(ids, ["git", "git-lfs", "rclone", "restic"]);
        assert!(
            info.tools
                .iter()
                .all(|t| t.install.starts_with("winget install"))
        );
        // rclone falso (inexistente): conta como faltando.
        let rc = info.tools.iter().find(|t| t.id == "rclone").unwrap();
        assert!(rc.version.is_none());
        assert!(info.missing >= 1);
        // O git dos testes existe.
        assert!(
            info.tools[0]
                .version
                .as_deref()
                .unwrap()
                .starts_with("git version")
        );
    }
}
