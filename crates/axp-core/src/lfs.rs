//! `.lfsconfig`, status, teste de conexão e migração entre backends.
//!
//! Tudo que mexe com LFS passa pelo `git lfs` (princípio III). Regras:
//! - store local é repositório bare (D-012);
//! - a migração confere SHA-256 nos dois lados, o destino por clone `--no-local` (D-013);
//! - o `.lfsconfig` só é reescrito depois de tudo conferido (princípio V) e nunca é commitado
//!   pelo app (D-016);
//! - nada é apagado no backend antigo (princípio IV).

use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::backend;
use crate::config::strip_bom;
use crate::error::{Error, Result};
use crate::git::{GitRunner, describe, last_lines};
use crate::progress::{self, FileWatch};
use crate::project;

pub const LFSCONFIG: &str = ".lfsconfig";

// ---------------------------------------------------------------------------------------------
// .lfsconfig

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LfsConfigFile {
    pub exists: bool,
    /// Valor de `lfs.url`, se houver.
    pub url: Option<String>,
    /// Gravado com BOM por outro editor.
    pub bom: bool,
    /// Conteúdo (sem BOM), para mostrar na tela.
    pub text: Option<String>,
}

pub fn read_lfsconfig(dir: &Path) -> Result<LfsConfigFile> {
    let path = dir.join(LFSCONFIG);
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(LfsConfigFile {
                exists: false,
                url: None,
                bom: false,
                text: None,
            });
        }
        Err(e) => return Err(Error::io(&path, e)),
    };
    let body = strip_bom(&bytes);
    let text = String::from_utf8_lossy(body).replace("\r\n", "\n");
    Ok(LfsConfigFile {
        exists: true,
        url: parse_lfs_url(&text),
        bom: body.len() != bytes.len(),
        text: Some(text),
    })
}

/// Lê `url` da seção `[lfs]` no formato de config do git (seção e chave sem diferenciar
/// maiúsculas, valor com ou sem aspas, comentário com `;` ou `#`). A última ocorrência vale.
pub fn parse_lfs_url(text: &str) -> Option<String> {
    let mut in_lfs = false;
    let mut found = None;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            let name = line.trim_start_matches('[').split(']').next().unwrap_or("");
            in_lfs = name.trim().eq_ignore_ascii_case("lfs");
            continue;
        }
        if !in_lfs || line.starts_with(['#', ';']) {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if !key.trim().eq_ignore_ascii_case("url") {
            continue;
        }
        let value = value.trim();
        let value = if let Some(rest) = value.strip_prefix('"') {
            rest.split('"').next().unwrap_or("").to_string()
        } else {
            value
                .split([';', '#'])
                .next()
                .unwrap_or("")
                .trim()
                .to_string()
        };
        found = (!value.is_empty()).then_some(value);
    }
    found
}

/// Grava `lfs.url` no `.lfsconfig` do projeto, mantendo as outras chaves.
///
/// O git edita uma cópia em `tmp_root`; o resultado é gravado sem BOM, com LF, de forma
/// atômica (arquivo temporário na pasta do projeto + rename).
pub fn write_lfsconfig(git: &GitRunner, tmp_root: &Path, dir: &Path, url: &str) -> Result<String> {
    let work = TempDir::new(tmp_root, "lfsconfig")?;
    let copy = work.path().join("lfsconfig");
    let current = read_lfsconfig(dir)?;
    std::fs::write(&copy, current.text.unwrap_or_default()).map_err(|e| Error::io(&copy, e))?;

    let copy_str = copy.to_string_lossy().to_string();
    git.ok(
        Some(work.path()),
        &["config", "--file", &copy_str, "lfs.url", url],
    )?;

    let bytes = std::fs::read(&copy).map_err(|e| Error::io(&copy, e))?;
    let text = String::from_utf8_lossy(strip_bom(&bytes)).replace("\r\n", "\n");

    let target = dir.join(LFSCONFIG);
    let tmp = dir.join(".lfsconfig.axp-tmp");
    std::fs::write(&tmp, text.as_bytes()).map_err(|e| Error::io(&tmp, e))?;
    std::fs::rename(&tmp, &target).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        Error::io(&target, e)
    })?;
    Ok(text)
}

// ---------------------------------------------------------------------------------------------
// Repositório e objetos

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LfsObject {
    pub oid: String,
    pub size: u64,
    /// Um dos arquivos que apontam para o objeto.
    pub name: String,
}

/// A pasta é a raiz de um repositório Git próprio (não uma subpasta de outro repositório).
pub fn is_own_repo(git: &GitRunner, dir: &Path) -> Result<bool> {
    if !dir.is_dir() {
        return Ok(false);
    }
    let out = git.run(Some(dir), &["rev-parse", "--show-toplevel"])?;
    Ok(out.success && project::same_path(Path::new(out.stdout.trim()), dir))
}

/// `.git` absoluto do repositório (ou a própria pasta, se bare).
pub fn git_dir(git: &GitRunner, dir: &Path) -> Result<PathBuf> {
    Ok(PathBuf::from(
        git.ok(Some(dir), &["rev-parse", "--absolute-git-dir"])?
            .trim(),
    ))
}

/// Objetos LFS referenciados por qualquer ref do repositório, sem repetição.
pub fn objects(git: &GitRunner, dir: &Path) -> Result<Vec<LfsObject>> {
    objects_in(git, dir, None)
}

/// Objetos LFS de um commit (`Some(rev)`) ou de todos os refs (`None`), sem repetição.
pub fn objects_in(git: &GitRunner, dir: &Path, rev: Option<&str>) -> Result<Vec<LfsObject>> {
    // Sem nenhum ref (repositório recém-criado) não há o que listar.
    if git
        .ok(Some(dir), &["for-each-ref", "--count=1"])?
        .trim()
        .is_empty()
    {
        return Ok(Vec::new());
    }
    let out = match rev {
        Some(r) => git.ok(Some(dir), &["lfs", "ls-files", "--long", "--json", r])?,
        None => git.ok(Some(dir), &["lfs", "ls-files", "--all", "--long", "--json"])?,
    };
    #[derive(serde::Deserialize)]
    struct Listing {
        #[serde(default)]
        files: Option<Vec<Entry>>,
    }
    #[derive(serde::Deserialize)]
    struct Entry {
        name: String,
        size: u64,
        oid: String,
    }
    let listing: Listing = serde_json::from_str(out.trim()).map_err(|e| Error::Git {
        command: "git lfs ls-files --all --json".into(),
        message: format!("unexpected output: {e}"),
    })?;
    let mut seen = std::collections::BTreeMap::new();
    for f in listing.files.unwrap_or_default() {
        seen.entry(f.oid.clone()).or_insert(LfsObject {
            oid: f.oid,
            size: f.size,
            name: f.name,
        });
    }
    Ok(seen.into_values().collect())
}

