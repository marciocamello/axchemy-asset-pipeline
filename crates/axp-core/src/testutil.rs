//! Ajudas de teste. Tudo fica em `target/test-tmp` do workspace (constituição, princípio VII):
//! nada é escrito na pasta do usuário nem em pastas do sistema.

use std::path::{Path, PathBuf};

use crate::home::Home;

fn test_root() -> PathBuf {
    let root = crate::home::normalize(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/test-tmp"),
    );
    std::fs::create_dir_all(&root).expect("criar target/test-tmp");
    root
}

/// Pasta temporária apagada ao sair do escopo.
pub fn temp_dir() -> tempfile::TempDir {
    tempfile::Builder::new()
        .prefix("axp-core-")
        .tempdir_in(test_root())
        .expect("criar pasta temporária")
}

/// `Home` numa pasta temporária. Guarde o `TempDir` enquanto usar a home.
pub fn temp_home() -> (tempfile::TempDir, Home) {
    let d = temp_dir();
    let home = Home::at(d.path().join("home"));
    (d, home)
}

/// Cria `<base>/<name>/<name>.uproject` e devolve a pasta do projeto.
pub fn fake_unreal_project(base: &Path, name: &str, engine: Option<&str>) -> PathBuf {
    let dir = base.join(name);
    std::fs::create_dir_all(&dir).unwrap();
    let json = match engine {
        Some(e) => format!(r#"{{"FileVersion":3,"EngineAssociation":"{e}","Modules":[]}}"#),
        None => r#"{"FileVersion":3}"#.to_string(),
    };
    std::fs::write(dir.join(format!("{name}.uproject")), json).unwrap();
    dir
}

/// Git com config isolada: `GIT_CONFIG_GLOBAL` num arquivo temporário (usuário, branch padrão
/// e filtro LFS), sem config de sistema e com `HOME` temporário. Nada da máquina é lido.
pub struct TestGit {
    pub runner: crate::git::GitRunner,
}

impl TestGit {
    pub fn new(base: &Path) -> Self {
        let home = base.join("git-home");
        std::fs::create_dir_all(&home).unwrap();
        let cfg = base.join("gitconfig");
        std::fs::write(
            &cfg,
            "[user]\n\tname = axp-test\n\temail = axp-test@example.invalid\n\
             [init]\n\tdefaultBranch = main\n\
             [filter \"lfs\"]\n\tprocess = git-lfs filter-process\n\trequired = true\n\
             \tclean = git-lfs clean -- %f\n\tsmudge = git-lfs smudge -- %f\n",
        )
        .unwrap();
        let runner = crate::git::GitRunner::system()
            .with_env("GIT_CONFIG_GLOBAL", &cfg)
            .with_env("GIT_CONFIG_NOSYSTEM", "1")
            .with_env("HOME", &home)
            .with_env("XDG_CONFIG_HOME", &home)
            .with_env("GCM_INTERACTIVE", "never")
            // O git nunca sobe acima de target/test-tmp: nenhum processo dos testes enxerga
            // o repositório do AxChemy que contém target/.
            .with_env("GIT_CEILING_DIRECTORIES", test_root());
        TestGit { runner }
    }

    /// Repositório bare (store LFS local).
    pub fn bare(&self, path: &Path) -> PathBuf {
        let s = path.to_string_lossy().to_string();
        let parent = path.parent().unwrap();
        std::fs::create_dir_all(parent).unwrap();
        self.runner
            .ok(Some(parent), &["init", "--bare", "--quiet", &s])
            .unwrap();
        path.to_path_buf()
    }

    /// Repositório com `.lfsconfig` apontando para `url`, arquivos `*.bin` em LFS
    /// (conteúdo determinístico do tamanho pedido), um commit e os objetos enviados ao store.
    pub fn lfs_repo(&self, path: &Path, url: &str, files: &[(&str, usize)]) -> PathBuf {
        std::fs::create_dir_all(path).unwrap();
        let git = |args: &[&str]| self.runner.ok(Some(path), args).unwrap();
        git(&["init", "--quiet"]);
        std::fs::write(
            path.join(".gitattributes"),
            "*.bin filter=lfs diff=lfs merge=lfs -text\n",
        )
        .unwrap();
        std::fs::write(path.join(".lfsconfig"), format!("[lfs]\n\turl = {url}\n")).unwrap();
        for (name, size) in files {
            // Semente com a pasta do teste: OIDs nunca se repetem entre testes paralelos.
            let seed = format!("{}|{name}", path.display());
            std::fs::write(path.join(name), pseudo_random(&seed, *size)).unwrap();
        }
        git(&["add", "-A"]);
        git(&["commit", "--quiet", "-m", "inicial"]);
        git(&["lfs", "push", "--all", url]);
        path.to_path_buf()
    }

    /// OIDs guardados em `<git-dir>/lfs/objects`, ordenados.
    pub fn store_objects(&self, git_dir: &Path) -> Vec<String> {
        fn walk(dir: &Path, out: &mut Vec<String>) {
            if let Ok(entries) = std::fs::read_dir(dir) {
                for e in entries.flatten() {
                    let p = e.path();
                    if p.is_dir() {
                        walk(&p, out);
                    } else {
                        out.push(e.file_name().to_string_lossy().into_owned());
                    }
                }
            }
        }
        let mut out = Vec::new();
        walk(&git_dir.join("lfs").join("objects"), &mut out);
        out.sort();
        out
    }

    pub fn remove_object(&self, git_dir: &Path, oid: &str) {
        let p = crate::lfs::object_path(git_dir, oid);
        let mut perm = std::fs::metadata(&p).unwrap().permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        perm.set_readonly(false);
        std::fs::set_permissions(&p, perm).unwrap();
        std::fs::remove_file(p).unwrap();
    }
}

/// Bytes determinísticos e diferentes por nome.
fn pseudo_random(seed: &str, size: usize) -> Vec<u8> {
    let mut x: u64 = seed.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    (0..size)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x >> 24) as u8
        })
        .collect()
}

/// rclone com `rclone.conf` e cache temporários. Nunca usa o `rclone.conf` real.
pub struct TestRclone {
    pub runner: crate::rclone::RcloneRunner,
    config: PathBuf,
}

impl TestRclone {
    pub fn new(base: &Path) -> Self {
        let config = base.join("rclone.conf");
        let cache = base.join("rclone-cache");
        std::fs::create_dir_all(&cache).unwrap();
        let runner = crate::rclone::RcloneRunner::system(Some(config.clone()))
            .with_env("RCLONE_CACHE_DIR", &cache)
            .with_env("XDG_CACHE_HOME", &cache)
            .with_env("XDG_CONFIG_HOME", &cache);
        TestRclone { runner, config }
    }

    pub fn config(&self) -> &Path {
        &self.config
    }

    /// Runner de um `rclone` falso que só sabe `authorize`: imprime um token como o real.
    pub fn fake_authorize(&self, base: &Path) -> crate::rclone::RcloneRunner {
        let script = base.join("rclone-falso.cmd");
        std::fs::write(
            &script,
            "@echo off\r\n\
             echo Waiting for code...\r\n\
             echo Paste the following into your remote machine ---^>\r\n\
             echo {\"access_token\":\"ya29.falso\",\"token_type\":\"Bearer\",\"refresh_token\":\"1//falso\",\"expiry\":\"2026-12-15T21:00:00Z\"}\r\n\
             echo ^<---End paste\r\n",
        )
        .unwrap();
        self.runner.clone().with_program(script)
    }
}
