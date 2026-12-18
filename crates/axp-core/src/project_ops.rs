//! Ações da tela do projeto (spec 009): verificar integridade, sincronizar o LFS, histórico,
//! restaurar uma versão em pasta nova e instruções para agentes. Tudo síncrono sobre o
//! `GitRunner`; o serviço chama em `blocking`.
//!
//! Segurança (princípios V e IX): verificar e o plano de sincronização só leem; sincronizar só
//! envia objetos LFS ao backend (nunca pull, reset, checkout ou commit na pasta do projeto);
//! restaurar só escreve numa pasta nova ou vazia, fora do projeto, e nunca apaga nada.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::backend;
use crate::error::{Error, Result};
use crate::git::{GitRunner, describe, last_lines};
use crate::lfs::{self, LfsObject};
use crate::progress;
use crate::project::{Project, ProjectKind};

/// Quantos problemas a lista mostra; o total fica nos contadores.
const MAX_PROBLEMS: usize = 50;

fn human(bytes: u64) -> String {
    crate::remote::human(bytes)
}

fn need_repo(git: &GitRunner, dir: &Path) -> Result<()> {
    if lfs::is_own_repo(git, dir)? {
        Ok(())
    } else {
        Err(Error::NotAGitRepo(dir.to_path_buf()))
    }
}

/// Pasta do store quando o `lfs.url` é `file://` (bare local).
fn local_store(url: Option<&str>) -> Option<PathBuf> {
    url.filter(|u| u.starts_with("file://"))
        .and_then(backend::path_from_file_url)
}

// ---------------------------------------------------------------------------------------------
// Verificar integridade (só leitura)

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IntegrityReport {
    pub lfs_url: Option<String>,
    /// Objetos referenciados por qualquer branch ou tag.
    pub objects: usize,
    pub bytes: u64,
    /// Presentes no `.git/lfs` do projeto.
    pub local_present: usize,
    /// Ausentes no projeto (normal para versões antigas se estiverem no backend).
    pub local_missing: usize,
    /// SHA-256 conferido nos objetos presentes.
    pub sha_checked: bool,
    /// Presentes, mas com SHA-256 diferente do OID.
    pub corrupt: usize,
    /// O backend foi conferido (só stores locais `file://`).
    pub store_checked: bool,
    /// Ausentes no backend (enviar com Sincronizar, se estiverem no projeto).
    pub store_missing: usize,
    /// Ausentes no projeto e no backend: perdidos.
    pub lost: usize,
    /// Ponteiros com problema (`git lfs fsck --pointers --dry-run`).
    pub pointer_problems: usize,
    /// Arquivos da versão atual que estão só como ponteiro na pasta.
    pub not_checked_out: usize,
    /// Primeiros problemas, em texto.
    pub problems: Vec<String>,
    pub notes: Vec<String>,
    pub ok: bool,
    pub summary: String,
}

