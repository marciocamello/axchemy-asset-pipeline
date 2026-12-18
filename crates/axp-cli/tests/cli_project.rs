//! Testes de integração da CLI `axp`.
//!
//! Cada teste roda o binário com AXP_HOME, APPDATA, LOCALAPPDATA, USERPROFILE e HOME apontando
//! para uma pasta temporária em `target/test-tmp` (constituição, princípio VII). O ambiente é
//! só do processo filho; nada da máquina é lido ou alterado.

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
        // Caminho absoluto sem "..", igual ao que a CLI mostra.
        let root = std::path::absolute(&root).unwrap();
        Sandbox {
            dir: tempfile::Builder::new()
                .prefix("axp-cli-")
                .tempdir_in(root)
                .unwrap(),
        }
    }

    fn home(&self) -> PathBuf {
        self.dir.path().join("home")
    }

    fn axp(&self) -> Command {
        let fake_user = self.dir.path().join("user");
        let mut cmd = Command::cargo_bin("axp").unwrap();
        cmd.env("AXP_HOME", self.home())
            .env("AXP_LOCATION_FILE", self.dir.path().join("location.json"))
            .env("APPDATA", &fake_user)
            .env("LOCALAPPDATA", &fake_user)
            .env("USERPROFILE", &fake_user)
            .env("HOME", &fake_user);
        cmd
    }

    fn json(&self, args: &[&str]) -> (bool, Value) {
        let out = self.axp().args(args).arg("--json").output().unwrap();
        let v: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
            panic!(
                "saída não é JSON ({e}): {}",
                String::from_utf8_lossy(&out.stdout)
            )
        });
        (out.status.success(), v)
    }

    fn unreal_project(&self, name: &str) -> PathBuf {
        let dir = self.dir.path().join("projetos").join(name);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(format!("{name}.uproject")),
            r#"{"FileVersion":3,"EngineAssociation":"5.4"}"#,
        )
        .unwrap();
        dir
    }
}

#[test]
fn qualquer_repositorio_git_vira_projeto_generico() {
    let s = Sandbox::new();
    let dir = s.dir.path().join("projetos").join("docs-site");
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    let path = dir.to_string_lossy().to_string();
    let (ok, v) = s.json(&["project", "create", "site", "--path", &path]);
    assert!(ok, "{v}");
    assert_eq!(v["data"]["project"]["kind"], "generic");
    assert_eq!(v["data"]["project"]["name"], "docs-site");
    assert!(v["data"]["project"].get("uproject").is_none());

    // An Unreal project can be registered as generic on purpose.
    let u = s.unreal_project("Jogo");
    let (ok, v) = s.json(&[
        "project",
        "create",
        "jogo",
        "--path",
        &u.to_string_lossy(),
        "--kind",
        "generic",
    ]);
    assert!(!ok);
    assert_eq!(v["error"]["code"], "not_a_git_repo");
    let (ok, v) = s.json(&["project", "create", "jogo", "--path", &u.to_string_lossy()]);
    assert!(ok, "{v}");
    assert_eq!(v["data"]["project"]["kind"], "unreal");
}

#[test]
fn home_usa_axp_home() {
    let s = Sandbox::new();
    let (ok, v) = s.json(&["home"]);
    assert!(ok);
    assert_eq!(v["data"]["source"], "env");
    assert_eq!(v["data"]["root"], s.home().to_string_lossy().as_ref());
}

