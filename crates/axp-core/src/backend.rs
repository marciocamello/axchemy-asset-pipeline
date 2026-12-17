//! Backends LFS cadastrados (DECISIONS D-014, D-040). Um backend é um lugar compartilhado
//! pelos projetos: a pasta de um store local ou um servidor/dono. A `url` é um modelo com
//! `{repo}`, e cada projeto ganha o próprio repositório (`<store>/<repo>.git`). Backends
//! antigos com a URL de um único repositório continuam valendo (sem `{repo}`).

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::config::Config;
use crate::error::{Error, Result};
use crate::project;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BackendKind {
    /// Repositório bare numa pasta (`file:///`), nativo do git-lfs.
    Local,
    /// Forgejo ou Gitea.
    Forgejo,
    Github,
    Azure,
    /// Qualquer servidor com a Batch API.
    Http,
}

impl BackendKind {
    pub fn as_str(self) -> &'static str {
        match self {
            BackendKind::Local => "local",
            BackendKind::Forgejo => "forgejo",
            BackendKind::Github => "github",
            BackendKind::Azure => "azure",
            BackendKind::Http => "http",
        }
    }

    pub fn parse(s: &str) -> Result<Self> {
        Ok(match s.to_ascii_lowercase().as_str() {
            "local" => BackendKind::Local,
            "forgejo" | "gitea" => BackendKind::Forgejo,
            "github" => BackendKind::Github,
            "azure" => BackendKind::Azure,
            "http" => BackendKind::Http,
            other => {
                return Err(Error::InvalidBackend(format!(
                    "tipo '{other}' desconhecido; use local, forgejo, github, azure ou http"
                )));
            }
        })
    }

    fn default_name(self) -> &'static str {
        match self {
            BackendKind::Local => "Store local",
            BackendKind::Forgejo => "Forgejo / Gitea",
            BackendKind::Github => "GitHub LFS",
            BackendKind::Azure => "Azure DevOps",
            BackendKind::Http => "LFS genérico (HTTP)",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Backend {
    pub id: String,
    pub name: String,
    pub kind: BackendKind,
    /// Valor de `lfs.url`.
    pub url: String,
    pub created_at: String,
}

/// Marcador do nome do repositório do projeto na URL de um backend compartilhado.
pub const REPO: &str = "{repo}";

impl Backend {
    /// Cada projeto tem o próprio repositório neste backend (URL com `{repo}`).
    pub fn is_shared(&self) -> bool {
        self.url.contains(REPO)
    }

    /// Pasta do store local: a pasta compartilhada (`<store>`) ou o repositório bare único.
    pub fn local_path(&self) -> Option<PathBuf> {
        if self.kind != BackendKind::Local {
            return None;
        }
        let base = match self.url.strip_suffix(&format!("/{REPO}.git")) {
            Some(folder) => folder,
            None if self.is_shared() => return None,
            None => self.url.as_str(),
        };
        path_from_file_url(base)
    }

    /// `lfs.url` do repositório `repo` neste backend. Backend antigo: a própria URL.
    pub fn url_for(&self, repo: Option<&str>) -> Result<String> {
        if !self.is_shared() {
            return Ok(self.url.clone());
        }
        let repo = repo.ok_or_else(|| {
            Error::InvalidBackend(format!(
                "o backend '{}' guarda um repositório por projeto: informe o nome do repositório",
                self.id
            ))
        })?;
        Ok(self.url.replace(REPO, &validate_repo(repo)?))
    }

    /// Se `url` é deste backend: `Some(None)` (backend antigo) ou `Some(Some(repo))`.
    pub fn match_url(&self, url: &str) -> Option<Option<String>> {
        if !self.is_shared() {
            return same_url(&self.url, url).then_some(None);
        }
        let (pre, post) = self.url.split_once(REPO)?;
        let norm = |u: &str| -> String {
            let u = u.trim().trim_end_matches('/');
            match (u.starts_with("file://"), path_from_file_url(u)) {
                (true, Some(p)) => p.to_string_lossy().replace('\\', "/").to_lowercase(),
                _ => u.to_lowercase(),
            }
        };
        // O nome do repositório preserva maiúsculas: recorta da URL original já decodificada.
        let url = url.trim().trim_end_matches('/');
        let raw = match (url.starts_with("file://"), path_from_file_url(url)) {
            (true, Some(p)) => p.to_string_lossy().replace('\\', "/"),
            _ => url.trim().trim_end_matches('/').to_string(),
        };
        let pre_x = norm(&format!("{pre}x"));
        let pre_n = pre_x.strip_suffix('x').unwrap_or(&pre_x).to_string();
        let post_n = post.trim_end_matches('/').to_lowercase();
        let low = raw.to_lowercase();
        if low.len() <= pre_n.len() + post_n.len()
            || !low.starts_with(&pre_n)
            || !low.ends_with(&post_n)
        {
            return None;
        }
        let repo = &raw[pre_n.len()..raw.len() - post_n.len()];
        validate_repo(repo).ok().map(Some)
    }
}

/// Nome do repositório de um projeto num backend: letras, dígitos, `.`, `_` e `-`.
pub fn validate_repo(repo: &str) -> Result<String> {
    let r = repo.trim();
    let r = r.strip_suffix(".git").unwrap_or(r);
    let ok = !r.is_empty()
        && r.len() <= 100
        && !r.starts_with('.')
        && r.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    if ok {
        Ok(r.to_string())
    } else {
        Err(Error::InvalidBackend(format!(
            "nome de repositório '{repo}': use letras, dígitos, '.', '_' e '-' (ex.: MeuJogo)"
        )))
    }
}

/// Nome de repositório sugerido a partir do nome do projeto (`Meu Jogo` → `MeuJogo`).
pub fn suggest_repo(name: &str) -> String {
    let s: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        .collect();
    let s = s.trim_start_matches('.').to_string();
    if s.is_empty() { "projeto".into() } else { s }
}

/// Dados para cadastrar um backend (CLI e app).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewBackend {
    pub id: String,
    pub kind: String,
    #[serde(default)]
    pub name: Option<String>,
    /// Store local: pasta do store (um repositório por projeto dentro dela). Uma pasta
    /// terminada em `.git` vira um backend de repositório único, como antes.
    #[serde(default)]
    pub path: Option<PathBuf>,
    /// Forgejo/Gitea: endereço do servidor (`https://git.local`).
    #[serde(default)]
    pub server: Option<String>,
    /// Forgejo e GitHub: `dono` (um repositório por projeto) ou `dono/nome` (único).
    /// Azure: `org/projeto` ou `org/projeto/repo`.
    #[serde(default)]
    pub repo: Option<String>,
    /// HTTP genérico: a URL completa.
    #[serde(default)]
    pub url: Option<String>,
    /// Store local: criar a pasta do store (ou o repositório bare, se terminar em `.git`).
    #[serde(default)]
    pub init: bool,
}