/// Confere objetos LFS, ponteiros e (store local) o backend. Não altera nada: o `fsck` roda com
/// `--dry-run` e as leituras de status não pegam locks.
pub fn check_integrity(
    git: &GitRunner,
    dir: &Path,
    lfs_url: Option<&str>,
    sha: bool,
) -> Result<IntegrityReport> {
    need_repo(git, dir)?;
    progress::phase("listar", "List the LFS objects in the history", 0, 0);
    let objs = lfs::objects(git, dir)?;
    let gd = lfs::git_dir(git, dir)?;
    let store = local_store(lfs_url);
    progress::phase(
        "conferir",
        if sha {
            "Verify the SHA-256 of each object"
        } else {
            "Check that each object exists"
        },
        objs.len() as u64,
        objs.iter().map(|o| o.size).sum(),
    );
    let mut problems = Vec::new();
    let mut notes = Vec::new();
    let mut push = |p: String| {
        if problems.len() < MAX_PROBLEMS {
            problems.push(p);
        }
    };

    let (mut present, mut missing, mut corrupt) = (0, 0, 0);
    let (mut store_missing, mut lost) = (0, 0);
    for o in &objs {
        progress::add(1, o.size);
        let path = lfs::object_path(&gd, &o.oid);
        let here = path.is_file();
        if here {
            present += 1;
            if sha && lfs::sha256_file(&path)? != o.oid {
                corrupt += 1;
                push(format!(
                    "corrupt in the project: {} ({})",
                    o.name,
                    lfs::short(&o.oid)
                ));
            }
        } else {
            missing += 1;
        }
        if let Some(s) = &store {
            let there = lfs::object_path(s, &o.oid).is_file();
            if !there {
                store_missing += 1;
                if here {
                    push(format!(
                        "missing in the backend (send it with Sync): {} ({})",
                        o.name,
                        lfs::short(&o.oid)
                    ));
                } else {
                    lost += 1;
                    push(format!(
                        "neither in the project nor in the backend: {} ({})",
                        o.name,
                        lfs::short(&o.oid)
                    ));
                }
            }
        }
    }

    // Ponteiros: --dry-run nunca move nada para .git/lfs/bad.
    progress::phase("ponteiros", "Check the pointers (git lfs fsck)", 0, 0);
    let fsck = git.run(Some(dir), &["lfs", "fsck", "--pointers", "--dry-run"])?;
    let mut pointer_problems = 0;
    for line in fsck.stdout.lines().chain(fsck.stderr.lines()) {
        let l = line.trim();
        if l.starts_with("pointer:") {
            pointer_problems += 1;
            push(format!(
                "pointer: {}",
                l.trim_start_matches("pointer:").trim()
            ));
        }
    }
    if !fsck.success && pointer_problems == 0 {
        notes.push(format!(
            "git lfs fsck --pointers did not run: {}",
            last_lines(&fsck.stderr)
        ));
    }

    // Arquivos da versão atual ainda como ponteiro (sem `git lfs pull`).
    let not_checked_out = head_not_checked_out(git, dir).unwrap_or_else(|m| {
        notes.push(m);
        0
    });

    if store.is_none() {
        notes.push(match lfs_url {
            Some(u) => format!("remote backend ({u}): the server is checked when sending (Sync)"),
            None => "no .lfsconfig: the project has no LFS backend from the app".into(),
        });
    }
    if !sha {
        notes.push("quick check: SHA-256 not computed".into());
    }
    if missing > 0 && store.is_some() && lost == 0 {
        notes.push(format!(
            "{missing} objects are only in the backend (normal for old versions)"
        ));
    }

    let ok = corrupt == 0
        && lost == 0
        && store_missing == 0
        && pointer_problems == 0
        && (store.is_some() || missing == 0);
    let summary = if ok {
        format!(
            "{} objects ({}) verified{}; no problems",
            objs.len(),
            human(objs.iter().map(|o| o.size).sum()),
            if sha { " by SHA-256" } else { "" }
        )
    } else {
        let mut parts = Vec::new();
        if corrupt > 0 {
            parts.push(format!("{corrupt} corrupt"));
        }
        if lost > 0 {
            parts.push(format!("{lost} lost"));
        }
        if store_missing > lost {
            parts.push(format!("{} missing in the backend", store_missing - lost));
        }
        if store.is_none() && missing > 0 {
            parts.push(format!("{missing} missing in the project"));
        }
        if pointer_problems > 0 {
            parts.push(format!("{pointer_problems} pointers with problems"));
        }
        format!("{} objects: {}", objs.len(), parts.join(", "))
    };
    Ok(IntegrityReport {
        lfs_url: lfs_url.map(str::to_string),
        objects: objs.len(),
        bytes: objs.iter().map(|o| o.size).sum(),
        local_present: present,
        local_missing: missing,
        sha_checked: sha,
        corrupt,
        store_checked: store.is_some(),
        store_missing,
        lost,
        pointer_problems,
        not_checked_out,
        problems,
        notes,
        ok,
        summary,
    })
}

