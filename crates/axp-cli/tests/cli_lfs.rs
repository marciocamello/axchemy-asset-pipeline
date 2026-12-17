//! Testes de integração de `axp lfs`.
//!
//! Como em `cli_project.rs`, o binário roda com AXP_HOME e as pastas do usuário apontando para
//! uma pasta temporária em `target/test-tmp`. O Git também fica isolado: `GIT_CONFIG_GLOBAL`
//! num arquivo temporário, `GIT_CONFIG_NOSYSTEM=1` e `HOME` temporário (constituição,
//! princípio VII). Nenhuma config real do Git é lida ou gravada.

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use serde_json::Value;

struct Sandbox {
    dir: tempfile::TempDir,
}

impl Sandbox {
    fn new() -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/test-tmp");
        std::fs::create_dir_all(&root).unwrap();
        // No Windows, `absolute` resolve ".." (o git devolve caminhos normalizados).
        let root = std::path::absolute(&root).unwrap();
        let s = Sandbox {
            dir: tempfile::Builder::new()
                .prefix("axp-cli-lfs-")
                .tempdir_in(root)
                .unwrap(),
        };
        std::fs::create_dir_all(s.user()).unwrap();
        std::fs::write(
            s.gitconfig(),
            "[user]\n\tname = axp-test\n\temail = axp-test@example.invalid\n\
             [init]\n\tdefaultBranch = main\n\
             [filter \"lfs\"]\n\tprocess = git-lfs filter-process\n\trequired = true\n\
             \tclean = git-lfs clean -- %f\n\tsmudge = git-lfs smudge -- %f\n",
        )
        .unwrap();
        s
    }

    fn path(&self) -> &Path {
        self.dir.path()
    }

    fn user(&self) -> PathBuf {
        self.path().join("user")
    }

    fn gitconfig(&self) -> PathBuf {
        self.path().join("gitconfig")
    }

    fn envs(&self) -> Vec<(&'static str, PathBuf)> {
        vec![
            ("AXP_HOME", self.path().join("home")),
            ("AXP_LOCATION_FILE", self.path().join("location.json")),
            ("APPDATA", self.user()),
            ("LOCALAPPDATA", self.user()),
            ("USERPROFILE", self.user()),
            ("HOME", self.user()),
            ("XDG_CONFIG_HOME", self.user()),
            ("GIT_CONFIG_GLOBAL", self.gitconfig()),
            ("GIT_CONFIG_NOSYSTEM", "1".into()),
            ("GCM_INTERACTIVE", "never".into()),
            ("GIT_TERMINAL_PROMPT", "0".into()),
            // `axp project open` só imprime o caminho nos testes.
            ("AXP_NO_OPEN", "1".into()),
            // Nenhum git sobe acima da pasta do teste (o repositório do AxChemy contém target/).
            ("GIT_CEILING_DIRECTORIES", self.path().to_path_buf()),
        ]
    }

    fn json(&self, args: &[&str]) -> (bool, Value) {
        let mut cmd = Command::cargo_bin("axp").unwrap();
        cmd.envs(self.envs()).args(args).arg("--json");
        let out = cmd.output().unwrap();
        let v: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
            panic!(
                "saída não é JSON ({e}): {}\n{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            )
        });
        (out.status.success(), v)
    }

    fn git(&self, cwd: &Path, args: &[&str]) {
        let out = std::process::Command::new("git")
            .envs(self.envs())
            .current_dir(cwd)
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    /// Projeto Unreal que também é repositório Git com dois objetos LFS no store `url`.
    fn unreal_lfs_project(&self, name: &str, url: &str) -> PathBuf {
        let dir = self.path().join(name);
        std::fs::create_dir_all(&dir).unwrap();
        self.git(&dir, &["init", "--quiet"]);
        std::fs::write(
            dir.join(format!("{name}.uproject")),
            r#"{"EngineAssociation":"5.4"}"#,
        )
        .unwrap();
        std::fs::write(
            dir.join(".gitattributes"),
            "*.uasset filter=lfs diff=lfs merge=lfs -text\n",
        )
        .unwrap();
        std::fs::write(dir.join(".lfsconfig"), format!("[lfs]\n\turl = {url}\n")).unwrap();
        std::fs::write(
            dir.join("Hero.uasset"),
            format!("{} hero", dir.display()).repeat(200),
        )
        .unwrap();
        std::fs::write(
            dir.join("Map.uasset"),
            format!("{} map", dir.display()).repeat(300),
        )
        .unwrap();
        self.git(&dir, &["add", "-A"]);
        self.git(&dir, &["commit", "--quiet", "-m", "inicial"]);
        self.git(&dir, &["lfs", "push", "--all", url]);
        dir
    }
}