fn need<'a>(v: &'a Option<String>, flag: &str, kind: BackendKind) -> Result<&'a str> {
    v.as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| Error::InvalidBackend(format!("o tipo {} precisa de {flag}", kind.as_str())))
}

fn repo_parts(repo: &str, n: usize, shape: &str) -> Result<Vec<String>> {
    let parts: Vec<String> = repo
        .trim_matches('/')
        .split('/')
        .map(str::to_string)
        .collect();
    let valid = parts.len() == n
        && parts.iter().all(|p| {
            !p.is_empty()
                && p.chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ' '))
        });
    if valid {
        Ok(parts
            .into_iter()
            .map(|p| p.trim_end_matches(".git").to_string())
            .collect())
    } else {
        Err(Error::InvalidBackend(format!(
            "repositório '{repo}': use o formato {shape}"
        )))
    }
}

fn http_url(url: &str) -> Result<String> {
    let url = url.trim().trim_end_matches('/');
    let ok = (url.starts_with("https://") || url.starts_with("http://"))
        && url.len() > "https://".len()
        && !url.contains(char::is_whitespace);
    if ok {
        Ok(url.to_string())
    } else {
        Err(Error::InvalidBackend(format!(
            "URL '{url}': use um endereço http:// ou https:// sem espaços"
        )))
    }
}

