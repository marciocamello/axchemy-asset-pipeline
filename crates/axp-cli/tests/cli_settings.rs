//! Testes de integração de `axp home`, `axp settings` e `axp schedule config` (spec 007).
//!
//! Tudo em `target/test-tmp`, com `AXP_LOCATION_FILE` e as pastas do usuário falsas: nada é
//! gravado no `%APPDATA%` real, no cofre do Windows ou no Agendador.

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
        let root = std::path::absolute(&root).unwrap();
        Sandbox {
            dir: tempfile::Builder::new()
                .prefix("axp-cli-settings-")
                .tempdir_in(root)
                .unwrap(),
        }
    }

    fn path(&self) -> &Path {
        self.dir.path()
    }

    fn location(&self) -> PathBuf {
        self.path().join("location.json")
    }

    /// Sem `AXP_HOME`: a pasta vem do arquivo de localização de teste.
    fn run(&self, args: &[&str], home: Option<&Path>) -> (i32, Value) {
        let user = self.path().join("user");
        let mut cmd = Command::cargo_bin("axp").unwrap();
        cmd.env_remove("AXP_HOME")
            .env_remove("AXP_RCLONE_CONFIG")
            .env("AXP_LOCATION_FILE", self.location())
            .env("APPDATA", &user)
            .env("LOCALAPPDATA", &user)
            .env("USERPROFILE", &user)
            .env("HOME", &user);
        if let Some(h) = home {
            cmd.env("AXP_HOME", h);
        }
        let out = cmd.args(args).arg("--json").output().unwrap();
        let v: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
            panic!(
                "saída não é JSON ({e}): {}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            )
        });
        (out.status.code().unwrap_or(-1), v)
    }
}

#[test]
fn sem_pasta_escolhida_o_desenvolvimento_nao_inventa_uma() {
    let s = Sandbox::new();
    let (code, v) = s.run(&["home"], None);
    assert_ne!(code, 0);
    assert_eq!(v["error"]["code"], "home_not_set", "{v}");
    assert!(!s.path().join("user").exists());
}

#[test]
fn pasta_escolhida_e_usada_e_target_e_recusada() {
    let s = Sandbox::new();
    // Toda pasta de teste fica dentro da target/ do Cargo: `home set` precisa recusar.
    let dados = s.path().join("dados");
    let (code, v) = s.run(&["home", "set", dados.to_str().unwrap()], None);
    assert_ne!(code, 0);
    assert_eq!(v["error"]["code"], "invalid_home", "{v}");
    assert!(!s.location().exists());

    // Escolha gravada (como o app grava): `axp home` passa a usá-la.
    let text = serde_json::json!({ "data_dir": dados }).to_string();
    std::fs::write(s.location(), text).unwrap();
    let (code, v) = s.run(&["home"], None);
    assert_eq!(code, 0, "{v}");
    assert_eq!(v["data"]["source"], "chosen");
    assert_eq!(v["data"]["root"], dados.to_str().unwrap());
}

#[test]
fn ferramentas_com_versao_ou_instalacao() {
    let s = Sandbox::new();
    let home = s.path().join("home");
    let (code, v) = s.run(&["tools"], Some(&home));
    assert_eq!(code, 0, "{v}");
    let tools = v["data"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 4);
    for t in tools {
        assert!(
            t["install"].as_str().unwrap().starts_with("winget install"),
            "{t}"
        );
    }
}

#[test]
fn ajustes_e_axp_das_tarefas() {
    let s = Sandbox::new();
    let home = s.path().join("home");
    let (code, v) = s.run(&["settings", "show"], Some(&home));
    assert_eq!(code, 0, "{v}");
    assert_eq!(v["data"]["home"]["source"], "env");
    assert_eq!(v["data"]["secrets"]["effective"], "file");
    assert_eq!(v["data"]["scheduler"]["effective"], "folder");
    assert!(v["data"]["axp"]["configured"].is_null());

    let axp = s.path().join("bin").join("axp.exe");
    std::fs::create_dir_all(axp.parent().unwrap()).unwrap();
    std::fs::write(&axp, "").unwrap();
    let (code, v) = s.run(
        &["schedule", "config", "--axp", axp.to_str().unwrap()],
        Some(&home),
    );
    assert_eq!(code, 0, "{v}");
    assert_eq!(v["data"]["axp"]["effective"], axp.to_str().unwrap());
    assert_eq!(v["data"]["axp"]["found"], true);

    let (_, v) = s.run(&["schedule", "info"], Some(&home));
    assert_eq!(v["data"]["axp"], axp.to_str().unwrap(), "{v}");

    let (code, v) = s.run(&["settings", "set", "--secrets", "nuvem"], Some(&home));
    assert_ne!(code, 0);
    assert_eq!(v["error"]["code"], "invalid_setting");

    let (code, v) = s.run(&["settings", "set", "--axp", "auto"], Some(&home));
    assert_eq!(code, 0, "{v}");
    assert!(v["data"]["axp"]["configured"].is_null());
    assert!(!s.path().join("user").exists());
}