fn s(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

#[test]
fn backends_add_list_test_remove() {
    let sb = Sandbox::new();
    let store = sb.path().join("LFS Store").join("meujogo.git");

    let (ok, v) = sb.json(&[
        "lfs",
        "backend",
        "add",
        "casa",
        "--kind",
        "local",
        "--path",
        &s(&store),
        "--init",
    ]);
    assert!(ok, "{v}");
    assert_eq!(v["data"]["initialized"], true);
    assert!(
        v["data"]["backend"]["url"]
            .as_str()
            .unwrap()
            .starts_with("file:///")
    );
    assert!(store.join("HEAD").exists());

    let (ok, v) = sb.json(&[
        "lfs",
        "backend",
        "add",
        "gh",
        "--kind",
        "github",
        "--repo",
        "dono/meujogo",
    ]);
    assert!(ok, "{v}");
    assert_eq!(
        v["data"]["backend"]["url"],
        "https://github.com/dono/meujogo.git/info/lfs"
    );

    let (_, v) = sb.json(&["lfs", "backend", "list"]);
    assert_eq!(v["data"].as_array().unwrap().len(), 2);

    let (ok, v) = sb.json(&["lfs", "backend", "test", "casa"]);
    assert!(ok);
    assert_eq!(v["data"]["status"], "ok", "{v}");

    let (ok, v) = sb.json(&["lfs", "backend", "add", "x", "--kind", "github"]);
    assert!(!ok);
    assert_eq!(v["error"]["code"], "invalid_backend");

    let (ok, _) = sb.json(&["lfs", "backend", "remove", "gh"]);
    assert!(ok);
    let (ok, v) = sb.json(&["lfs", "backend", "show", "gh"]);
    assert!(!ok);
    assert_eq!(v["error"]["code"], "backend_not_found");
}

#[test]
fn status_simula_e_migra_projeto() {
    let sb = Sandbox::new();
    let a = sb.path().join("A.git");
    let b = sb.path().join("B.git");
    for (id, store) in [("velho", &a), ("novo", &b)] {
        let (ok, v) = sb.json(&[
            "lfs",
            "backend",
            "add",
            id,
            "--kind",
            "local",
            "--path",
            &s(store),
            "--init",
        ]);
        assert!(ok, "{v}");
    }
    let (_, v) = sb.json(&["lfs", "backend", "show", "velho"]);
    let url_a = v["data"]["url"].as_str().unwrap().to_string();
    let proj = sb.unreal_lfs_project("Jogo", &url_a);
    let (ok, v) = sb.json(&["project", "create", "jogo", "--path", &s(&proj)]);
    assert!(ok, "{v}");

    let (ok, v) = sb.json(&["lfs", "status", "jogo"]);
    assert!(ok, "{v}");
    assert_eq!(v["data"]["backend"], "velho");
    assert_eq!(v["data"]["objects"], 2);
    assert_eq!(v["data"]["git_repo"], true);

    let before = std::fs::read(proj.join(".lfsconfig")).unwrap();
    let (ok, v) = sb.json(&["lfs", "use", "jogo", "novo", "--dry-run"]);
    assert!(ok, "{v}");
    assert_eq!(v["data"]["action"], "migrate");
    assert_eq!(v["data"]["objects"], 2);
    assert_eq!(
        std::fs::read(proj.join(".lfsconfig")).unwrap(),
        before,
        "dry-run não grava"
    );

    let (ok, v) = sb.json(&["lfs", "use", "jogo", "novo"]);
    assert!(ok, "{v}");
    let steps: Vec<_> = v["data"]["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["step"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(
        steps,
        [
            "origem",
            "conferir_local",
            "push",
            "conferir_destino",
            "lfsconfig"
        ]
    );
    assert_eq!(v["data"]["commit_hint"].as_array().unwrap().len(), 2);

    let (_, v) = sb.json(&["lfs", "status", "jogo"]);
    assert_eq!(v["data"]["backend"], "novo");
    let (_, v) = sb.json(&["project", "show", "jogo"]);
    assert_eq!(v["data"]["lfs"]["backend"], "novo");

    // Backend em uso não sai do cadastro.
    let (ok, v) = sb.json(&["lfs", "backend", "remove", "novo"]);
    assert!(!ok);
    assert_eq!(v["error"]["code"], "backend_in_use");

    let (_, v) = sb.json(&["activity", "list", "--limit", "1"]);
    assert_eq!(v["data"][0]["action"], "lfs use");
    assert_eq!(v["data"][0]["cli"], "axp lfs use jogo novo");
}

#[test]
fn acoes_da_tela_do_projeto() {
    let sb = Sandbox::new();
    let store = sb.path().join("Store").join("jogo.git");
    let (ok, v) = sb.json(&[
        "lfs",
        "backend",
        "add",
        "casa",
        "--kind",
        "local",
        "--path",
        &s(&store),
        "--init",
    ]);
    assert!(ok, "{v}");
    let url = v["data"]["backend"]["url"].as_str().unwrap().to_string();
    let proj = sb.unreal_lfs_project("Jogo", &url);
    let (ok, v) = sb.json(&["project", "create", "jogo", "--path", &s(&proj)]);
    assert!(ok, "{v}");

    let (ok, v) = sb.json(&["project", "open", "jogo"]);
    assert!(ok, "{v}");
    assert_eq!(v["data"]["path"], s(&proj));

    // Arquivo LFS novo, commitado e ainda não enviado ao store.
    std::fs::write(proj.join("Novo.uasset"), "novo ".repeat(500)).unwrap();
    sb.git(&proj, &["add", "Novo.uasset"]);
    sb.git(&proj, &["commit", "--quiet", "-m", "novo asset"]);

    let (ok, v) = sb.json(&["project", "check", "jogo"]);
    assert!(ok, "{v}");
    assert_eq!(v["data"]["objects"], 3);
    assert_eq!(v["data"]["store_missing"], 1);
    assert_eq!(v["data"]["ok"], false);
    assert_eq!(v["data"]["cli"], "axp project check jogo");

    let (ok, v) = sb.json(&["project", "sync", "jogo", "--dry-run"]);
    assert!(ok, "{v}");
    assert_eq!(v["data"]["to_push"], 1);
    let (ok, v) = sb.json(&["project", "sync", "jogo"]);
    assert!(ok, "{v}");
    assert_eq!(v["data"]["verified"], true);
    let (ok, v) = sb.json(&["project", "check", "jogo", "--quick"]);
    assert!(ok, "{v}");
    assert_eq!(v["data"]["ok"], true);

    let (ok, v) = sb.json(&["project", "history", "jogo", "--limit", "5"]);
    assert!(ok, "{v}");
    assert_eq!(v["data"]["commits"][0]["subject"], "novo asset");
    let acts: Vec<_> = v["data"]["activity"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["action"].as_str().unwrap().to_string())
        .collect();
    assert!(acts.contains(&"project sync".to_string()), "{acts:?}");

    let dest = sb.path().join("Restauracao").join("Jogo v1");
    let (ok, v) = sb.json(&[
        "project",
        "restore",
        "jogo",
        "--rev",
        "HEAD~1",
        "--to",
        &s(&dest),
    ]);
    assert!(ok, "{v}");
    assert_eq!(v["data"]["objects"], 2);
    assert!(dest.join("Hero.uasset").is_file());
    assert!(!dest.join("Novo.uasset").exists());
    let (ok, v) = sb.json(&[
        "project",
        "restore",
        "jogo",
        "--rev",
        "HEAD",
        "--to",
        &s(&dest),
    ]);
    assert!(!ok);
    assert_eq!(v["error"]["code"], "restore_refused");

    let (ok, v) = sb.json(&["project", "agents", "jogo"]);
    assert!(ok, "{v}");
    assert!(
        v["data"]["text"]
            .as_str()
            .unwrap()
            .contains("GIT_LFS_SKIP_SMUDGE=1")
    );
}

#[test]
fn store_compartilhado_e_migracao_a_partir_da_pasta() {
    let sb = Sandbox::new();
    let origem = sb.path().join("origem.git");
    let (ok, v) = sb.json(&[
        "lfs",
        "backend",
        "add",
        "velho",
        "--kind",
        "local",
        "--path",
        &s(&origem),
        "--init",
    ]);
    assert!(ok, "{v}");
    let url_origem = v["data"]["backend"]["url"].as_str().unwrap().to_string();
    let proj = sb.unreal_lfs_project("Jogo", &url_origem);
    let (ok, v) = sb.json(&["project", "create", "jogo", "--path", &s(&proj)]);
    assert!(ok, "{v}");

    let store = sb.path().join("Store");
    let (ok, v) = sb.json(&[
        "lfs",
        "backend",
        "add",
        "casa",
        "--kind",
        "local",
        "--path",
        &s(&store),
        "--init",
    ]);
    assert!(ok, "{v}");
    assert!(
        v["data"]["backend"]["url"]
            .as_str()
            .unwrap()
            .ends_with("/Store/{repo}.git")
    );

    // A origem fica inacessível (como o LFS do GitHub bloqueado) e um commit novo fica só aqui.
    std::fs::write(
        proj.join(".lfsconfig"),
        "[lfs]\n\turl = http://127.0.0.1:9/bloqueado.git/info/lfs\n",
    )
    .unwrap();
    std::fs::write(proj.join("Novo.uasset"), "novo ".repeat(400)).unwrap();
    sb.git(&proj, &["add", "-A"]);
    sb.git(&proj, &["commit", "--quiet", "-m", "pendente"]);

    let (ok, v) = sb.json(&["lfs", "use", "jogo", "casa", "--dry-run"]);
    assert!(ok, "{v}");
    assert!(
        v["data"]["to_url"]
            .as_str()
            .unwrap()
            .ends_with("/Store/Jogo.git"),
        "{v}"
    );
    assert_eq!(v["data"]["local_missing"], 0);

    // Tudo está na pasta: a origem bloqueada nem é consultada.
    let (ok, v) = sb.json(&["lfs", "use", "jogo", "casa", "--from-local"]);
    assert!(ok, "{v}");
    assert_eq!(v["data"]["blocked"], false);
    assert_eq!(v["data"]["repo"], "Jogo");
    assert!(store.join("Jogo.git").join("HEAD").is_file());
    let (ok, v) = sb.json(&["lfs", "backend", "show", "casa"]);
    assert!(ok, "{v}");
    assert_eq!(v["data"]["repos"][0]["repo"], "Jogo");
    assert_eq!(v["data"]["shared"], true);
}
