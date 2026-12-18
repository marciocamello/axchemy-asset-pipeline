//! Projetos registrados. Funções puras sobre `Config`; quem grava é o `service`.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::config::Config;
use crate::error::{Error, Result};
use crate::unreal;

pub const DEFAULT_BRANCH: &str = "main";

/// Kind of project (B-011, D-049). `generic` is any folder at the root of a Git repository;
/// `unreal` also reads the `.uproject` (name and engine).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProjectKind {
    #[default]
    Generic,
    Unreal,
}

impl ProjectKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ProjectKind::Generic => "generic",
            ProjectKind::Unreal => "unreal",
        }
    }
}

impl std::str::FromStr for ProjectKind {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "generic" => Ok(ProjectKind::Generic),
            "unreal" => Ok(ProjectKind::Unreal),
            other => Err(format!(
                "unknown project kind '{other}' (use generic or unreal)"
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    /// Kind of project; configs up to v8 only had Unreal projects (`config::load` converts).
    #[serde(default)]
    pub kind: ProjectKind,
    /// Project folder (absolute path).
    pub path: PathBuf,
    /// `.uproject` file inside the folder (Unreal projects only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uproject: Option<String>,
    /// `EngineAssociation` lido do `.uproject`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engine: Option<String>,
    pub code: CodeRepo,
    /// Quando foi registrado (UTC, RFC 3339).
    pub created_at: String,
    /// Backend LFS aplicado (spec 003). `None` até aplicar um.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lfs: Option<LfsBinding>,
}

/// Vínculo projeto → backend LFS. O `.lfsconfig` na pasta do projeto é o que o git usa;
/// este vínculo é o que o app aplicou por último.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LfsBinding {
    pub backend: String,
    /// Repositório deste projeto num backend compartilhado (`<store>/<repo>.git`, D-040).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
}

/// Onde fica o código: qualquer remoto Git (GitHub, GitLab, Forgejo/Gitea, Azure DevOps,
/// Bitbucket, servidor próprio, pasta). Ver D-036.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CodeRepo {
    /// URL do remoto (`https://`, `ssh://`, `git@host:caminho.git`, `file://`), se já houver.
    /// Configs até a v6 gravavam `repo` como `dono/nome`; `config::load` converte.
    #[serde(default, alias = "repo", skip_serializing_if = "Option::is_none")]
    pub remote: Option<String>,
    pub branch: String,
}

/// Dados de entrada para registrar um projeto (CLI e app).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewProject {
    pub id: String,
    pub path: PathBuf,
    #[serde(default)]
    pub name: Option<String>,
    /// URL do remoto Git (aceita também o nome antigo `repo`).
    #[serde(default, alias = "repo")]
    pub remote: Option<String>,
    #[serde(default)]
    pub branch: Option<String>,
    /// Kind of project; `None` detects it (a `.uproject` in the folder makes it Unreal).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<ProjectKind>,
}

/// What the folder is, before registering it. Only reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detected {
    pub kind: ProjectKind,
    /// Display name: the `.uproject` name or the folder name.
    pub name: String,
    pub uproject: Option<unreal::UprojectInfo>,
}

/// The folder is the root of a Git repository (`.git` folder, or `.git` file of a worktree).
pub fn has_git(dir: &Path) -> bool {
    dir.join(".git").exists()
}

