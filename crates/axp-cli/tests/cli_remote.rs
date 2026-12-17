//! Testes de integração de `axp remote`.
//!
//! O binário roda com `AXP_HOME`, `AXP_RCLONE_CONFIG`, `RCLONE_CONFIG` e as pastas do usuário
//! numa pasta temporária em `target/test-tmp` (constituição, princípio VII). Nenhum teste usa o
//! `rclone.conf` real nem fala com serviços de verdade: o destino é uma pasta local e o SFTP
//! aponta para uma porta fechada de 127.0.0.1.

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
        let s = Sandbox {
            dir: tempfile::Builder::new()
                .prefix("axp-cli-remote-")
                .tempdir_in(root)
                .unwrap(),
        };
        std::fs::create_dir_all(s.user()).unwrap();
        s
    }

    fn path(&self) -> &Path {
        self.dir.path()
    }

    fn user(&self) -> PathBuf {
        self.path().join("user")
    }

    fn conf(&self) -> PathBuf {
        self.path().join("rclone.conf")
    }

    fn envs(&self) -> Vec<(&'static str, PathBuf)> {
        vec![
            ("AXP_HOME", self.path().join("home")),
            ("AXP_LOCATION_FILE", self.path().join("location.json")),
            ("AXP_RCLONE_CONFIG", self.conf()),
            ("RCLONE_CONFIG", self.conf()),
            ("RCLONE_CACHE_DIR", self.user().join("rclone-cache")),
            ("APPDATA", self.user()),
            ("LOCALAPPDATA", self.user()),
            ("USERPROFILE", self.user()),
            ("HOME", self.user()),
            ("XDG_CONFIG_HOME", self.user()),
            ("XDG_CACHE_HOME", self.user()),
        ]
    }

    fn json_input(&self, args: &[&str], stdin: Option<&str>) -> (bool, Value, String) {
        let mut cmd = Command::cargo_bin("axp").unwrap();
        cmd.envs(self.envs()).args(args).arg("--json");
        if let Some(i) = stdin {
            cmd.write_stdin(i);
        }
        let out = cmd.output().unwrap();
        let raw = String::from_utf8_lossy(&out.stdout).into_owned();
        let v: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
            panic!(
                "saída não é JSON ({e}): {raw}\n{}",
                String::from_utf8_lossy(&out.stderr)
            )
        });
        (out.status.success(), v, raw)
    }

    fn json(&self, args: &[&str]) -> (bool, Value) {
        let (ok, v, _) = self.json_input(args, None);
        (ok, v)
    }
}

#[test]
fn cadastra_testa_copia_e_remove() {
    let sb = Sandbox::new();
    let dst = sb.path().join("destino");
    let src = sb.path().join("origem");
    std::fs::create_dir_all(dst.join("Backups").join("p")).unwrap();
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("a.bin"), vec![9u8; 12_345]).unwrap();
    std::fs::write(dst.join("Backups").join("p").join("antigo.txt"), b"fica").unwrap();

    let (ok, info) = sb.json(&["remote", "info"]);
    assert!(ok, "{info}");
    assert!(
        info["data"]["version"]
            .as_str()
            .unwrap()
            .starts_with("rclone v")
    );
    assert_eq!(
        PathBuf::from(info["data"]["config"].as_str().unwrap()),
        sb.conf()
    );

    let dst_s = dst.display().to_string();
    let (ok, v) = sb.json(&[
        "remote",
        "add",
        "pasta",
        "--kind",
        "local",
        "--set",
        &format!("remote={dst_s}"),
        "--root",
        "Backups",
    ]);
    assert!(ok, "{v}");
    assert_eq!(v["data"]["remote"]["base"], "pasta:Backups");

    // Senha pela entrada padrão: nunca aparece na saída nem no histórico.
    let (ok, v, raw) = sb.json_input(
        &[
            "remote",
            "add",
            "box",
            "--kind",
            "sftp",
            "--set",
            "host=127.0.0.1",
            "--set",
            "port=1",
            "--set",
            "user=u1",
            "--secret-stdin",
            "pass",
        ],
        Some("SENHA-DO-STDIN\n"),
    );
    assert!(ok, "{v}");
    assert!(!raw.contains("SENHA-DO-STDIN"), "{raw}");
    assert_eq!(v["data"]["remote"]["secrets"]["pass"], true);
    assert!(
        !std::fs::read_to_string(sb.conf())
            .unwrap()
            .contains("SENHA-DO-STDIN")
    );

    let (ok, v) = sb.json(&[
        "remote",
        "add",
        "pasta",
        "--kind",
        "local",
        "--set",
        &format!("remote={dst_s}"),
    ]);
    assert!(!ok);
    assert_eq!(v["error"]["code"], "duplicate_remote");

    let (_, v) = sb.json(&["remote", "test", "pasta"]);
    assert_eq!(v["data"]["status"], "ok");
    let (_, v) = sb.json(&["remote", "test", "box"]);
    assert_eq!(v["data"]["status"], "unreachable", "{v}");

    let (ok, v) = sb.json(&[
        "remote",
        "set",
        "pasta",
        "--transfers",
        "2",
        "--bwlimit",
        "08:00,5M 23:00,off",
        "--daily-cap",
        "1G",
    ]);
    assert!(ok, "{v}");
    assert_eq!(v["data"]["remote"]["settings"]["transfers"], 2);
    assert!(
        v["data"]["cli"]
            .as_str()
            .unwrap()
            .contains("--daily-cap 1G")
    );

    let src_s = src.display().to_string();
    let (ok, v) = sb.json(&["remote", "copy", &src_s, "pasta", "--to", "p", "--dry-run"]);
    assert!(ok, "{v}");
    assert_eq!(v["data"]["files"], 1);
    let (ok, v) = sb.json(&["remote", "copy", &src_s, "pasta", "--to", "p"]);
    assert!(ok, "{v}");
    assert_eq!(v["data"]["bytes"], 12_345);
    assert_eq!(v["data"]["dest"], "pasta:Backups/p");
    assert!(
        v["data"]["rclone"]
            .as_str()
            .unwrap()
            .starts_with("rclone copy ")
    );
    assert!(dst.join("Backups").join("p").join("antigo.txt").exists());
    assert!(dst.join("Backups").join("p").join("a.bin").exists());

    let (_, v) = sb.json(&["remote", "status", "pasta"]);
    assert_eq!(v["data"]["uploaded_24h"], 12_345);
    assert!(v["data"]["usage"]["total"].as_u64().unwrap() > 0);

    let (ok, v) = sb.json(&["remote", "authorize", "pasta"]);
    assert!(!ok);
    assert_eq!(v["error"]["code"], "invalid_remote");

    let (ok, v) = sb.json(&["remote", "remove", "box"]);
    assert!(ok, "{v}");
    let (_, v) = sb.json(&["remote", "list"]);
    assert_eq!(v["data"].as_array().unwrap().len(), 1);

    let (_, hist) = sb.json(&["activity", "list", "--limit", "50"]);
    let text = hist.to_string();
    assert!(!text.contains("SENHA-DO-STDIN"), "{text}");
    assert!(text.contains("axp remote copy"), "{text}");
}