/// Monta o `lfs.url` a partir dos campos do tipo. O caminho de um store local vira absoluto.
pub fn build_url(new: &NewBackend) -> Result<(BackendKind, String)> {
    let kind = BackendKind::parse(&new.kind)?;
    let url = match kind {
        BackendKind::Local => {
            let path = new
                .path
                .as_deref()
                .ok_or_else(|| Error::InvalidBackend("o tipo local precisa de --path".into()))?;
            let abs = project::absolute(path)?;
            let single = abs
                .file_name()
                .is_some_and(|n| n.to_string_lossy().to_ascii_lowercase().ends_with(".git"));
            if single {
                file_url(&abs)
            } else {
                format!("{}/{REPO}.git", file_url(&abs))
            }
        }
        BackendKind::Forgejo | BackendKind::Github => {
            let server = match kind {
                BackendKind::Github => "https://github.com".to_string(),
                _ => http_url(need(&new.server, "--server", kind)?)?,
            };
            let raw = need(&new.repo, "--repo", kind)?;
            let p = match repo_parts(raw, 1, "dono") {
                Ok(p) => vec![p[0].clone(), REPO.to_string()],
                Err(_) => repo_parts(raw, 2, "dono (ou dono/nome)")?,
            };
            format!("{server}/{}/{}.git/info/lfs", p[0], p[1])
        }
        BackendKind::Azure => {
            let raw = need(&new.repo, "--repo", kind)?;
            let p = match repo_parts(raw, 2, "org/projeto") {
                Ok(mut p) => {
                    p.push(REPO.to_string());
                    p
                }
                Err(_) => repo_parts(raw, 3, "org/projeto (ou org/projeto/repo)")?,
            };
            let enc = |s: &str| s.replace(' ', "%20");
            format!(
                "https://dev.azure.com/{}/{}/_git/{}.git/info/lfs",
                enc(&p[0]),
                enc(&p[1]),
                p[2]
            )
        }
        BackendKind::Http => {
            let url = http_url(&need(&new.url, "--url", kind)?.replace(REPO, "repo"))?;
            // Mantém o marcador `{repo}` se o usuário o colocou na URL.
            match new.url.as_deref().map(str::trim) {
                Some(u) if u.contains(REPO) => u.trim_end_matches('/').to_string(),
                _ => url,
            }
        }
    };
    Ok((kind, url))
}

/// `X:\LFS Store\meujogo.git` → `file:///X:/LFS%20Store/meujogo.git`.
pub fn file_url(path: &Path) -> String {
    let s = path.to_string_lossy().replace('\\', "/");
    let s = s.trim_end_matches('/');
    let mut out = String::from("file:///");
    for b in s.trim_start_matches('/').bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/:".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Inverso de [`file_url`]; aceita também URLs sem codificação.
pub fn path_from_file_url(url: &str) -> Option<PathBuf> {
    let rest = url.strip_prefix("file://")?;
    let rest = rest.strip_prefix('/').unwrap_or(rest);
    let bytes = rest.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = |c: u8| (c as char).to_digit(16);
            if let (Some(h), Some(l)) = (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                out.push((h * 16 + l) as u8);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    let text = String::from_utf8(out).ok()?;
    if text.is_empty() {
        return None;
    }
    // Sem letra de unidade (Unix ou caminho relativo): devolve com a barra inicial.
    let is_drive = text.len() >= 2 && text.as_bytes()[1] == b':';
    Some(if is_drive {
        PathBuf::from(text.replace('/', "\\"))
    } else {
        PathBuf::from(format!("/{text}"))
    })
}

/// Compara URLs de LFS ignorando `/` final e diferença de maiúsculas no esquema/host.
pub fn same_url(a: &str, b: &str) -> bool {
    let norm = |u: &str| {
        let u = u.trim().trim_end_matches('/');
        match (path_from_file_url(u), u.starts_with("file://")) {
            (Some(p), true) => format!("file:{}", p.to_string_lossy().to_lowercase()),
            _ => u.to_lowercase(),
        }
    };
    norm(a) == norm(b)
}

pub fn get<'a>(config: &'a Config, id: &str) -> Result<&'a Backend> {
    config
        .backends
        .iter()
        .find(|b| b.id == id)
        .ok_or_else(|| Error::BackendNotFound(id.to_string()))
}

/// Backend dono da URL e, se for compartilhado, o nome do repositório.
pub fn find_by_url<'a>(config: &'a Config, url: &str) -> Option<(&'a Backend, Option<String>)> {
    config
        .backends
        .iter()
        .find_map(|b| b.match_url(url).map(|r| (b, r)))
}

/// `lfs.url` que o app aplicou ao projeto (vínculo + backend), se houver.
pub fn project_url(config: &Config, p: &crate::project::Project) -> Option<String> {
    let l = p.lfs.as_ref()?;
    get(config, &l.backend)
        .ok()?
        .url_for(l.repo.as_deref())
        .ok()
}