/// Detects (or checks the requested) kind of the folder.
///
/// - `unreal`: needs exactly one `.uproject`;
/// - `generic`: needs the folder to be the root of a Git repository;
/// - `None`: Unreal when there is a `.uproject`, otherwise generic.
pub fn detect(dir: &Path, wanted: Option<ProjectKind>) -> Result<Detected> {
    if !dir.is_dir() {
        return Err(Error::NotAFolder(dir.to_path_buf()));
    }
    let unreal = || {
        unreal::inspect(dir).map(|info| Detected {
            kind: ProjectKind::Unreal,
            name: info.name.clone(),
            uproject: Some(info),
        })
    };
    let generic = || {
        if !has_git(dir) {
            return Err(Error::NotAGitRepo(dir.to_path_buf()));
        }
        Ok(Detected {
            kind: ProjectKind::Generic,
            name: folder_name(dir),
            uproject: None,
        })
    };
    match wanted {
        Some(ProjectKind::Unreal) => unreal(),
        Some(ProjectKind::Generic) => generic(),
        None => match unreal() {
            Err(Error::NoUproject(_)) => generic(),
            other => other,
        },
    }
}

fn folder_name(dir: &Path) -> String {
    dir.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "project".to_string())
}

pub fn validate_id(id: &str) -> Result<()> {
    let ok = (1..=40).contains(&id.len())
        && id.starts_with(|c: char| c.is_ascii_lowercase())
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !id.ends_with('-');
    if ok {
        Ok(())
    } else {
        Err(Error::InvalidId(id.to_string()))
    }
}

/// `dono/nome` sozinho: o formato antigo (só GitHub) das configs até a v6.
fn is_legacy_owner_name(s: &str) -> bool {
    let part = |p: &str| {
        !p.is_empty()
            && p.len() <= 100
            && p.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    matches!(s.split_once('/'), Some((o, n)) if part(o) && part(n))
}

/// Converte o formato antigo `dono/nome` para a URL do GitHub; o resto fica igual (D-036).
pub fn migrate_legacy_remote(s: &str) -> String {
    if is_legacy_owner_name(s) {
        format!("https://github.com/{}.git", s.trim_end_matches(".git"))
    } else {
        s.to_string()
    }
}

const SCHEMES: &[&str] = &["https://", "http://", "ssh://", "git://", "file://"];

/// Confere a URL do remoto Git. Qualquer provedor: o que o `git clone` aceita.
///
/// - `https://`, `http://`, `ssh://`, `git://`, `file://` com algo depois;
/// - `usuario@host:caminho` (forma curta do SSH);
/// - caminho absoluto de um repositório numa pasta.
///
/// Senha ou token dentro da URL é recusado: credenciais ficam no gerenciador do Git.
pub fn validate_remote(url: &str) -> Result<()> {
    let bad = |why: &str| Err(Error::InvalidRepo(format!("{url}: {why}")));
    let u = url.trim();
    if u.is_empty() || u.len() > 500 {
        return bad("enter the URL of the Git remote");
    }
    if u.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return bad("the URL cannot have spaces");
    }
    let lower = u.to_ascii_lowercase();
    if let Some(scheme) = SCHEMES.iter().find(|s| lower.starts_with(**s)) {
        let rest = &u[scheme.len()..];
        if rest.is_empty() || rest.starts_with('/') && *scheme != "file://" {
            return bad("the server is missing after ://");
        }
        let authority = rest.split('/').next().unwrap_or("");
        if let Some((userinfo, _)) = authority.rsplit_once('@')
            && userinfo.contains(':')
        {
            return bad(
                "do not put a password or token in the URL; Git asks for it and keeps it in the credential manager",
            );
        }
        return Ok(());
    }
    if lower.contains("://") {
        return bad("use https://, ssh://, git:// or file://");
    }
    if Path::new(u).is_absolute() || u.starts_with("\\\\") {
        return Ok(());
    }
    // Forma curta do SSH: [usuario@]host:caminho (não confundir com C:\...).
    if let Some((host, path)) = u.split_once(':') {
        let host_name = host.rsplit('@').next().unwrap_or(host);
        if host_name.len() > 1
            && !host_name.contains('/')
            && !host_name.contains('\\')
            && !path.is_empty()
        {
            return Ok(());
        }
    }
    bad(
        "examples: https://server/owner/game.git, git@server:owner/game.git, ssh://git@server/owner/game.git",
    )
}