fn head_not_checked_out(git: &GitRunner, dir: &Path) -> std::result::Result<usize, String> {
    let has_head = git
        .run(Some(dir), &["rev-parse", "--verify", "--quiet", "HEAD"])
        .map(|o| o.success)
        .unwrap_or(false);
    if !has_head {
        return Ok(0);
    }
    let out = git
        .ok(Some(dir), &["lfs", "ls-files", "--json"])
        .map_err(|e| e.to_string())?;
    #[derive(serde::Deserialize)]
    struct Listing {
        #[serde(default)]
        files: Option<Vec<Entry>>,
    }
    #[derive(serde::Deserialize)]
    struct Entry {
        #[serde(default)]
        checkout: Option<bool>,
    }
    let l: Listing = serde_json::from_str(out.trim())
        .map_err(|e| format!("git lfs ls-files --json: unexpected output: {e}"))?;
    Ok(l.files
        .unwrap_or_default()
        .iter()
        .filter(|f| f.checkout == Some(false))
        .count())
}

// ---------------------------------------------------------------------------------------------
// Sincronizar: enviar objetos LFS ao backend (nada na árvore de trabalho)

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SyncPlan {
    pub lfs_url: String,
    /// Objetos presentes no projeto.
    pub local_objects: usize,
    /// Que faltam no backend (só stores locais; `None` = o servidor decide no envio).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_push: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_push_bytes: Option<u64>,
    /// Estado do código (só leitura; o app não faz pull nem push do código).
    pub code: CodeStatus,
    /// O que Sincronizar faz, em ordem.
    pub steps: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CodeStatus {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upstream: Option<String>,
    /// Commits locais que ainda não estão no remoto.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ahead: Option<u32>,
    /// Commits do remoto que ainda não estão aqui (pela última busca).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub behind: Option<u32>,
    /// Arquivos alterados e não commitados.
    pub changed_files: usize,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SyncOutcome {
    pub plan: SyncPlan,
    pub pushed: usize,
    /// Conferido no store depois do envio (store local).
    pub verified: bool,
    pub message: String,
}

pub fn code_status(git: &GitRunner, dir: &Path) -> CodeStatus {
    let read = |args: &[&str]| {
        git.ok(Some(dir), args)
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    };
    let branch = read(&["symbolic-ref", "--quiet", "--short", "HEAD"]);
    let upstream = read(&[
        "rev-parse",
        "--abbrev-ref",
        "--symbolic-full-name",
        "@{upstream}",
    ]);
    let (ahead, behind) = match upstream
        .as_ref()
        .and_then(|_| read(&["rev-list", "--left-right", "--count", "HEAD...@{upstream}"]))
    {
        Some(s) => {
            let mut it = s.split_whitespace().map(|n| n.parse::<u32>().ok());
            (it.next().flatten(), it.next().flatten())
        }
        None => (None, None),
    };
    // --no-optional-locks: status não regrava o índice.
    let changed_files = git
        .ok(
            Some(dir),
            &["--no-optional-locks", "status", "--porcelain", "-uno"],
        )
        .map(|s| s.lines().filter(|l| !l.trim().is_empty()).count())
        .unwrap_or(0);
    let mut parts = Vec::new();
    match (&upstream, ahead, behind) {
        (None, ..) => parts
            .push("branch without a remote configured (git push -u origin <branch>)".to_string()),
        (Some(u), Some(0), Some(0)) => parts.push(format!("up to date with {u}")),
        (Some(u), a, b) => {
            if let Some(a) = a.filter(|a| *a > 0) {
                parts.push(format!("{a} commits to send to {u} (git push)"));
            }
            if let Some(b) = b.filter(|b| *b > 0) {
                parts.push(format!("{b} new commits on {u} (git pull)"));
            }
        }
    }
    if changed_files > 0 {
        parts.push(format!("{changed_files} changed files not committed"));
    }
    CodeStatus {
        branch,
        upstream,
        ahead,
        behind,
        changed_files,
        message: parts.join("; "),
    }
}

fn present_objects(git: &GitRunner, dir: &Path) -> Result<(PathBuf, Vec<LfsObject>)> {
    let gd = lfs::git_dir(git, dir)?;
    let objs = lfs::objects(git, dir)?
        .into_iter()
        .filter(|o| lfs::object_path(&gd, &o.oid).is_file())
        .collect();
    Ok((gd, objs))
}

pub fn sync_plan(git: &GitRunner, dir: &Path, lfs_url: &str) -> Result<SyncPlan> {
    need_repo(git, dir)?;
    let (_, local) = present_objects(git, dir)?;
    let (to_push, to_push_bytes) = match local_store(Some(lfs_url)) {
        Some(store) => {
            let missing: Vec<&LfsObject> = local
                .iter()
                .filter(|o| !lfs::object_path(&store, &o.oid).is_file())
                .collect();
            (
                Some(missing.len()),
                Some(missing.iter().map(|o| o.size).sum()),
            )
        }
        None => (None, None),
    };
    Ok(SyncPlan {
        lfs_url: lfs_url.to_string(),
        local_objects: local.len(),
        to_push,
        to_push_bytes,
        code: code_status(git, dir),
        steps: vec![
            format!("git lfs push --all {lfs_url} (sends the missing objects to the backend)"),
            "verifies the sent objects in the backend (local store)".into(),
            "does not pull, push code, checkout, reset or commit".into(),
        ],
    })
}

/// Envia ao backend os objetos LFS presentes no projeto. Objetos que não estão no disco são
/// pulados (`lfs.allowincompletepush`), nada na árvore de trabalho muda.
pub fn sync(git: &GitRunner, dir: &Path, lfs_url: &str) -> Result<SyncOutcome> {
    progress::phase("planejar", "See what is missing in the backend", 0, 0);
    let plan = sync_plan(git, dir, lfs_url)?;
    let store = local_store(Some(lfs_url));
    if let Some(s) = &store {
        let t = lfs::test_local(git, s)?;
        if t.status != lfs::TestStatus::Ok {
            return Err(Error::Git {
                command: "git lfs push".into(),
                message: t.message,
            });
        }
    }
    let cfg = format!("lfs.url={lfs_url}");
    let args = [
        "-c",
        &cfg,
        "-c",
        "lfs.allowincompletepush=true",
        "lfs",
        "push",
        "--all",
        lfs_url,
    ];
    progress::phase(
        "push",
        "Send to the backend",
        plan.to_push.unwrap_or(0) as u64,
        plan.to_push_bytes.unwrap_or(0),
    );
    let out = git.run(Some(dir), &args)?;
    if !out.success {
        return Err(Error::Git {
            command: describe(&args),
            message: last_lines(&out.stderr),
        });
    }
    let pushed = plan.to_push.unwrap_or(plan.local_objects);
    let (verified, message) = match &store {
        Some(s) => {
            let (_, local) = present_objects(git, dir)?;
            lfs::verify_objects(s, &local).map_err(|m| Error::Git {
                command: "conferir backend".into(),
                message: format!("in the backend, {m}"),
            })?;
            (
                true,
                format!(
                    "{pushed} objects sent; {} verified in the backend by SHA-256",
                    local.len()
                ),
            )
        }
        None => (
            false,
            format!(
                "upload finished ({} local objects offered to the server)",
                plan.local_objects
            ),
        ),
    };
    Ok(SyncOutcome {
        plan,
        pushed,
        verified,
        message,
    })
}

// ---------------------------------------------------------------------------------------------
// Histórico (commits recentes)

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Commit {
    pub hash: String,
    pub short: String,
    pub date: String,
    pub author: String,
    pub subject: String,
    /// Branches e tags que apontam para o commit.
    pub refs: String,
}

pub fn commits(git: &GitRunner, dir: &Path, limit: u32) -> Result<Vec<Commit>> {
    need_repo(git, dir)?;
    let has_head = git
        .run(Some(dir), &["rev-parse", "--verify", "--quiet", "HEAD"])?
        .success;
    if !has_head {
        return Ok(Vec::new());
    }
    let n = format!("-n{}", limit.clamp(1, 500));
    let out = git.ok(
        Some(dir),
        &["log", &n, "--format=%H%x1f%h%x1f%aI%x1f%an%x1f%D%x1f%s%x1e"],
    )?;
    Ok(out
        .split('\u{1e}')
        .filter_map(|rec| {
            let f: Vec<&str> = rec.trim_matches(['\n', '\r']).split('\u{1f}').collect();
            (f.len() == 6).then(|| Commit {
                hash: f[0].to_string(),
                short: f[1].to_string(),
                date: f[2].to_string(),
                author: f[3].to_string(),
                refs: f[4].to_string(),
                subject: f[5].to_string(),
            })
        })
        .collect())
}

// ---------------------------------------------------------------------------------------------
// Restaurar uma versão em pasta nova

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VersionRestore {
    pub dest: PathBuf,
    pub commit: String,
    pub objects: usize,
    pub bytes: u64,
    pub steps: Vec<String>,
}

/// Recusa destino que exista com conteúdo, que fique dentro do projeto ou que seja relativo.
pub fn validate_restore_dest(project: &Path, dest: &Path) -> Result<()> {
    if !dest.is_absolute() {
        return Err(Error::RestoreRefused(format!(
            "use a full path for the destination folder ({})",
            dest.display()
        )));
    }
    let norm = |p: &Path| {
        p.to_string_lossy()
            .replace('/', "\\")
            .trim_end_matches('\\')
            .to_lowercase()
    };
    let (d, p) = (norm(dest), norm(project));
    if d == p || d.starts_with(&format!("{p}\\")) {
        return Err(Error::RestoreRefused(
            "the destination folder cannot be inside the project".into(),
        ));
    }
    if dest.exists() {
        if !dest.is_dir() {
            return Err(Error::RestoreRefused(format!(
                "{} already exists and is not a folder",
                dest.display()
            )));
        }
        let empty = std::fs::read_dir(dest)
            .map_err(|e| Error::io(dest, e))?
            .next()
            .is_none();
        if !empty {
            return Err(Error::RestoreRefused(format!(
                "{} is not empty: choose a new or empty folder (nothing is overwritten)",
                dest.display()
            )));
        }
    }
    Ok(())
}

/// Clona o projeto em `dest`, faz checkout de `rev`, baixa os objetos LFS daquela versão do
/// backend e confere por SHA-256. Em falha, a pasta fica como estiver (nada é apagado).
pub fn restore_version(
    git: &GitRunner,
    p: &Project,
    lfs_url: Option<&str>,
    rev: &str,
    dest: &Path,
) -> Result<VersionRestore> {
    let dir = &p.path;
    need_repo(git, dir)?;
    validate_restore_dest(dir, dest)?;
    let rev = rev.trim();
    if rev.is_empty() || rev.starts_with('-') {
        return Err(Error::InvalidRevision(rev.to_string()));
    }
    let spec = format!("{rev}^{{commit}}");
    let out = git.run(Some(dir), &["rev-parse", "--verify", "--quiet", &spec])?;
    if !out.success {
        return Err(Error::InvalidRevision(rev.to_string()));
    }
    let commit = out.stdout.trim().to_string();
    let mut steps = Vec::new();

    // 1. Clone sem checkout e sem baixar LFS (o smudge vem depois, do backend).
    progress::phase("clonar", "Clone the code into the new folder", 0, 0);
    let parent = dest
        .parent()
        .ok_or_else(|| Error::RestoreRefused("invalid destination folder".into()))?;
    std::fs::create_dir_all(parent).map_err(|e| Error::io(parent, e))?;
    let quiet = git.clone().with_env("GIT_LFS_SKIP_SMUDGE", "1");
    let src = dir.to_string_lossy().to_string();
    let dst = dest.to_string_lossy().to_string();
    quiet.ok(
        Some(parent),
        &["clone", "--no-checkout", "--quiet", &src, &dst],
    )?;
    steps.push(format!(
        "clone of {} into {}",
        dir.display(),
        dest.display()
    ));

    // 2. Checkout da versão (ponteiros LFS ainda como texto).
    progress::phase("checkout", "Check out the chosen version", 0, 0);
    quiet.ok(Some(dest), &["checkout", "--quiet", "--detach", &commit])?;
    steps.push(format!("checkout of {}", lfs::short(&commit)));

    // 3. O remoto do código passa a ser o do projeto (o clone apontaria para a pasta local).
    if let Some(remote) = p.code.remote.as_deref() {
        let _ = git.run(Some(dest), &["remote", "set-url", "origin", remote]);
        steps.push(format!("origin = {remote}"));
    }

    // 4. Objetos LFS daquela versão, do backend, e checkout deles.
    let objs = lfs::objects_in(git, dest, Some(&commit))?;
    if !objs.is_empty() {
        let url = lfs_url.ok_or_else(|| {
            Error::RestoreRefused(
                "the project has no LFS backend (.lfsconfig): the code was restored, the large files were not"
                    .into(),
            )
        })?;
        let cfg = format!("lfs.url={url}");
        let fetch = [
            "-c",
            &cfg,
            "-c",
            "lfs.fetchinclude=",
            "-c",
            "lfs.fetchexclude=",
            "lfs",
            "fetch",
            url,
            &commit,
        ];
        let total: u64 = objs.iter().map(|o| o.size).sum();
        progress::phase(
            "fetch",
            "Download the large files from the backend",
            objs.len() as u64,
            total,
        );
        let gd = lfs::git_dir(git, dest)?;
        let watch = progress::FileWatch::start(
            objs.iter()
                .map(|o| (lfs::object_path(&gd, &o.oid), o.size))
                .collect(),
        );
        let out = git.run(Some(dest), &fetch)?;
        drop(watch);
        if !out.success {
            return Err(Error::Git {
                command: describe(&fetch),
                message: last_lines(&out.stderr),
            });
        }
        steps.push(format!("{} LFS objects downloaded from {url}", objs.len()));
        progress::phase("conferir", "Verify the SHA-256", objs.len() as u64, total);
        lfs::verify_objects(&gd, &objs).map_err(|m| Error::Git {
            command: "conferir SHA-256".into(),
            message: m,
        })?;
        steps.push(format!("SHA-256 of {} objects verified", objs.len()));
        progress::phase("lfs_checkout", "Put the large files in the folder", 0, 0);
        let co = ["-c", &cfg, "lfs", "checkout"];
        let out = git.run(Some(dest), &co)?;
        if !out.success {
            return Err(Error::Git {
                command: describe(&co),
                message: last_lines(&out.stderr),
            });
        }
        steps.push("large files put in the folder (git lfs checkout)".into());
    }
    Ok(VersionRestore {
        dest: dest.to_path_buf(),
        commit,
        objects: objs.len(),
        bytes: objs.iter().map(|o| o.size).sum(),
        steps,
    })
}

// ---------------------------------------------------------------------------------------------
// Instruções para agentes (AGENTS.md)

/// Texto para colar no AGENTS.md: agentes na nuvem não alcançam o store local.
pub fn agents_instructions(p: &Project, lfs_url: Option<&str>) -> String {
    let local = local_store(lfs_url).is_some();
    let mut t = String::from("## Large files (Git LFS)\n\n");
    match lfs_url {
        Some(u) if local => t.push_str(&format!(
            "The large files of this project live in a local Git LFS store (`{u}`) that only \
             exists on the owner's PC. Cloud agents cannot reach this store.\n\n"
        )),
        Some(u) => t.push_str(&format!(
            "The large files of this project live on the Git LFS server `{u}`. Agents without \
             credentials cannot reach this server.\n\n"
        )),
        None => t.push_str("This project has no Git LFS backend configured yet.\n\n"),
    }
    let (binaries, work) = match p.kind {
        ProjectKind::Unreal => (
            ".uasset, .umap, textures, audio, .blend",
            "`Source/`, `Config/`, `*.py`, `*.md`",
        ),
        ProjectKind::Generic => (
            "images, audio, video, 3D models, archives",
            "code, configs and docs",
        ),
    };
    t.push_str(&format!(
        "- Clone with `GIT_LFS_SKIP_SMUDGE=1` (or `git lfs install --skip-smudge`): only the code \
         and the LFS pointers are downloaded.\n\
         - Binary files ({binaries}) show up as text pointers \
         (`version https://git-lfs.github.com/spec/v1`). Do not open, edit or delete these \
         pointers.\n\
         - Do not run `git lfs pull`, `git lfs fetch`, `git lfs push` or `git lfs migrate`.\n\
         - Do not change `.lfsconfig`, `.gitattributes` or `.gitignore` without asking.\n\
         - Work on {work}.\n",
    ));
    if let Some(r) = p.code.remote.as_deref() {
        t.push_str(&format!("- Code: `{r}`, branch `{}`.\n", p.code.branch));
    }
    t
}

/// Atividades do histórico que mencionam o projeto (id no comando ou nome no detalhe).
pub fn mentions(p: &Project, cli: &str, detail: &str) -> bool {
    cli.split_whitespace().any(|w| w == p.id) || detail.contains(&p.name)
}

/// O projeto existe como pasta (para Abrir pasta).
pub fn existing_folder(p: &Project) -> Result<PathBuf> {
    if p.path.is_dir() {
        Ok(p.path.clone())
    } else {
        Err(Error::NotAFolder(p.path.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::CodeRepo;
    use crate::testutil::{TestGit, temp_dir};

    fn project(path: &Path) -> Project {
        Project {
            id: "jogo".into(),
            name: "Jogo".into(),
            path: path.to_path_buf(),
            kind: crate::project::ProjectKind::Unreal,
            uproject: Some("Jogo.uproject".into()),
            engine: None,
            code: CodeRepo {
                remote: Some("git@git.exemplo.com:time/jogo.git".into()),
                branch: "main".into(),
            },
            created_at: "2026-12-16T00:00:00Z".into(),
            lfs: None,
        }
    }

    /// Projeto com 2 objetos no store e um terceiro só local (commit novo, sem push).
    fn cenario(d: &Path) -> (TestGit, PathBuf, PathBuf, String) {
        let tg = TestGit::new(d);
        let store = tg.bare(&d.join("Store").join("jogo.git"));
        let url = backend::file_url(&store);
        let proj = tg.lfs_repo(&d.join("Jogo"), &url, &[("a.bin", 3000), ("b.bin", 5000)]);
        std::fs::write(proj.join("c.bin"), vec![7u8; 4000]).unwrap();
        let git = |args: &[&str]| tg.runner.ok(Some(&proj), args).unwrap();
        git(&["add", "c.bin"]);
        git(&["commit", "--quiet", "-m", "c novo"]);
        (tg, proj, store, url)
    }

    #[test]
    fn integridade_sincronizar_e_conferir_de_novo() {
        let d = temp_dir();
        let (tg, proj, store, url) = cenario(d.path());
        let g = &tg.runner;

        let r = check_integrity(g, &proj, Some(&url), true).unwrap();
        assert_eq!(
            (r.objects, r.local_present, r.store_missing, r.lost),
            (3, 3, 1, 0)
        );
        assert!(r.store_checked && r.sha_checked && !r.ok, "{r:?}");
        assert!(r.problems[0].contains("c.bin"), "{:?}", r.problems);

        let plan = sync_plan(g, &proj, &url).unwrap();
        assert_eq!((plan.local_objects, plan.to_push), (3, Some(1)));
        assert_eq!(plan.to_push_bytes, Some(4000));
        assert_eq!(plan.code.branch.as_deref(), Some("main"));
        assert!(
            plan.code.message.contains("without a remote"),
            "{}",
            plan.code.message
        );

        // O plano só lê: o store ainda tem 2 objetos.
        assert_eq!(tg.store_objects(&store).len(), 2);
        let head_before = g.ok(Some(&proj), &["rev-parse", "HEAD"]).unwrap();

        let out = sync(g, &proj, &url).unwrap();
        assert_eq!((out.pushed, out.verified), (1, true));
        assert_eq!(tg.store_objects(&store).len(), 3);
        // Nada mudou no código.
        assert_eq!(
            g.ok(Some(&proj), &["rev-parse", "HEAD"]).unwrap(),
            head_before
        );

        let r = check_integrity(g, &proj, Some(&url), true).unwrap();
        assert!(r.ok, "{r:?}");
        assert!(r.summary.contains("no problems"));
    }

    #[test]
    fn integridade_acha_objeto_corrompido_sem_mexer_nele() {
        let d = temp_dir();
        let (tg, proj, _store, url) = cenario(d.path());
        let g = &tg.runner;
        let gd = lfs::git_dir(g, &proj).unwrap();
        let objs = lfs::objects(g, &proj).unwrap();
        let victim = lfs::object_path(&gd, &objs[0].oid);
        std::fs::write(&victim, b"estragado").unwrap();

        let r = check_integrity(g, &proj, Some(&url), true).unwrap();
        assert_eq!(r.corrupt, 1);
        assert!(!r.ok);
        // --dry-run: o objeto continua onde estava, nada foi para lfs/bad.
        assert!(victim.is_file());
        assert!(!gd.join("lfs").join("bad").exists());

        let quick = check_integrity(g, &proj, Some(&url), false).unwrap();
        assert_eq!(quick.corrupt, 0);
        assert!(!quick.sha_checked);
    }

    #[test]
    fn historico_lista_commits() {
        let d = temp_dir();
        let (tg, proj, _, _) = cenario(d.path());
        let c = commits(&tg.runner, &proj, 10).unwrap();
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].subject, "c novo");
        assert_eq!(c[1].subject, "inicial");
        assert!(c[0].refs.contains("main"), "{:?}", c[0]);
        assert_eq!(commits(&tg.runner, &proj, 1).unwrap().len(), 1);

        let vazio = d.path().join("vazio");
        std::fs::create_dir_all(&vazio).unwrap();
        assert_eq!(
            commits(&tg.runner, &vazio, 5).unwrap_err().code(),
            "not_a_git_repo"
        );
    }

    #[test]
    fn restaura_versao_antiga_em_pasta_nova_e_confere() {
        let d = temp_dir();
        let (tg, proj, _store, url) = cenario(d.path());
        let g = &tg.runner;
        let p = project(&proj);
        let dest = d.path().join("Restauracao").join("Jogo v1");

        let r = restore_version(g, &p, Some(&url), "HEAD~1", &dest).unwrap();
        assert_eq!((r.objects, r.bytes), (2, 8000));
        assert_eq!(
            std::fs::read(dest.join("a.bin")).unwrap(),
            std::fs::read(proj.join("a.bin")).unwrap()
        );
        assert!(!dest.join("c.bin").exists(), "c.bin é da versão seguinte");
        let origin = g.ok(Some(&dest), &["remote", "get-url", "origin"]).unwrap();
        assert_eq!(origin.trim(), "git@git.exemplo.com:time/jogo.git");

        // Recusas: pasta com conteúdo, dentro do projeto, relativa, versão inexistente.
        let e = restore_version(g, &p, Some(&url), "HEAD", &dest).unwrap_err();
        assert_eq!(e.code(), "restore_refused");
        let dentro = proj.join("restaurada");
        let e = restore_version(g, &p, Some(&url), "HEAD", &dentro).unwrap_err();
        assert_eq!(e.code(), "restore_refused");
        assert!(!dentro.exists());
        let e = restore_version(g, &p, Some(&url), "HEAD", Path::new("relativa")).unwrap_err();
        assert_eq!(e.code(), "restore_refused");
        let outra = d.path().join("Outra");
        let e = restore_version(g, &p, Some(&url), "nao-existe", &outra).unwrap_err();
        assert_eq!(e.code(), "invalid_revision");
        let e = restore_version(g, &p, Some(&url), "--help", &outra).unwrap_err();
        assert_eq!(e.code(), "invalid_revision");
        assert!(!outra.exists());
    }

    #[test]
    fn instrucoes_para_agentes() {
        let d = temp_dir();
        let p = project(d.path());
        let t = agents_instructions(&p, Some("file:///X:/LFSStore/jogo.git"));
        assert!(t.contains("GIT_LFS_SKIP_SMUDGE=1"));
        assert!(t.contains("local Git LFS store"));
        assert!(t.contains("git@git.exemplo.com:time/jogo.git"));
        let t = agents_instructions(&p, None);
        assert!(t.contains("has no Git LFS backend"));
        assert!(mentions(&p, "axp lfs use jogo casa", ""));
        assert!(!mentions(&p, "axp lfs use jogo2 casa", "Outro"));
    }
}