#[test]
fn ciclo_completo_de_projeto() {
    let s = Sandbox::new();
    let path = s.unreal_project("MeuJogo");
    let path_str = path.to_string_lossy().to_string();

    let (ok, v) = s.json(&["project", "list"]);
    assert!(ok);
    assert_eq!(v["data"].as_array().unwrap().len(), 0);

    let (ok, v) = s.json(&[
        "project",
        "create",
        "meujogo",
        "--path",
        &path_str,
        "--repo",
        "dono/meujogo-lfs-test",
    ]);
    assert!(ok, "{v}");
    assert_eq!(v["data"]["project"]["name"], "MeuJogo");
    assert_eq!(v["data"]["project"]["engine"], "5.4");
    // `--repo dono/nome` (formato antigo) continua aceito e vira a URL do GitHub.
    assert_eq!(
        v["data"]["project"]["code"]["remote"],
        "https://github.com/dono/meujogo-lfs-test.git"
    );

    let (ok, v) = s.json(&["project", "list"]);
    assert!(ok);
    assert_eq!(v["data"][0]["id"], "meujogo");

    let (ok, v) = s.json(&["project", "show", "meujogo"]);
    assert!(ok);
    assert_eq!(v["data"]["code"]["branch"], "main");

    let (ok, v) = s.json(&["activity", "list"]);
    assert!(ok);
    assert_eq!(v["data"][0]["action"], "project create");
    assert!(
        v["data"][0]["cli"]
            .as_str()
            .unwrap()
            .starts_with("axp project create meujogo")
    );

    let (ok, _) = s.json(&["project", "remove", "meujogo"]);
    assert!(ok);
    assert!(path.join("MeuJogo.uproject").exists());
    let (_, v) = s.json(&["project", "list"]);
    assert_eq!(v["data"].as_array().unwrap().len(), 0);
}

#[test]
fn erros_tem_codigo_e_saida_diferente_de_zero() {
    let s = Sandbox::new();
    let path = s.unreal_project("Jogo");
    let path_str = path.to_string_lossy().to_string();

    let (ok, v) = s.json(&["project", "create", "Jogo", "--path", &path_str]);
    assert!(!ok);
    assert_eq!(v["error"]["code"], "invalid_id");

    let vazio = s.dir.path().join("vazio");
    std::fs::create_dir_all(&vazio).unwrap();
    let (ok, v) = s.json(&["project", "create", "x", "--path", &vazio.to_string_lossy()]);
    assert!(!ok);
    assert_eq!(v["error"]["code"], "not_a_git_repo");
    let (ok, v) = s.json(&[
        "project",
        "create",
        "x",
        "--path",
        &vazio.to_string_lossy(),
        "--kind",
        "unreal",
    ]);
    assert!(!ok);
    assert_eq!(v["error"]["code"], "no_uproject");

    let (ok, v) = s.json(&[
        "project",
        "create",
        "jogo",
        "--path",
        &path_str,
        "--remote",
        "https://usuario:senha@git.local/jogo.git",
    ]);
    assert!(!ok);
    assert_eq!(v["error"]["code"], "invalid_repo");

    let (ok, v) = s.json(&[
        "project",
        "create",
        "jogo",
        "--path",
        &path_str,
        "--remote",
        "git@gitlab.com:time/jogo.git",
    ]);
    assert!(ok, "{v}");
    assert_eq!(
        v["data"]["project"]["code"]["remote"],
        "git@gitlab.com:time/jogo.git"
    );
    let (ok, v) = s.json(&["project", "create", "jogo", "--path", &path_str]);
    assert!(!ok);
    assert_eq!(v["error"]["code"], "duplicate_id");

    let (ok, v) = s.json(&["project", "show", "nao-existe"]);
    assert!(!ok);
    assert_eq!(v["error"]["code"], "project_not_found");
}

#[test]
fn nada_e_escrito_fora_da_sandbox() {
    let s = Sandbox::new();
    let path = s.unreal_project("Jogo");
    let (ok, _) = s.json(&[
        "project",
        "create",
        "jogo",
        "--path",
        &path.to_string_lossy(),
    ]);
    assert!(ok);
    assert!(s.home().join("config.json").exists());
    assert!(s.home().join("axchemy.db").exists());
    // A "pasta do usuário" falsa continua vazia: a CLI usou só AXP_HOME.
    assert!(!s.dir.path().join("user").exists());
}
