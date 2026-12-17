//! Nenhum caminho ou nome de projeto da máquina do dono no repositório (D-035, spec 007).
//!
//! Só lê arquivos de texto do próprio repositório. Os padrões pessoais ficam fora do
//! repositório, em `.forbidden-local.txt` (não versionado).

use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("raiz do repositório")
}

/// Pastas e arquivos conferidos, relativos à raiz.
const ROOTS: &[&str] = &[
    "crates",
    "apps/desktop/src",
    "apps/desktop/src-tauri/src",
    "apps/desktop/src-tauri/tauri.conf.json",
    "apps/desktop/src-tauri/Cargo.toml",
    "apps/desktop/index.html",
    "apps/desktop/package.json",
    "docs",
    "specs",
    ".specify",
    ".claude",
    "README.md",
    "README.pt-BR.md",
    "CONTRIBUTING.md",
    "CODE_OF_CONDUCT.md",
    "SECURITY.md",
    "LICENSE",
    "LICENSE-MIT",
    "LICENSE-APACHE",
    ".github",
    "scripts",
    "apps/desktop/scripts",
    "AGENTS.md",
    "CLAUDE.md",
    "Cargo.toml",
];

const SKIP_DIRS: &[&str] = &["target", "node_modules", "dist", "gen"];
const TEXT_EXT: &[&str] = &[
    "rs", "ts", "tsx", "js", "md", "toml", "json", "html", "css", "yml", "yaml", "sql", "txt",
];

/// Generic patterns that never belong in the repository.
const PUBLIC_PATTERNS: &[&str] = &["@gmail.", "@outlook.", "@hotmail.", "claude.ai\\artifact"];

/// Personal patterns (paths, machine and project names of a maintainer) are not published:
/// each maintainer keeps them, one per line, in the untracked `.forbidden-local.txt` at the
/// repository root (see CONTRIBUTING.md). Lines are compared after the same normalization as
/// the files (lowercase, `/` → `\`); empty lines and lines starting with `#` are ignored.
fn forbidden() -> Vec<String> {
    let mut out: Vec<String> = PUBLIC_PATTERNS.iter().map(|p| normalize(p)).collect();
    if let Ok(text) = std::fs::read_to_string(repo_root().join(".forbidden-local.txt")) {
        out.extend(
            text.lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .map(normalize),
        );
    }
    out
}

fn collect(path: &Path, out: &mut Vec<PathBuf>) {
    if path.is_dir() {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if SKIP_DIRS.contains(&name) {
            return;
        }
        let mut entries: Vec<_> = std::fs::read_dir(path)
            .expect("listar pasta")
            .map(|e| e.expect("entrada").path())
            .collect();
        entries.sort();
        for e in entries {
            collect(&e, out);
        }
    } else if path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| TEXT_EXT.contains(&e))
    {
        out.push(path.to_path_buf());
    }
}

/// Minúsculas, `/` vira `\` e `\\` (escapado no código) vira `\`.
fn normalize(text: &str) -> String {
    let t = text.to_lowercase().replace('/', "\\");
    let mut out = String::with_capacity(t.len());
    let mut prev_bs = false;
    for c in t.chars() {
        if c == '\\' && prev_bs {
            continue;
        }
        prev_bs = c == '\\';
        out.push(c);
    }
    out
}

#[test]
fn nenhum_caminho_ou_projeto_do_pc_do_dono() {
    let root = repo_root();
    let mut files = Vec::new();
    for r in ROOTS {
        let p = root.join(r);
        if p.exists() {
            collect(&p, &mut files);
        }
    }
    assert!(files.len() > 50, "poucos arquivos lidos: {}", files.len());

    let patterns = forbidden();
    let mut hits = Vec::new();
    for f in &files {
        // Este arquivo lista os padrões genéricos; não se confere a si mesmo.
        if f.ends_with("sem_caminhos_do_pc.rs") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(f) else {
            continue;
        };
        for (n, line) in text.lines().enumerate() {
            let norm = normalize(line);
            for p in &patterns {
                if norm.contains(p.as_str()) {
                    hits.push(format!(
                        "{}:{}: {}",
                        f.strip_prefix(&root).unwrap_or(f).display(),
                        n + 1,
                        line.trim()
                    ));
                }
            }
        }
    }
    assert!(
        hits.is_empty(),
        "caminhos ou nomes da máquina do dono no repositório (use exemplos genéricos, D-035):\n{}",
        hits.join("\n")
    );
}

#[test]
fn nenhum_caminho_embutido_na_compilacao_dos_clientes() {
    // O caminho do repositório não pode virar padrão de pasta de dados (D-033).
    let root = repo_root();
    let mut files = Vec::new();
    collect(&root.join("crates/axp-cli/src"), &mut files);
    collect(&root.join("apps/desktop/src-tauri/src"), &mut files);
    let needle = ["CARGO_", "MANIFEST_DIR"].concat();
    let hits: Vec<_> = files
        .iter()
        .filter(|f| {
            std::fs::read_to_string(f)
                .map(|t| t.contains(&needle))
                .unwrap_or(false)
        })
        .collect();
    assert!(hits.is_empty(), "{hits:?}");
}