/// Outro projeto que já usa esta `lfs.url` (dois projetos não dividem um repositório LFS).
pub fn url_owner(config: &Config, url: &str, except: &str) -> Option<String> {
    config
        .projects
        .iter()
        .filter(|p| p.id != except)
        .find(|p| project_url(config, p).is_some_and(|u| same_url(&u, url)))
        .map(|p| p.id.clone())
}

/// Converte um backend de repositório único (`.../Nome.git`) no modelo compartilhado
/// (`.../{repo}.git`). Devolve o nome do repositório que ele usava (config v8, D-040).
pub fn share_legacy(b: &mut Backend) -> Option<String> {
    if b.is_shared() || b.kind == BackendKind::Http {
        return None;
    }
    let (head, tail) = if b.kind == BackendKind::Local {
        (b.url.trim_end_matches('/'), ".git")
    } else {
        (b.url.strip_suffix(".git/info/lfs")?, ".git/info/lfs")
    };
    let head = head.strip_suffix(".git").unwrap_or(head);
    let (base, name) = head.rsplit_once('/')?;
    let name = validate_repo(&percent_decode(name)).ok()?;
    b.url = format!("{base}/{REPO}{tail}");
    Some(name)
}

fn percent_decode(s: &str) -> String {
    path_from_file_url(&format!("file:///{s}"))
        .map(|p| {
            p.to_string_lossy()
                .trim_start_matches(['/', '\\'])
                .to_string()
        })
        .unwrap_or_else(|| s.to_string())
}

/// Projetos que usam o backend.
pub fn users(config: &Config, id: &str) -> Vec<String> {
    config
        .projects
        .iter()
        .filter(|p| p.lfs.as_ref().is_some_and(|l| l.backend == id))
        .map(|p| p.id.clone())
        .collect()
}

/// Valida e acrescenta à config (em memória). Não toca no disco.
pub fn create(config: &mut Config, new: &NewBackend, now: &str) -> Result<Backend> {
    project::validate_id(&new.id).map_err(|_| {
        Error::InvalidBackend(format!(
            "id '{}': use de 1 a 40 caracteres, minúsculas, dígitos e '-', começando por letra",
            new.id
        ))
    })?;
    if config.backends.iter().any(|b| b.id == new.id) {
        return Err(Error::DuplicateBackend(new.id.clone()));
    }
    let (kind, url) = build_url(new)?;
    if let Some(other) = config.backends.iter().find(|b| same_url(&b.url, &url)) {
        return Err(Error::InvalidBackend(format!(
            "a URL {url} já está cadastrada no backend '{}'",
            other.id
        )));
    }
    let name = new
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| kind.default_name().to_string());
    let backend = Backend {
        id: new.id.clone(),
        name,
        kind,
        url,
        created_at: now.to_string(),
    };
    config.backends.push(backend.clone());
    Ok(backend)
}

/// Tira da config (em memória). Recusa se algum projeto usa. Nada é apagado no store.
pub fn remove(config: &mut Config, id: &str) -> Result<Backend> {
    let idx = config
        .backends
        .iter()
        .position(|b| b.id == id)
        .ok_or_else(|| Error::BackendNotFound(id.to_string()))?;
    let using = users(config, id);
    if !using.is_empty() {
        return Err(Error::BackendInUse {
            id: id.to_string(),
            projects: using.join(", "),
        });
    }
    Ok(config.backends.remove(idx))
}

