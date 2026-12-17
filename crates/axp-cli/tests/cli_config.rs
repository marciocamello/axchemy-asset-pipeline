//! Testes de integração de `axp config export|import` (spec 010).
//!
//! Duas pastas de dados falsas em `target/test-tmp`; nada do PC real é lido ou gravado.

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
                .prefix("axp-cli-config-")
                .tempdir_in(root)
                .unwrap(),
        }
    }

    fn p(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn run(&self, home: &str, args: &[&str]) -> (bool, Value) {
        let user = self.p("user");
        let out = Command::cargo_bin("axp")
            .unwrap()
            .env("AXP_HOME", self.p(home))
            .env("AXP_RCLONE_CONFIG", self.p("rclone.conf"))
            .env("APPDATA", &user)
            .env("LOCALAPPDATA", &user)
            .env("USERPROFILE", &user)
            .env("HOME", &user)
            .args(args)
            .arg("--json")
            .output()
            .unwrap();
        let v: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
            panic!(
                "saída não é JSON ({e}): {}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            )
        });
        (out.status.success(), v)
    }
}

#[test]
fn exporta_previa_e_importa() {
    let s = Sandbox::new();
    let store = s.p("store");
    let (ok, v) = s.run(
        "a",
        &[
            "lfs",
            "backend",
            "add",
            "casa",
            "--kind",
            "local",
            "--path",
            store.to_str().unwrap(),
        ],
    );
    assert!(ok, "{v}");
    let (ok, v) = s.run(
        "b",
        &["settings", "set", "--theme", "light", "--language", "en"],
    );
    assert!(ok, "{v}");
    assert_eq!(v["data"]["theme"], "light");

    let file = s.p("saida.axpbackup");
    let f = file.to_str().unwrap();
    let (ok, v) = s.run("a", &["config", "export", f]);
    assert!(ok, "{v}");
    assert_eq!(v["data"]["manifest"]["counts"]["backends"], 1);
    assert_eq!(v["data"]["manifest"]["has_secrets"], false);

    // Prévia: nada muda.
    let (ok, v) = s.run("b", &["config", "import", f]);
    assert!(ok, "{v}");
    let backends = v["data"]["sections"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["section"] == "backends")
        .unwrap()
        .clone();
    assert_eq!(backends["items"][0]["state"], "new", "{v}");
    let (_, v) = s.run("b", &["lfs", "backend", "list"]);
    assert_eq!(v["data"].as_array().unwrap().len(), 0);

    let (ok, v) = s.run("b", &["config", "import", f, "--apply"]);
    assert!(ok, "{v}");
    assert_eq!(v["data"]["added"], 1);
    let safety = PathBuf::from(v["data"]["safety_backup"].as_str().unwrap());
    assert!(safety.is_file());
    let (_, v) = s.run("b", &["lfs", "backend", "list"]);
    assert_eq!(v["data"].as_array().unwrap().len(), 1);
    // Preferências e ajustes da máquina daqui ficam como estavam.
    let (_, v) = s.run("b", &["settings", "show"]);
    assert_eq!(v["data"]["theme"], "light");
    assert_eq!(v["data"]["language"], "en");

    let (ok, v) = s.run(
        "b",
        &["config", "import", s.p("nada.axpbackup").to_str().unwrap()],
    );
    assert!(!ok);
    assert_eq!(v["error"]["code"], "io", "{v}");
}