/// Servidor do remoto, para mostrar ("github.com", "pasta local").
pub fn remote_host(url: &str) -> String {
    let u = url.trim();
    let lower = u.to_ascii_lowercase();
    if lower.starts_with("file://") || Path::new(u).is_absolute() {
        return "local folder".into();
    }
    if let Some(s) = SCHEMES.iter().find(|s| lower.starts_with(**s)) {
        let authority = u[s.len()..].split('/').next().unwrap_or("");
        let host = authority.rsplit('@').next().unwrap_or(authority);
        return host.split(':').next().unwrap_or(host).to_ascii_lowercase();
    }
    match u.split_once(':') {
        Some((h, _)) => h.rsplit('@').next().unwrap_or(h).to_ascii_lowercase(),
        None => u.to_string(),
    }
}

pub fn validate_branch(branch: &str) -> Result<()> {
    let ok = !branch.is_empty()
        && !branch.starts_with(['-', '/'])
        && !branch.ends_with(['/', '.'])
        && !branch.contains("..")
        && !branch
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || "~^:?*[\\".contains(c));
    if ok {
        Ok(())
    } else {
        Err(Error::InvalidBranch(branch.to_string()))
    }
}

/// Sugere um id a partir do nome: `MeuJogo` → `meu-jogo`.
pub fn suggest_id(name: &str) -> String {
    let mut out = String::new();
    let mut prev_lower = false;
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            if c.is_ascii_uppercase() && prev_lower && !out.ends_with('-') {
                out.push('-');
            }
            prev_lower = c.is_ascii_lowercase() || c.is_ascii_digit();
            out.push(c.to_ascii_lowercase());
        } else {
            if !out.is_empty() && !out.ends_with('-') {
                out.push('-');
            }
            prev_lower = false;
        }
    }
    let trimmed: String = out
        .trim_start_matches(|c: char| !c.is_ascii_lowercase())
        .chars()
        .take(40)
        .collect();
    let trimmed = trimmed.trim_end_matches('-').to_string();
    if trimmed.is_empty() {
        "project".to_string()
    } else {
        trimmed
    }
}

/// Caminho absoluto, sem tocar no disco além do necessário.
pub fn absolute(path: &Path) -> Result<PathBuf> {
    std::path::absolute(path).map_err(|e| Error::io(path, e))
}

/// Compara caminhos como o Windows: sem diferenciar maiúsculas, aceitando `/` ou `\`,
/// resolvendo `.` e `..` e ignorando `\` final.
pub fn same_path(a: &Path, b: &Path) -> bool {
    let norm = |p: &Path| {
        crate::home::normalize(p)
            .to_string_lossy()
            .replace('/', "\\")
            .trim_end_matches('\\')
            .to_lowercase()
    };
    norm(a) == norm(b)
}

pub fn get<'a>(config: &'a Config, id: &str) -> Result<&'a Project> {
    config
        .projects
        .iter()
        .find(|p| p.id == id)
        .ok_or_else(|| Error::ProjectNotFound(id.to_string()))
}

pub fn find_by_path<'a>(config: &'a Config, path: &Path) -> Option<&'a Project> {
    config.projects.iter().find(|p| same_path(&p.path, path))
}