/// Comando `axp` equivalente ao cadastro.
pub fn add_command(new: &NewBackend, kind: BackendKind) -> String {
    let q = |s: &str| {
        if s.contains(char::is_whitespace) {
            format!("\"{s}\"")
        } else {
            s.to_string()
        }
    };
    let mut cmd = format!("axp lfs backend add {} --kind {}", new.id, kind.as_str());
    if let Some(n) = new.name.as_deref().filter(|s| !s.trim().is_empty()) {
        cmd.push_str(&format!(" --name {}", q(n)));
    }
    if let Some(p) = &new.path {
        cmd.push_str(&format!(" --path {}", q(&p.to_string_lossy())));
    }
    if let Some(s) = new.server.as_deref().filter(|s| !s.is_empty()) {
        cmd.push_str(&format!(" --server {}", q(s)));
    }
    if let Some(r) = new.repo.as_deref().filter(|s| !s.is_empty()) {
        cmd.push_str(&format!(" --repo {}", q(r)));
    }
    if let Some(u) = new.url.as_deref().filter(|s| !s.is_empty()) {
        cmd.push_str(&format!(" --url {}", q(u)));
    }
    if new.init {
        cmd.push_str(" --init");
    }
    cmd
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: &str = "2026-12-15T19:00:00Z";

    fn nb(id: &str, kind: &str) -> NewBackend {
        NewBackend {
            id: id.into(),
            kind: kind.into(),
            ..Default::default()
        }
    }

    #[test]
    fn urls_por_tipo() {
        let mut n = nb("gh", "github");
        n.repo = Some("dono/meujogo".into());
        assert_eq!(
            build_url(&n).unwrap().1,
            "https://github.com/dono/meujogo.git/info/lfs"
        );

        let mut n = nb("fj", "gitea");
        n.server = Some("https://git.local/".into());
        n.repo = Some("axchemy/meujogo.git".into());
        let (kind, url) = build_url(&n).unwrap();
        assert_eq!(kind, BackendKind::Forgejo);
        assert_eq!(url, "https://git.local/axchemy/meujogo.git/info/lfs");

        let mut n = nb("az", "azure");
        n.repo = Some("org/Meu Projeto/meujogo".into());
        assert_eq!(
            build_url(&n).unwrap().1,
            "https://dev.azure.com/org/Meu%20Projeto/_git/meujogo.git/info/lfs"
        );

        let mut n = nb("h", "http");
        n.url = Some("https://lfs.exemplo.com/meujogo/".into());
        assert_eq!(build_url(&n).unwrap().1, "https://lfs.exemplo.com/meujogo");
    }

    #[test]
    fn campos_faltando_ou_invalidos() {
        assert_eq!(
            build_url(&nb("x", "github")).unwrap_err().code(),
            "invalid_backend"
        );
        assert_eq!(
            build_url(&nb("x", "perforce")).unwrap_err().code(),
            "invalid_backend"
        );
        assert_eq!(
            build_url(&nb("x", "local")).unwrap_err().code(),
            "invalid_backend"
        );
        let mut n = nb("x", "http");
        n.url = Some("ftp://x".into());
        assert!(build_url(&n).is_err());
        let mut n = nb("x", "github");
        n.repo = Some("a/b/c".into());
        assert!(build_url(&n).is_err());
    }

    fn bk(kind: BackendKind, url: &str) -> Backend {
        Backend {
            id: "b".into(),
            name: "B".into(),
            kind,
            url: url.into(),
            created_at: String::new(),
        }
    }

    #[test]
    fn backend_compartilhado_um_repositorio_por_projeto() {
        let mut n = nb("casa", "local");
        n.path = Some(PathBuf::from(r"X:\LFS Store"));
        let (_, url) = build_url(&n).unwrap();
        assert_eq!(url, "file:///X:/LFS%20Store/{repo}.git");
        let b = bk(BackendKind::Local, &url);
        assert!(b.is_shared());
        assert_eq!(b.local_path().unwrap(), PathBuf::from(r"X:\LFS Store"));
        assert_eq!(
            b.url_for(Some("MeuJogo")).unwrap(),
            "file:///X:/LFS%20Store/MeuJogo.git"
        );
        assert!(b.url_for(None).is_err());
        assert!(b.url_for(Some("../x")).is_err());
        assert_eq!(
            b.match_url("file:///x:/lfs%20store/MeuJogo.git/"),
            Some(Some("MeuJogo".into()))
        );
        assert_eq!(b.match_url("file:///X:/Outro/MeuJogo.git"), None);
        assert_eq!(b.match_url("file:///X:/LFS%20Store/a/b.git"), None);

        // Pasta terminada em .git: repositório único, como antes.
        n.path = Some(PathBuf::from(r"X:\LFS\MeuJogo.git"));
        let (_, single) = build_url(&n).unwrap();
        assert_eq!(single, "file:///X:/LFS/MeuJogo.git");
        let s = bk(BackendKind::Local, &single);
        assert!(!s.is_shared());
        assert_eq!(s.url_for(None).unwrap(), single);
        assert_eq!(s.match_url("file:///x:/lfs/meujogo.git"), Some(None));

        let mut g = nb("gh", "github");
        g.repo = Some("dono".into());
        let (_, gu) = build_url(&g).unwrap();
        assert_eq!(gu, "https://github.com/dono/{repo}.git/info/lfs");
        assert_eq!(
            bk(BackendKind::Github, &gu)
                .match_url("https://github.com/Dono/OutroJogo.git/info/lfs"),
            Some(Some("OutroJogo".into()))
        );
        let mut a = nb("az", "azure");
        a.repo = Some("org/Meu Projeto".into());
        assert_eq!(
            build_url(&a).unwrap().1,
            "https://dev.azure.com/org/Meu%20Projeto/_git/{repo}.git/info/lfs"
        );
        let mut h = nb("h", "http");
        h.url = Some("https://lfs.exemplo.com/{repo}/".into());
        assert_eq!(build_url(&h).unwrap().1, "https://lfs.exemplo.com/{repo}");
        assert_eq!(suggest_repo("Meu Jogo 2"), "MeuJogo2");
    }

    #[test]
    fn converte_backend_antigo_de_repositorio_unico() {
        let mut b = bk(BackendKind::Local, "file:///X:/LFSStore/OutroJogo.git");
        assert_eq!(share_legacy(&mut b).as_deref(), Some("OutroJogo"));
        assert_eq!(b.url, "file:///X:/LFSStore/{repo}.git");
        assert_eq!(share_legacy(&mut b), None, "já compartilhado");
        assert_eq!(
            b.url_for(Some("OutroJogo")).unwrap(),
            "file:///X:/LFSStore/OutroJogo.git"
        );

        let mut g = bk(
            BackendKind::Github,
            "https://github.com/dono/meujogo.git/info/lfs",
        );
        assert_eq!(share_legacy(&mut g).as_deref(), Some("meujogo"));
        assert_eq!(g.url, "https://github.com/dono/{repo}.git/info/lfs");

        let mut h = bk(BackendKind::Http, "https://lfs.exemplo.com/meujogo");
        assert_eq!(share_legacy(&mut h), None);
        assert_eq!(h.url, "https://lfs.exemplo.com/meujogo");
    }

    #[test]
    fn file_url_ida_e_volta() {
        let p = Path::new(r"X:\LFS Store\meujogo ção.git");
        let url = file_url(p);
        assert_eq!(url, "file:///X:/LFS%20Store/meujogo%20%C3%A7%C3%A3o.git");
        assert_eq!(path_from_file_url(&url).unwrap(), p);
        // Sem codificação também é aceito.
        assert_eq!(
            path_from_file_url("file:///X:/LFS Store/x.git").unwrap(),
            Path::new(r"X:\LFS Store\x.git")
        );
        assert!(path_from_file_url("https://x").is_none());
    }

    #[test]
    fn same_url_ignora_barra_e_caixa() {
        assert!(same_url(
            "https://GitHub.com/a/b.git/info/lfs/",
            "https://github.com/a/b.git/info/lfs"
        ));
        assert!(same_url(
            "file:///X:/LFS%20Store/x.git",
            "file:///x:/LFS Store/x.git"
        ));
        assert!(!same_url("file:///X:/a.git", "file:///X:/b.git"));
    }

    #[test]
    fn cria_recusa_duplicado_e_remove() {
        let mut c = Config::default();
        let mut n = nb("gh", "github");
        n.repo = Some("a/b".into());
        let b = create(&mut c, &n, NOW).unwrap();
        assert_eq!(b.name, "GitHub LFS");
        assert_eq!(
            create(&mut c, &n, NOW).unwrap_err().code(),
            "duplicate_backend"
        );

        let mut n2 = n.clone();
        n2.id = "outro".into();
        assert_eq!(
            create(&mut c, &n2, NOW).unwrap_err().code(),
            "invalid_backend"
        );

        let mut bad = n.clone();
        bad.id = "Maiúsculo".into();
        assert_eq!(
            create(&mut c, &bad, NOW).unwrap_err().code(),
            "invalid_backend"
        );

        remove(&mut c, "gh").unwrap();
        assert!(c.backends.is_empty());
        assert_eq!(
            remove(&mut c, "gh").unwrap_err().code(),
            "backend_not_found"
        );
    }

    #[test]
    fn comando_equivalente() {
        let n = NewBackend {
            id: "casa".into(),
            kind: "local".into(),
            path: Some(r"X:\LFS Store\meujogo.git".into()),
            init: true,
            ..Default::default()
        };
        assert_eq!(
            add_command(&n, BackendKind::Local),
            r#"axp lfs backend add casa --kind local --path "X:\LFS Store\meujogo.git" --init"#
        );
    }
}