/// `<git-dir>/lfs/objects/aa/bb/<oid>`.
pub fn object_path(git_dir: &Path, oid: &str) -> PathBuf {
    let (a, b) = (
        &oid[..2.min(oid.len())],
        &oid[2.min(oid.len())..4.min(oid.len())],
    );
    git_dir
        .join("lfs")
        .join("objects")
        .join(a)
        .join(b)
        .join(oid)
}

pub fn sha256_file(path: &Path) -> Result<String> {
    let mut f = std::fs::File::open(path).map_err(|e| Error::io(path, e))?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = f.read(&mut buf).map_err(|e| Error::io(path, e))?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Confere que cada objeto existe em `git_dir` e tem o SHA-256 do próprio OID.
pub(crate) fn verify_objects(
    git_dir: &Path,
    objects: &[LfsObject],
) -> std::result::Result<(), String> {
    for o in objects {
        let p = object_path(git_dir, &o.oid);
        if !p.is_file() {
            return Err(format!(
                "object {} ({}) was not found",
                short(&o.oid),
                o.name
            ));
        }
        let got = sha256_file(&p).map_err(|e| e.to_string())?;
        progress::add(1, o.size);
        if got != o.oid {
            return Err(format!(
                "object {} ({}) is corrupt: SHA-256 {}",
                short(&o.oid),
                o.name,
                short(&got)
            ));
        }
    }
    Ok(())
}

pub(crate) fn short(oid: &str) -> &str {
    &oid[..12.min(oid.len())]
}

// ---------------------------------------------------------------------------------------------
// Pasta temporária própria (apagada no Drop)

struct TempDir(PathBuf);

impl TempDir {
    fn new(root: &Path, prefix: &str) -> Result<Self> {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let path = root.join(format!("{prefix}-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&path).map_err(|e| Error::io(&path, e))?;
        Ok(TempDir(path))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        // Só apaga a pasta que ela mesma criou dentro de <home>/tmp.
        let _ = remove_dir_all_force(&self.0);
    }
}

/// `remove_dir_all` que tolera arquivos somente leitura (o git marca os objetos assim).
fn remove_dir_all_force(path: &Path) -> std::io::Result<()> {
    if let Err(first) = std::fs::remove_dir_all(path) {
        if !path.exists() {
            return Ok(());
        }
        fn clear_readonly(p: &Path) {
            if let Ok(entries) = std::fs::read_dir(p) {
                for e in entries.flatten() {
                    let ep = e.path();
                    if ep.is_dir() {
                        clear_readonly(&ep);
                    } else if let Ok(meta) = ep.metadata() {
                        let mut perm = meta.permissions();
                        #[allow(clippy::permissions_set_readonly_false)]
                        perm.set_readonly(false);
                        let _ = std::fs::set_permissions(&ep, perm);
                    }
                }
            }
        }
        clear_readonly(path);
        return std::fs::remove_dir_all(path).map_err(|_| first);
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Teste de conexão

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TestStatus {
    /// Respondeu (e aceitou a credencial, se pediu).
    Ok,
    /// Falta credencial ou ela foi recusada.
    Auth,
    /// Fora do ar, endereço errado ou rede bloqueada.
    Unreachable,
    /// Store local que não é repositório bare.
    NotBare,
    /// Store local que não existe.
    Missing,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TestResult {
    pub status: TestStatus,
    pub message: String,
}

impl TestResult {
    fn new(status: TestStatus, message: impl Into<String>) -> Self {
        TestResult {
            status,
            message: message.into(),
        }
    }
}

/// Store local: existe, é bare exatamente naquele caminho e aceita gravação.
pub fn test_local(git: &GitRunner, store: &Path) -> Result<TestResult> {
    if !store.exists() {
        return Ok(TestResult::new(
            TestStatus::Missing,
            format!(
                "the folder {} does not exist; add it with --init to create the bare repository",
                store.display()
            ),
        ));
    }
    if !store.is_dir() {
        return Ok(TestResult::new(
            TestStatus::Error,
            format!("{} is not a folder", store.display()),
        ));
    }
    if !is_bare_here(git, store)? {
        return Ok(TestResult::new(
            TestStatus::NotBare,
            format!(
                "{} is not a bare repository; without one git-lfs writes to the repository of the parent folder",
                store.display()
            ),
        ));
    }
    let probe_dir = store.join("lfs").join("tmp");
    let probe = probe_dir.join(format!("axp-probe-{}", std::process::id()));
    let writable = std::fs::create_dir_all(&probe_dir)
        .and_then(|_| std::fs::write(&probe, b"axp"))
        .and_then(|_| std::fs::remove_file(&probe));
    Ok(match writable {
        Ok(()) => TestResult::new(
            TestStatus::Ok,
            format!("bare repository at {}, writable", store.display()),
        ),
        Err(e) => TestResult::new(
            TestStatus::Error,
            format!("no write permission at {}: {e}", probe_dir.display()),
        ),
    })
}

fn is_bare_here(git: &GitRunner, dir: &Path) -> Result<bool> {
    let bare = git.run(Some(dir), &["rev-parse", "--is-bare-repository"])?;
    if !bare.success || bare.stdout.trim() != "true" {
        return Ok(false);
    }
    let gd = git.run(Some(dir), &["rev-parse", "--absolute-git-dir"])?;
    Ok(gd.success && project::same_path(Path::new(gd.stdout.trim()), dir))
}

/// Cria o repositório bare de um store local. Pasta inexistente ou vazia: cria. Já bare: nada.
/// Pasta com outras coisas: erro (nunca mistura com arquivos do usuário).
pub fn init_local_store(git: &GitRunner, store: &Path) -> Result<bool> {
    if store.exists() {
        if is_bare_here(git, store)? {
            return Ok(false);
        }
        let empty = std::fs::read_dir(store)
            .map_err(|e| Error::io(store, e))?
            .next()
            .is_none();
        if !empty {
            return Err(Error::InvalidBackend(format!(
                "{} already exists, is not empty and is not a bare repository; choose another folder",
                store.display()
            )));
        }
    }
    // Roda a partir da pasta-mãe do store (criada se preciso), nunca do diretório do processo.
    let parent = store.parent().unwrap_or(store);
    std::fs::create_dir_all(parent).map_err(|e| Error::io(parent, e))?;
    let s = store.to_string_lossy().to_string();
    git.ok(Some(parent), &["init", "--bare", "--quiet", &s])?;
    Ok(true)
}

/// Store compartilhado (D-040): a pasta existe e dá para criar repositórios nela.
pub fn test_store_folder(folder: &Path) -> TestResult {
    if !folder.is_dir() {
        return TestResult {
            status: TestStatus::Error,
            message: format!("the folder {} does not exist", folder.display()),
        };
    }
    let repos = std::fs::read_dir(folder)
        .map(|rd| {
            rd.flatten()
                .filter(|e| {
                    e.file_name()
                        .to_string_lossy()
                        .to_lowercase()
                        .ends_with(".git")
                })
                .count()
        })
        .unwrap_or(0);
    let readonly = std::fs::metadata(folder)
        .map(|m| m.permissions().readonly())
        .unwrap_or(false);
    if readonly {
        return TestResult {
            status: TestStatus::Error,
            message: format!("the folder {} is read-only", folder.display()),
        };
    }
    TestResult {
        status: TestStatus::Ok,
        message: format!(
            "store folder ok: {repos} project repositories; each new project gets its own"
        ),
    }
}

/// Ponteiro de um objeto que não existe em lugar nenhum.
const PROBE_POINTER: &[u8] = b"version https://git-lfs.github.com/spec/v1\n\
oid sha256:0000000000000000000000000000000000000000000000000000000000000001\nsize 1\n";

/// Backend HTTP: pede ao git-lfs um objeto inexistente e classifica a resposta (D-015).
pub fn test_http(git: &GitRunner, tmp_root: &Path, url: &str) -> Result<TestResult> {
    let work = TempDir::new(tmp_root, "probe")?;
    git.ok(Some(work.path()), &["init", "--quiet"])?;
    let cfg = format!("lfs.url={url}");
    let out = git.run_with_input(
        Some(work.path()),
        &["-c", &cfg, "lfs", "smudge"],
        Some(PROBE_POINTER),
    )?;
    if out.success {
        return Ok(TestResult::new(TestStatus::Ok, "the server answered"));
    }
    let (status, message) = classify(&out.stderr);
    Ok(TestResult::new(status, message))
}

/// Classifica a mensagem do git-lfs 3.x num `TestStatus`.
pub fn classify(stderr: &str) -> (TestStatus, String) {
    let lower = stderr.to_lowercase();
    let has = |needles: &[&str]| needles.iter().any(|n| lower.contains(n));
    if has(&["object does not exist", "[404]"]) {
        return (
            TestStatus::Ok,
            "the server answered the Batch API and accepted the access".into(),
        );
    }
    if has(&[
        "credentials for",
        "authorization error",
        "authentication required",
        "could not read username",
        "[401]",
        "[403]",
        "access denied",
    ]) {
        return (
            TestStatus::Auth,
            "the server asked for a credential and there is none saved in the Git credential manager"
                .into(),
        );
    }
    if has(&[
        "dial tcp",
        "no such host",
        "connectex",
        "connection refused",
        "actively refused",
        "i/o timeout",
        "could not resolve",
    ]) {
        return (
            TestStatus::Unreachable,
            format!("could not connect: {}", concise(stderr)),
        );
    }
    (TestStatus::Error, concise(stderr))
}

/// A parte útil da saída do git-lfs: a última linha, sem o prefixo do smudge
/// ("Downloading <unknown file>… batch response: ").
fn concise(stderr: &str) -> String {
    // O git-lfs termina com "Use `git lfs logs last`…"; a causa está nas linhas antes.
    let line = stderr
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("Use `git lfs logs"))
        .rfind(|l| l.contains("batch response") || l.contains("error"))
        .or_else(|| stderr.lines().map(str::trim).rfind(|l| !l.is_empty()))
        .unwrap_or_default();
    let tail = line
        .rsplit("batch response: ")
        .next()
        .unwrap_or(line)
        .trim();
    let mut out: String = tail.chars().take(300).collect();
    if tail.chars().count() > 300 {
        out.push('…');
    }
    if out.is_empty() {
        last_lines(stderr)
    } else {
        out
    }
}

// ---------------------------------------------------------------------------------------------
// Status, plano e migração

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LfsStatus {
    pub lfsconfig: LfsConfigFile,
    /// Backend cadastrado cuja URL é a do `.lfsconfig`.
    pub backend: Option<String>,
    /// A pasta é a raiz de um repositório Git próprio.
    pub git_repo: bool,
    pub objects: usize,
    pub bytes: u64,
}

pub fn status(
    git: &GitRunner,
    dir: &Path,
    find_backend: impl Fn(&str) -> Option<String>,
) -> Result<LfsStatus> {
    let lfsconfig = read_lfsconfig(dir)?;
    let git_repo = is_own_repo(git, dir)?;
    let objs = if git_repo {
        objects(git, dir)?
    } else {
        Vec::new()
    };
    Ok(LfsStatus {
        backend: lfsconfig.url.as_deref().and_then(&find_backend),
        lfsconfig,
        git_repo,
        objects: objs.len(),
        bytes: objs.iter().map(|o| o.size).sum(),
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanAction {
    /// O projeto já usa esta URL.
    Nothing,
    /// Sem objetos para mover: só grava o `.lfsconfig`.
    WriteConfig,
    /// Copia os objetos e confere antes de gravar o `.lfsconfig`.
    Migrate,
}

/// De onde vêm os objetos numa migração.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum Source {
    /// `lfs.url` do `.lfsconfig`.
    Url(String),
    /// Sem `.lfsconfig`: o endpoint padrão do remote `origin` (ex.: GitHub LFS).
    Origin,
    /// Sem origem: só os objetos que já estão no disco.
    LocalOnly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MigrationPlan {
    pub action: PlanAction,
    pub from: Source,
    pub to_url: String,
    pub git_repo: bool,
    pub objects: usize,
    pub bytes: u64,
    /// Objetos referenciados que não estão em `.git/lfs/objects` desta pasta.
    pub local_missing: usize,
}

/// Como a migração obtém os objetos.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub struct MigrateOptions {
    /// Não baixa da origem (ex.: GitHub LFS bloqueado): usa só os objetos já na pasta.
    #[serde(default)]
    pub from_local: bool,
    /// Grava o `.lfsconfig` mesmo com objetos que não estão na pasta nem no destino.
    #[serde(default)]
    pub accept_missing: bool,
}

/// Objeto referenciado que não está na pasta nem no destino.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MissingObject {
    pub oid: String,
    pub size: u64,
    pub name: String,
    /// `false` quando o destino não é um store local e não deu para conferir nele.
    pub dest_checked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StepResult {
    pub step: &'static str,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MigrationOutcome {
    pub plan: MigrationPlan,
    pub steps: Vec<StepResult>,
    /// Conteúdo gravado no `.lfsconfig` (nulo se nada mudou ou se a gravação foi barrada).
    pub lfsconfig: Option<String>,
    /// Modo local: objetos que não estão na pasta nem no destino.
    pub missing: Vec<MissingObject>,
    /// O `.lfsconfig` não foi gravado porque faltam objetos e eles não foram aceitos.
    pub blocked: bool,
}

pub fn plan(git: &GitRunner, dir: &Path, to_url: &str) -> Result<MigrationPlan> {
    progress::phase(
        "planejar",
        "List the LFS objects and see what is missing",
        0,
        0,
    );
    let cfg = read_lfsconfig(dir)?;
    let git_repo = is_own_repo(git, dir)?;
    let objs = if git_repo {
        objects(git, dir)?
    } else {
        Vec::new()
    };
    let local_missing = if objs.is_empty() {
        0
    } else {
        let gd = git_dir(git, dir)?;
        objs.iter()
            .filter(|o| !object_path(&gd, &o.oid).is_file())
            .count()
    };
    let has_origin = git_repo
        && git
            .run(Some(dir), &["remote", "get-url", "origin"])?
            .success;
    let from = match (&cfg.url, has_origin) {
        (Some(u), _) => Source::Url(u.clone()),
        (None, true) => Source::Origin,
        (None, false) => Source::LocalOnly,
    };
    let action = match &from {
        Source::Url(u) if backend::same_url(u, to_url) && !cfg.bom => PlanAction::Nothing,
        _ if objs.is_empty() => PlanAction::WriteConfig,
        _ => PlanAction::Migrate,
    };
    Ok(MigrationPlan {
        action,
        from,
        to_url: to_url.to_string(),
        git_repo,
        objects: objs.len(),
        bytes: objs.iter().map(|o| o.size).sum(),
        local_missing,
    })
}

/// Acompanha a chegada dos objetos num store em pasta (`file://`) durante o `git lfs push`.
fn store_watch(to_url: &str, objs: &[LfsObject]) -> Option<FileWatch> {
    let store = to_url
        .starts_with("file://")
        .then(|| backend::path_from_file_url(to_url))
        .flatten()?;
    FileWatch::start(
        objs.iter()
            .map(|o| (object_path(&store, &o.oid), o.size))
            .collect(),
    )
}

fn fail(step: &str, message: impl Into<String>) -> Error {
    Error::MigrationFailed {
        step: step.to_string(),
        message: message.into(),
    }
}

/// Executa o plano. Em qualquer falha devolve `MigrationFailed` e o `.lfsconfig` fica como
/// estava. Nunca apaga nada na origem, nunca faz commit.
pub fn migrate(
    git: &GitRunner,
    tmp_root: &Path,
    dir: &Path,
    plan: &MigrationPlan,
    opts: MigrateOptions,
) -> Result<MigrationOutcome> {
    let mut steps = Vec::new();
    match plan.action {
        PlanAction::Nothing => {
            return Ok(MigrationOutcome {
                plan: plan.clone(),
                steps,
                lfsconfig: None,
                missing: Vec::new(),
                blocked: false,
            });
        }
        PlanAction::WriteConfig => {}
        PlanAction::Migrate if opts.from_local => {
            let missing = migrate_local(git, dir, plan, &mut steps)?;
            if !missing.is_empty() && !opts.accept_missing {
                steps.push(StepResult {
                    step: "lfsconfig",
                    detail: format!(
                        "not written: {} objects are neither in the folder nor at the destination",
                        missing.len()
                    ),
                });
                return Ok(MigrationOutcome {
                    plan: plan.clone(),
                    steps,
                    lfsconfig: None,
                    missing,
                    blocked: true,
                });
            }
            progress::phase("lfsconfig", "Write the .lfsconfig", 0, 0);
            let text = write_lfsconfig(git, tmp_root, dir, &plan.to_url)
                .map_err(|e| fail("lfsconfig", e.to_string()))?;
            steps.push(StepResult {
                step: "lfsconfig",
                detail: if missing.is_empty() {
                    format!("lfs.url = {}", plan.to_url)
                } else {
                    format!(
                        "lfs.url = {} ({} missing objects accepted)",
                        plan.to_url,
                        missing.len()
                    )
                },
            });
            return Ok(MigrationOutcome {
                plan: plan.clone(),
                steps,
                lfsconfig: Some(text),
                missing,
                blocked: false,
            });
        }
        PlanAction::Migrate => {
            // 0. Destino local precisa ser bare exatamente no caminho (D-012); senão o git-lfs
            //    gravaria no repositório da pasta-mãe.
            if let Some(store) = plan
                .to_url
                .starts_with("file://")
                .then(|| backend::path_from_file_url(&plan.to_url))
                .flatten()
            {
                let t = test_local(git, &store)?;
                if t.status != TestStatus::Ok {
                    return Err(fail("destino", t.message));
                }
            }

            progress::phase("listar", "List the LFS objects in the history", 0, 0);
            let objs = objects(git, dir).map_err(|e| fail("listar", e.to_string()))?;
            let total: u64 = objs.iter().map(|o| o.size).sum();
            let n = objs.len() as u64;
            let gd = git_dir(git, dir)?;
            // Ignora filtros de fetch do usuário: a migração precisa de todos os objetos.
            let no_filter = ["-c", "lfs.fetchinclude=", "-c", "lfs.fetchexclude="];

            // 1. Baixar tudo da origem.
            let from_cfg;
            let mut args: Vec<&str> = no_filter.to_vec();
            match &plan.from {
                Source::Url(u) => {
                    from_cfg = format!("lfs.url={u}");
                    args.extend(["-c", &from_cfg, "lfs", "fetch", "--all", u.as_str()]);
                }
                Source::Origin => args.extend(["lfs", "fetch", "--all", "origin"]),
                Source::LocalOnly => args.clear(),
            }
            if plan.local_missing == 0 && !args.is_empty() {
                // Tudo já está na pasta: não depende da origem (que pode estar bloqueada).
                args.clear();
                steps.push(StepResult {
                    step: "origem",
                    detail: "all objects are already in the folder: source not queried".into(),
                });
            } else if args.is_empty() {
                steps.push(StepResult {
                    step: "origem",
                    detail: "no remote source: uses the objects already on disk".into(),
                });
            } else {
                progress::phase("fetch", "Download the objects from the source", n, total);
                let watch = FileWatch::start(
                    objs.iter()
                        .map(|o| (object_path(&gd, &o.oid), o.size))
                        .collect(),
                );
                let out = git.run(Some(dir), &args)?;
                drop(watch);
                if !out.success {
                    return Err(fail(
                        "fetch",
                        format!("{}: {}", describe(&args), last_lines(&out.stderr)),
                    ));
                }
                steps.push(StepResult {
                    step: "fetch",
                    detail: format!("{} objects downloaded from the source", objs.len()),
                });
            }

            // 2. Conferir SHA-256 local.
            progress::phase(
                "conferir_local",
                "Verify the SHA-256 in the folder",
                n,
                total,
            );
            verify_objects(&gd, &objs).map_err(|m| fail("conferir_local", m))?;
            steps.push(StepResult {
                step: "conferir_local",
                detail: format!("SHA-256 of {} objects verified on disk", objs.len()),
            });

            // 3. Enviar tudo para o destino.
            let to_cfg = format!("lfs.url={}", plan.to_url);
            let push = ["-c", &to_cfg, "lfs", "push", "--all", plan.to_url.as_str()];
            progress::phase("push", "Send to the destination", n, total);
            let watch = store_watch(&plan.to_url, &objs);
            let out = git.run(Some(dir), &push)?;
            drop(watch);
            if !out.success {
                return Err(fail(
                    "push",
                    format!("{}: {}", describe(&push), last_lines(&out.stderr)),
                ));
            }
            steps.push(StepResult {
                step: "push",
                detail: format!("{} objects sent to the destination", objs.len()),
            });

            // 4. Baixar do destino num clone sem alternates e conferir de novo.
            progress::phase("clonar", "Prepare the check at the destination", 0, 0);
            let work = TempDir::new(tmp_root, "verify")?;
            let mirror = work.path().join("mirror.git");
            let src = dir.to_string_lossy().to_string();
            let dst = mirror.to_string_lossy().to_string();
            git.ok(
                Some(work.path()),
                &["clone", "--mirror", "--no-local", "--quiet", &src, &dst],
            )
            .map_err(|e| fail("conferir_destino", e.to_string()))?;
            let mut fetch: Vec<&str> = no_filter.to_vec();
            fetch.extend(["-c", &to_cfg, "lfs", "fetch", "--all", plan.to_url.as_str()]);
            let mirror_gd = mirror.clone();
            progress::phase(
                "baixar_destino",
                "Download again from the destination",
                n,
                total,
            );
            let watch = FileWatch::start(
                objs.iter()
                    .map(|o| (object_path(&mirror_gd, &o.oid), o.size))
                    .collect(),
            );
            let out = git.run(Some(&mirror), &fetch)?;
            drop(watch);
            if !out.success {
                return Err(fail(
                    "conferir_destino",
                    format!(
                        "the destination did not return every object: {}",
                        last_lines(&out.stderr)
                    ),
                ));
            }
            progress::phase(
                "conferir_destino",
                "Verify the SHA-256 of what came from the destination",
                n,
                total,
            );
            verify_objects(&git_dir(git, &mirror)?, &objs)
                .map_err(|m| fail("conferir_destino", format!("at the destination, {m}")))?;
            steps.push(StepResult {
                step: "conferir_destino",
                detail: format!(
                    "{} objects downloaded again from the destination and verified by SHA-256",
                    objs.len()
                ),
            });
        }
    }

    // 5. Só agora o .lfsconfig.
    progress::phase("lfsconfig", "Write the .lfsconfig", 0, 0);
    let text = write_lfsconfig(git, tmp_root, dir, &plan.to_url)
        .map_err(|e| fail("lfsconfig", e.to_string()))?;
    steps.push(StepResult {
        step: "lfsconfig",
        detail: format!("lfs.url = {}", plan.to_url),
    });
    Ok(MigrationOutcome {
        plan: plan.clone(),
        steps,
        lfsconfig: Some(text),
        missing: Vec::new(),
        blocked: false,
    })
}

/// Migração "a partir dos objetos locais": não toca na origem. Envia ao destino o que está na
/// pasta, confere e devolve o que falta (nem na pasta nem no destino).
fn migrate_local(
    git: &GitRunner,
    dir: &Path,
    plan: &MigrationPlan,
    steps: &mut Vec<StepResult>,
) -> Result<Vec<MissingObject>> {
    let store = plan
        .to_url
        .starts_with("file://")
        .then(|| backend::path_from_file_url(&plan.to_url))
        .flatten();
    if let Some(store) = &store {
        let t = test_local(git, store)?;
        if t.status != TestStatus::Ok {
            return Err(fail("destino", t.message));
        }
    }
    progress::phase("listar", "List the LFS objects in the history", 0, 0);
    let objs = objects(git, dir).map_err(|e| fail("listar", e.to_string()))?;
    let gd = git_dir(git, dir)?;
    let (present, absent): (Vec<LfsObject>, Vec<LfsObject>) = objs
        .into_iter()
        .partition(|o| object_path(&gd, &o.oid).is_file());
    let total: u64 = present.iter().map(|o| o.size).sum();
    let n = present.len() as u64;
    if !absent.is_empty() {
        progress::info(format!(
            "{} objects in the history are not in the folder (only at the source)",
            absent.len()
        ));
    }
    steps.push(StepResult {
        step: "origem",
        detail: format!(
            "source not queried: {} objects in the folder, {} not in it",
            present.len(),
            absent.len()
        ),
    });

    progress::phase(
        "conferir_local",
        "Verify the SHA-256 in the folder",
        n,
        total,
    );
    verify_objects(&gd, &present).map_err(|m| fail("conferir_local", m))?;
    steps.push(StepResult {
        step: "conferir_local",
        detail: format!(
            "SHA-256 of {} objects verified in the folder",
            present.len()
        ),
    });

    if !present.is_empty() {
        let to_cfg = format!("lfs.url={}", plan.to_url);
        let push = [
            "-c",
            &to_cfg,
            "-c",
            "lfs.allowincompletepush=true",
            "lfs",
            "push",
            "--all",
            plan.to_url.as_str(),
        ];
        progress::phase("push", "Send to the destination", n, total);
        let watch = store_watch(&plan.to_url, &present);
        let out = git.run(Some(dir), &push)?;
        drop(watch);
        if !out.success {
            return Err(fail(
                "push",
                format!("{}: {}", describe(&push), last_lines(&out.stderr)),
            ));
        }
    }
    steps.push(StepResult {
        step: "push",
        detail: format!("{} objects sent to the destination", present.len()),
    });

    match &store {
        Some(store) => {
            progress::phase(
                "conferir_store",
                "Verify the SHA-256 in the destination store",
                n,
                total,
            );
            verify_objects(store, &present)
                .map_err(|m| fail("conferir_store", format!("at the destination, {m}")))?;
            steps.push(StepResult {
                step: "conferir_store",
                detail: format!(
                    "{} objects verified by SHA-256 in the destination store",
                    present.len()
                ),
            });
        }
        None => steps.push(StepResult {
            step: "conferir_store",
            detail:
                "the destination is not a local store: the server confirmed the upload; run the \
                     integrity check afterwards"
                    .into(),
        }),
    }

    Ok(absent
        .into_iter()
        .filter(|o| {
            store
                .as_ref()
                .is_none_or(|s| !object_path(s, &o.oid).is_file())
        })
        .map(|o| MissingObject {
            dest_checked: store.is_some(),
            oid: o.oid,
            size: o.size,
            name: o.name,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    #[test]
    fn mensagem_de_conexao_e_curta() {
        let stderr = "Downloading <unknown file> (1 B)\nError downloading object: <unknown file> (0000000): Smudge error: Error downloading <unknown file> (0000000000000000000000000000000000000000000000000000000000000001): batch response: Post \"http://127.0.0.1:9/lfs/objects/batch\": dial tcp 127.0.0.1:9: connectex: No connection could be made because the target machine actively refused it.\nUse `git lfs logs last` to view the log.\n";
        let (status, msg) = classify(stderr);
        assert_eq!(status, TestStatus::Unreachable);
        assert_eq!(
            msg,
            "could not connect: Post \"http://127.0.0.1:9/lfs/objects/batch\": dial tcp 127.0.0.1:9: connectex: No connection could be made because the target machine actively refused it."
        );
    }

    use super::*;
    use crate::testutil::{TestGit, temp_dir};

    #[test]
    fn le_url_em_formatos_variados() {
        assert_eq!(
            parse_lfs_url("[lfs]\n\turl = file:///X:/x.git\n").as_deref(),
            Some("file:///X:/x.git")
        );
        assert_eq!(
            parse_lfs_url("[LFS]\nURL=\"https://a/b c\" ; nota\n").as_deref(),
            Some("https://a/b c")
        );
        assert_eq!(
            parse_lfs_url("[lfs]\nurl = https://a # comentário\n").as_deref(),
            Some("https://a")
        );
        assert_eq!(parse_lfs_url("[core]\nurl = x\n"), None);
        assert_eq!(
            parse_lfs_url("[lfs]\nurl = a\n[lfs]\nurl = b\n").as_deref(),
            Some("b")
        );
        assert_eq!(parse_lfs_url(""), None);
    }

    #[test]
    fn grava_lfsconfig_sem_bom_e_mantem_outras_chaves() {
        let d = temp_dir();
        let tg = TestGit::new(d.path());
        let proj = d.path().join("proj");
        std::fs::create_dir_all(&proj).unwrap();
        let mut bytes = b"\xEF\xBB\xBF".to_vec();
        bytes.extend_from_slice(b"[lfs]\r\n\turl = https://velho\r\n\tlocksverify = false\r\n");
        std::fs::write(proj.join(LFSCONFIG), bytes).unwrap();
        assert!(read_lfsconfig(&proj).unwrap().bom);

        write_lfsconfig(
            &tg.runner,
            &d.path().join("tmp"),
            &proj,
            "file:///X:/novo.git",
        )
        .unwrap();
        let raw = std::fs::read(proj.join(LFSCONFIG)).unwrap();
        assert!(!raw.starts_with(b"\xEF\xBB\xBF"));
        assert!(!raw.contains(&b'\r'));
        let f = read_lfsconfig(&proj).unwrap();
        assert_eq!(f.url.as_deref(), Some("file:///X:/novo.git"));
        assert!(f.text.unwrap().contains("locksverify = false"));
        assert!(!proj.join(".lfsconfig.axp-tmp").exists());
        // A cópia de trabalho foi apagada.
        assert_eq!(std::fs::read_dir(d.path().join("tmp")).unwrap().count(), 0);
    }

    #[test]
    fn classifica_mensagens_do_git_lfs() {
        let c = |s| classify(s).0;
        assert_eq!(
            c("... Object does not exist: [404] Object does not exist"),
            TestStatus::Ok
        );
        assert_eq!(
            c("batch response: Git credentials for http://x not found."),
            TestStatus::Auth
        );
        assert_eq!(
            c("dial tcp 127.0.0.1:9: connectex: No connection could be made"),
            TestStatus::Unreachable
        );
        assert_eq!(
            c("Fatal error: Server error: http://x/objects/batch"),
            TestStatus::Error
        );
    }

    #[test]
    fn store_local_precisa_ser_bare() {
        let d = temp_dir();
        let tg = TestGit::new(d.path());
        let store = d.path().join("store.git");
        assert_eq!(
            test_local(&tg.runner, &store).unwrap().status,
            TestStatus::Missing
        );

        // Pasta comum (dentro do repositório do AxChemy, no caso dos testes): recusada.
        std::fs::create_dir_all(&store).unwrap();
        assert_eq!(
            test_local(&tg.runner, &store).unwrap().status,
            TestStatus::NotBare
        );

        assert!(init_local_store(&tg.runner, &store).unwrap());
        assert!(!init_local_store(&tg.runner, &store).unwrap());
        let r = test_local(&tg.runner, &store).unwrap();
        assert_eq!(r.status, TestStatus::Ok, "{}", r.message);
        // A sonda de escrita não deixa arquivo para trás.
        assert_eq!(std::fs::read_dir(store.join("lfs/tmp")).unwrap().count(), 0);

        let cheia = d.path().join("cheia");
        std::fs::create_dir_all(&cheia).unwrap();
        std::fs::write(cheia.join("x.txt"), "x").unwrap();
        assert_eq!(
            init_local_store(&tg.runner, &cheia).unwrap_err().code(),
            "invalid_backend"
        );
    }

    /// GitHub LFS bloqueado: origem inacessível, commits e objetos só na pasta.
    #[test]
    fn migra_a_partir_dos_objetos_locais() {
        let d = temp_dir();
        let tg = TestGit::new(d.path());
        let a = tg.bare(&d.path().join("A.git"));
        let b = tg.bare(&d.path().join("B.git"));
        let url_b = backend::file_url(&b);
        let proj = tg.lfs_repo(
            &d.path().join("proj"),
            &backend::file_url(&a),
            &[("a.bin", 3000), ("b.bin", 5000)],
        );
        let g = |args: &[&str]| tg.runner.ok(Some(&proj), args).unwrap();
        // A origem passa a ser um servidor inacessível; um commit novo só existe aqui.
        let blocked = "http://127.0.0.1:9/bloqueado.git/info/lfs";
        std::fs::write(proj.join(LFSCONFIG), format!("[lfs]\n\turl = {blocked}\n")).unwrap();
        std::fs::write(proj.join("c.bin"), "novo ".repeat(800)).unwrap();
        g(&["add", "-A"]);
        g(&["commit", "--quiet", "-m", "pendente"]);
        // Um objeto antigo só existia na origem.
        let gd = git_dir(&tg.runner, &proj).unwrap();
        let objs = objects(&tg.runner, &proj).unwrap();
        let lost = objs.iter().find(|o| o.name == "a.bin").unwrap().oid.clone();
        tg.remove_object(&gd, &lost);
        let before = std::fs::read(proj.join(LFSCONFIG)).unwrap();

        let p = plan(&tg.runner, &proj, &url_b).unwrap();
        assert_eq!(
            (p.action, p.objects, p.local_missing),
            (PlanAction::Migrate, 3, 1)
        );
        // O modo normal tenta a origem e para no fetch.
        let tmp = d.path().join("tmp");
        let err = migrate(&tg.runner, &tmp, &proj, &p, MigrateOptions::default()).unwrap_err();
        assert!(err.to_string().contains("fetch"), "{err}");

        let local = MigrateOptions {
            from_local: true,
            accept_missing: false,
        };
        let out = migrate(&tg.runner, &tmp, &proj, &p, local).unwrap();
        assert!(out.blocked && out.lfsconfig.is_none());
        assert_eq!(out.missing.len(), 1);
        assert_eq!(
            (out.missing[0].oid.as_str(), out.missing[0].name.as_str()),
            (lost.as_str(), "a.bin")
        );
        assert!(out.missing[0].dest_checked);
        assert_eq!(
            std::fs::read(proj.join(LFSCONFIG)).unwrap(),
            before,
            "não grava"
        );
        // Os dois objetos da pasta já estão no destino e conferidos.
        assert_eq!(tg.store_objects(&b).len(), 2);

        let out = migrate(
            &tg.runner,
            &tmp,
            &proj,
            &p,
            MigrateOptions {
                from_local: true,
                accept_missing: true,
            },
        )
        .unwrap();
        assert!(!out.blocked && out.lfsconfig.is_some());
        assert_eq!(out.missing.len(), 1);
        assert_eq!(
            read_lfsconfig(&proj).unwrap().url.as_deref(),
            Some(url_b.as_str())
        );

        // Se o objeto chegar ao destino por outro caminho, ele deixa de faltar.
        let mut src = std::fs::File::open(object_path(&a, &lost)).unwrap();
        let dst = object_path(&b, &lost);
        std::fs::create_dir_all(dst.parent().unwrap()).unwrap();
        std::io::copy(&mut src, &mut std::fs::File::create(&dst).unwrap()).unwrap();
        let p = plan(&tg.runner, &proj, &backend::file_url(&b)).unwrap();
        assert_eq!(p.action, PlanAction::Nothing);
    }

    #[test]
    fn migra_entre_dois_stores_e_confere() {
        let d = temp_dir();
        let tg = TestGit::new(d.path());
        let a = tg.bare(&d.path().join("A.git"));
        let b = tg.bare(&d.path().join("B com espaço.git"));
        let url_a = backend::file_url(&a);
        let url_b = backend::file_url(&b);
        let proj = tg.lfs_repo(
            &d.path().join("proj"),
            &url_a,
            &[("a.bin", 3000), ("b.bin", 5000)],
        );
        let before_a = tg.store_objects(&a);
        assert_eq!(before_a.len(), 2);

        let st = status(&tg.runner, &proj, |_| None).unwrap();
        assert!(st.git_repo);
        assert_eq!((st.objects, st.bytes), (2, 8000));
        assert_eq!(st.lfsconfig.url.as_deref(), Some(url_a.as_str()));

        let p = plan(&tg.runner, &proj, &url_b).unwrap();
        assert_eq!(p.action, PlanAction::Migrate);
        assert_eq!(p.from, Source::Url(url_a.clone()));
        // O plano não transfere nada.
        assert!(tg.store_objects(&b).is_empty());

        let tmp = d.path().join("tmp");
        let out = migrate(&tg.runner, &tmp, &proj, &p, MigrateOptions::default()).unwrap();
        let names: Vec<_> = out.steps.iter().map(|s| s.step).collect();
        assert_eq!(
            names,
            [
                "origem",
                "conferir_local",
                "push",
                "conferir_destino",
                "lfsconfig"
            ]
        );
        assert_eq!(tg.store_objects(&b), before_a);
        assert_eq!(tg.store_objects(&a), before_a, "a origem continua intacta");
        assert_eq!(
            read_lfsconfig(&proj).unwrap().url.as_deref(),
            Some(url_b.as_str())
        );
        assert_eq!(
            std::fs::read_dir(&tmp).unwrap().count(),
            0,
            "clone de conferência apagado"
        );

        // De novo para o mesmo destino: nada a fazer.
        assert_eq!(
            plan(&tg.runner, &proj, &url_b).unwrap().action,
            PlanAction::Nothing
        );
    }

    #[test]
    fn falha_na_origem_nao_muda_lfsconfig() {
        let d = temp_dir();
        let tg = TestGit::new(d.path());
        let a = tg.bare(&d.path().join("A.git"));
        let b = tg.bare(&d.path().join("B.git"));
        let url_a = backend::file_url(&a);
        let proj = tg.lfs_repo(
            &d.path().join("proj"),
            &url_a,
            &[("a.bin", 1000), ("b.bin", 2000)],
        );
        // Some um objeto da origem, da cópia local e da árvore de trabalho: ninguém mais tem.
        // (Só tirar de .git/lfs não basta: o git re-hasheia o arquivo da árvore e o filtro
        // clean do LFS recria o objeto.)
        let gone = objects(&tg.runner, &proj).unwrap().remove(0);
        tg.remove_object(&a, &gone.oid);
        tg.remove_object(&git_dir(&tg.runner, &proj).unwrap(), &gone.oid);
        std::fs::remove_file(proj.join(&gone.name)).unwrap();

        let before = std::fs::read(proj.join(LFSCONFIG)).unwrap();
        let p = plan(&tg.runner, &proj, &backend::file_url(&b)).unwrap();
        let err = migrate(
            &tg.runner,
            &d.path().join("tmp"),
            &proj,
            &p,
            MigrateOptions::default(),
        )
        .unwrap_err();
        assert_eq!(err.code(), "migration_failed");
        assert!(err.to_string().contains("fetch"), "{err}");
        assert_eq!(std::fs::read(proj.join(LFSCONFIG)).unwrap(), before);
    }

    #[test]
    fn destino_local_que_nao_e_bare_e_recusado_antes_de_enviar() {
        let d = temp_dir();
        let tg = TestGit::new(d.path());
        let a = tg.bare(&d.path().join("A.git"));
        let proj = tg.lfs_repo(
            &d.path().join("proj"),
            &backend::file_url(&a),
            &[("a.bin", 1000)],
        );
        let before = std::fs::read(proj.join(LFSCONFIG)).unwrap();
        for target in [d.path().join("nao-existe.git"), d.path().join("comum")] {
            if target.ends_with("comum") {
                std::fs::create_dir_all(&target).unwrap();
            }
            let p = plan(&tg.runner, &proj, &backend::file_url(&target)).unwrap();
            let err = migrate(
                &tg.runner,
                &d.path().join("tmp"),
                &proj,
                &p,
                MigrateOptions::default(),
            )
            .unwrap_err();
            assert!(err.to_string().contains("'destino'"), "{err}");
        }
        assert_eq!(std::fs::read(proj.join(LFSCONFIG)).unwrap(), before);
        // Nenhum objeto foi parar no .git do repositório que contém target/. A pasta
        // `.git/lfs` vazia pode existir: o hook `post-commit` do git-lfs a cria a cada commit.
        let root_objects =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.git/lfs/objects");
        let leaked = std::fs::read_dir(&root_objects)
            .map(|mut it| it.next().is_some())
            .unwrap_or(false);
        assert!(!leaked, "objetos vazaram para {}", root_objects.display());
    }

    #[test]
    fn conferencia_acusa_objeto_corrompido() {
        let d = temp_dir();
        let gd = d.path().join("gd");
        let data = b"conteudo";
        let oid = {
            let p = d.path().join("x");
            std::fs::write(&p, data).unwrap();
            sha256_file(&p).unwrap()
        };
        let obj = LfsObject {
            oid: oid.clone(),
            size: 8,
            name: "x.bin".into(),
        };
        let path = object_path(&gd, &oid);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, data).unwrap();
        assert!(verify_objects(&gd, std::slice::from_ref(&obj)).is_ok());
        std::fs::write(&path, b"outra coisa").unwrap();
        assert!(
            verify_objects(&gd, std::slice::from_ref(&obj))
                .unwrap_err()
                .contains("corrupt")
        );
        std::fs::remove_file(&path).unwrap();
        assert!(
            verify_objects(&gd, &[obj])
                .unwrap_err()
                .contains("was not found")
        );
    }

    #[test]
    fn projeto_sem_objetos_so_grava_lfsconfig() {
        let d = temp_dir();
        let tg = TestGit::new(d.path());
        let b = tg.bare(&d.path().join("B.git"));
        let proj = d.path().join("vazio");
        std::fs::create_dir_all(&proj).unwrap();
        tg.runner.ok(Some(&proj), &["init", "--quiet"]).unwrap();
        let p = plan(&tg.runner, &proj, &backend::file_url(&b)).unwrap();
        assert_eq!(p.action, PlanAction::WriteConfig);
        assert_eq!(p.from, Source::LocalOnly);
        let out = migrate(
            &tg.runner,
            &d.path().join("tmp"),
            &proj,
            &p,
            MigrateOptions::default(),
        )
        .unwrap();
        assert_eq!(out.steps.len(), 1);
        assert!(out.lfsconfig.unwrap().contains("url = file:///"));
    }

    /// Servidor Batch API falso em 127.0.0.1 (porta livre), que responde sempre igual.
    fn fake_batch_server(status: u16, body: &'static str) -> String {
        use std::io::{BufRead, BufReader, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut len = 0usize;
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                        break;
                    }
                    if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                        len = v.trim().parse().unwrap_or(0);
                    }
                }
                let mut buf = vec![0u8; len];
                let _ = std::io::Read::read_exact(&mut reader, &mut buf);
                let mut s = stream;
                let _ = write!(
                    s,
                    "HTTP/1.1 {status} X\r\nContent-Type: application/vnd.git-lfs+json\r\n\
                     LFS-Authenticate: Basic realm=\"x\"\r\nContent-Length: {}\r\n\
                     Connection: close\r\n\r\n{body}",
                    body.len()
                );
            }
        });
        format!("http://127.0.0.1:{port}/meujogo.git/info/lfs")
    }

    #[test]
    fn teste_http_ok_credencial_e_fora_do_ar() {
        let d = temp_dir();
        let tg = TestGit::new(d.path());
        let tmp = d.path().join("tmp");

        let ok = fake_batch_server(
            200,
            r#"{"transfer":"basic","objects":[{"oid":"0000000000000000000000000000000000000000000000000000000000000001","size":1,"error":{"code":404,"message":"Object does not exist"}}]}"#,
        );
        let r = test_http(&tg.runner, &tmp, &ok).unwrap();
        assert_eq!(r.status, TestStatus::Ok, "{}", r.message);

        let auth = fake_batch_server(401, r#"{"message":"Credenciais exigidas"}"#);
        let r = test_http(&tg.runner, &tmp, &auth).unwrap();
        assert_eq!(r.status, TestStatus::Auth, "{}", r.message);

        // Porta que acabou de ser liberada: ninguém escuta.
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let r = test_http(&tg.runner, &tmp, &format!("http://127.0.0.1:{port}/x")).unwrap();
        assert_eq!(r.status, TestStatus::Unreachable, "{}", r.message);

        // As pastas de sonda foram apagadas.
        assert_eq!(std::fs::read_dir(&tmp).unwrap().count(), 0);
    }

    #[test]
    fn subpasta_de_outro_repositorio_nao_conta_como_repo() {
        let d = temp_dir();
        let tg = TestGit::new(d.path());
        // Projeto numa subpasta de outro repositório (como os exemplos em target/, dentro do
        // repositório do AxChemy): não conta como repositório próprio.
        let outer = d.path().join("outer");
        let sub = outer.join("Jogo");
        std::fs::create_dir_all(&sub).unwrap();
        tg.runner.ok(Some(&outer), &["init", "--quiet"]).unwrap();
        assert!(is_own_repo(&tg.runner, &outer).unwrap());
        assert!(!is_own_repo(&tg.runner, &sub).unwrap());
    }
}