/// Valida e acrescenta o projeto à config (em memória). `now` em RFC 3339.
pub fn create(config: &mut Config, new: &NewProject, now: &str) -> Result<Project> {
    validate_id(&new.id)?;
    let remote = new
        .remote
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(migrate_legacy_remote);
    if let Some(r) = remote.as_deref() {
        validate_remote(r)?;
    }
    let branch = new
        .branch
        .clone()
        .filter(|b| !b.is_empty())
        .unwrap_or_else(|| DEFAULT_BRANCH.to_string());
    validate_branch(&branch)?;

    if config.projects.iter().any(|p| p.id == new.id) {
        return Err(Error::DuplicateId(new.id.clone()));
    }
    let path = absolute(&new.path)?;
    let found = detect(&path, new.kind)?;
    if let Some(other) = find_by_path(config, &path) {
        return Err(Error::DuplicatePath {
            path,
            id: other.id.clone(),
        });
    }

    let name = new
        .name
        .clone()
        .map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| found.name.clone());

    let (uproject, engine) = match found.uproject {
        Some(u) => (Some(u.file_name), u.engine),
        None => (None, None),
    };
    let project = Project {
        id: new.id.clone(),
        name,
        kind: found.kind,
        path,
        uproject,
        engine,
        code: CodeRepo { remote, branch },
        created_at: now.to_string(),
        lfs: None,
    };
    config.projects.push(project.clone());
    Ok(project)
}

/// Tira o projeto da config (em memória). Nunca mexe em arquivos.
pub fn remove(config: &mut Config, id: &str) -> Result<Project> {
    let idx = config
        .projects
        .iter()
        .position(|p| p.id == id)
        .ok_or_else(|| Error::ProjectNotFound(id.to_string()))?;
    Ok(config.projects.remove(idx))
}

/// Comando `axp` equivalente ao registro (mostrado no app e gravado no histórico).
pub fn create_command(new: &NewProject) -> String {
    let mut cmd = format!(
        "axp project create {} --path {}",
        new.id,
        quote(&new.path.to_string_lossy())
    );
    if let Some(name) = new.name.as_deref().filter(|s| !s.is_empty()) {
        cmd.push_str(&format!(" --name {}", quote(name)));
    }
    if let Some(remote) = new
        .remote
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        cmd.push_str(&format!(" --remote {}", quote(remote)));
    }
    if let Some(branch) = new
        .branch
        .as_deref()
        .filter(|s| !s.is_empty() && *s != DEFAULT_BRANCH)
    {
        cmd.push_str(&format!(" --branch {branch}"));
    }
    if let Some(kind) = new.kind {
        cmd.push_str(&format!(" --kind {}", kind.as_str()));
    }
    cmd
}

/// Aspas para PowerShell/cmd quando o valor tem espaço.
fn quote(s: &str) -> String {
    if s.is_empty() || s.contains(char::is_whitespace) {
        format!("\"{s}\"")
    } else {
        s.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{fake_unreal_project, temp_dir};

    const NOW: &str = "2026-12-15T18:00:00Z";

    fn new_project(id: &str, path: &Path) -> NewProject {
        NewProject {
            id: id.into(),
            path: path.into(),
            ..Default::default()
        }
    }

    #[test]
    fn ids_validos_e_invalidos() {
        for ok in ["meujogo", "outro-jogo", "a1", "x"] {
            validate_id(ok).unwrap();
        }
        for bad in [
            "",
            "Meujogo",
            "1abc",
            "-a",
            "a-",
            "a_b",
            "a b",
            &"a".repeat(41),
        ] {
            assert!(validate_id(bad).is_err(), "{bad} deveria ser inválido");
        }
    }

    #[test]
    fn remotos_de_qualquer_provedor() {
        for ok in [
            "https://github.com/dono/jogo.git",
            "https://gitlab.com/grupo/sub/jogo.git",
            "https://dev.azure.com/org/Projeto/_git/jogo",
            "https://git.minhaempresa.local:3000/dono/jogo.git",
            "ssh://git@bitbucket.org/dono/jogo.git",
            "git@codeberg.org:dono/jogo.git",
            "servidor:repos/jogo.git",
            "git://servidor/jogo.git",
            "file:///X:/Repos/jogo.git",
            r"X:\Repos\jogo.git",
            "https://usuario@github.com/dono/jogo.git",
        ] {
            validate_remote(ok).unwrap_or_else(|e| panic!("{ok}: {e}"));
        }
        for bad in [
            "",
            "sem-barra",
            "https://",
            "https:///x",
            "ftp://servidor/jogo.git",
            "https://servidor/no me.git",
            "https://usuario:senha@github.com/dono/jogo.git",
            "https://x:ghp_token@github.com/dono/jogo.git",
        ] {
            assert_eq!(
                validate_remote(bad).unwrap_err().code(),
                "invalid_repo",
                "{bad} deveria ser inválido"
            );
        }
    }

    #[test]
    fn formato_antigo_vira_url_do_github() {
        assert_eq!(
            migrate_legacy_remote("dono/jogo"),
            "https://github.com/dono/jogo.git"
        );
        assert_eq!(
            migrate_legacy_remote("dono/jogo.git"),
            "https://github.com/dono/jogo.git"
        );
        let url = "git@gitlab.com:dono/jogo.git";
        assert_eq!(migrate_legacy_remote(url), url);
    }

    #[test]
    fn servidor_do_remoto() {
        assert_eq!(
            remote_host("https://GitHub.com/dono/jogo.git"),
            "github.com"
        );
        assert_eq!(remote_host("https://u@git.local:3000/x.git"), "git.local");
        assert_eq!(
            remote_host("git@codeberg.org:dono/jogo.git"),
            "codeberg.org"
        );
        assert_eq!(remote_host("ssh://git@host.x:22/r.git"), "host.x");
        assert_eq!(remote_host("file:///X:/r.git"), "local folder");
    }

    #[test]
    fn branches() {
        validate_branch("main").unwrap();
        validate_branch("feature/x").unwrap();
        for bad in ["", "a b", "a..b", "-x", "x/", "a:b"] {
            assert!(validate_branch(bad).is_err(), "{bad} deveria ser inválida");
        }
    }

    #[test]
    fn sugere_id() {
        assert_eq!(suggest_id("MeuJogo"), "meu-jogo");
        assert_eq!(suggest_id("OutroJogo"), "outro-jogo");
        assert_eq!(suggest_id("My Game 2"), "my-game-2");
        assert_eq!(suggest_id("123"), "project");
        validate_id(&suggest_id("MeuJogo")).unwrap();
    }

    #[test]
    fn cria_com_dados_do_uproject() {
        let d = temp_dir();
        let path = fake_unreal_project(d.path(), "Jogo", Some("5.4"));
        let mut c = Config::default();
        let p = create(
            &mut c,
            &NewProject {
                remote: Some("dono/jogo".into()),
                ..new_project("jogo", &path)
            },
            NOW,
        )
        .unwrap();
        assert_eq!(p.name, "Jogo");
        assert_eq!(p.kind, ProjectKind::Unreal);
        assert_eq!(p.uproject.as_deref(), Some("Jogo.uproject"));
        assert_eq!(p.engine.as_deref(), Some("5.4"));
        assert_eq!(p.code.branch, "main");
        // Formato antigo `dono/nome` vira a URL do GitHub.
        assert_eq!(
            p.code.remote.as_deref(),
            Some("https://github.com/dono/jogo.git")
        );
        assert!(p.path.is_absolute());
        assert_eq!(c.projects.len(), 1);
    }

    #[test]
    fn id_e_pasta_duplicados_sao_recusados() {
        let d = temp_dir();
        let a = fake_unreal_project(d.path(), "A", None);
        let b = fake_unreal_project(d.path(), "B", None);
        let mut c = Config::default();
        create(&mut c, &new_project("a", &a), NOW).unwrap();

        let err = create(&mut c, &new_project("a", &b), NOW).unwrap_err();
        assert_eq!(err.code(), "duplicate_id");

        let upper = PathBuf::from(a.to_string_lossy().to_uppercase());
        let err = create(&mut c, &new_project("outro", &upper), NOW).unwrap_err();
        assert_eq!(err.code(), "duplicate_path");
        assert_eq!(c.projects.len(), 1);
    }

    #[test]
    fn erro_de_validacao_nao_altera_config() {
        let d = temp_dir();
        let mut c = Config::default();
        assert!(create(&mut c, &new_project("ok", d.path()), NOW).is_err());
        assert!(c.projects.is_empty());
    }

    #[test]
    fn remove_so_tira_da_config() {
        let d = temp_dir();
        let path = fake_unreal_project(d.path(), "Jogo", None);
        let mut c = Config::default();
        create(&mut c, &new_project("jogo", &path), NOW).unwrap();
        remove(&mut c, "jogo").unwrap();
        assert!(c.projects.is_empty());
        assert!(path.join("Jogo.uproject").exists());
        assert_eq!(
            remove(&mut c, "jogo").unwrap_err().code(),
            "project_not_found"
        );
    }

    #[test]
    fn comando_equivalente() {
        let cmd = create_command(&NewProject {
            id: "meujogo".into(),
            path: "X:\\Game Projects\\MeuJogo".into(),
            name: None,
            remote: Some("git@git.local:dono/meujogo.git".into()),
            branch: Some("main".into()),
            kind: None,
        });
        assert_eq!(
            cmd,
            "axp project create meujogo --path \"X:\\Game Projects\\MeuJogo\" --remote git@git.local:dono/meujogo.git"
        );
        let cmd = create_command(&NewProject {
            id: "site".into(),
            path: "X:\\Site".into(),
            kind: Some(ProjectKind::Generic),
            ..Default::default()
        });
        assert_eq!(
            cmd,
            "axp project create site --path X:\\Site --kind generic"
        );
    }

    /// Folder with a `.git` folder and nothing else (B-011).
    fn fake_git_folder(base: &Path, name: &str) -> PathBuf {
        let dir = base.join(name);
        std::fs::create_dir_all(dir.join(".git")).unwrap();
        dir
    }

    #[test]
    fn pasta_git_qualquer_vira_projeto_generico() {
        let d = temp_dir();
        let path = fake_git_folder(d.path(), "My Site");
        let mut c = Config::default();
        let p = create(&mut c, &new_project("site", &path), NOW).unwrap();
        assert_eq!(p.kind, ProjectKind::Generic);
        assert_eq!(p.name, "My Site");
        assert_eq!(p.uproject, None);
        assert_eq!(p.engine, None);
        let json = serde_json::to_string(&p).unwrap();
        assert!(json.contains("\"kind\":\"generic\""), "{json}");
        assert!(!json.contains("uproject"), "{json}");
    }

    #[test]
    fn deteccao_e_tipo_pedido() {
        let d = temp_dir();
        // Unreal project with Git: detected as Unreal, can be registered as generic.
        let u = fake_unreal_project(d.path(), "Jogo", Some("5.4"));
        std::fs::create_dir_all(u.join(".git")).unwrap();
        assert_eq!(detect(&u, None).unwrap().kind, ProjectKind::Unreal);
        let g = detect(&u, Some(ProjectKind::Generic)).unwrap();
        assert_eq!((g.kind, g.name.as_str()), (ProjectKind::Generic, "Jogo"));

        // Folder without Git and without .uproject: neither kind.
        let empty = d.path().join("vazia");
        std::fs::create_dir_all(&empty).unwrap();
        assert_eq!(detect(&empty, None).unwrap_err().code(), "not_a_git_repo");
        assert_eq!(
            detect(&empty, Some(ProjectKind::Unreal))
                .unwrap_err()
                .code(),
            "no_uproject"
        );

        // Git folder asked as Unreal: needs the .uproject.
        let git = fake_git_folder(d.path(), "lib");
        assert_eq!(
            detect(&git, Some(ProjectKind::Unreal)).unwrap_err().code(),
            "no_uproject"
        );
        assert_eq!(
            "UNREAL".parse::<ProjectKind>().unwrap(),
            ProjectKind::Unreal
        );
        assert!("perforce".parse::<ProjectKind>().is_err());
    }
}
