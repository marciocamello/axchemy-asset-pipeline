//! Testes de integração de `axp backup`.
//!
//! Tudo em `target/test-tmp`: `AXP_HOME` (logo, senhas em `secrets.json` e cache do restic
//! dentro dele, nunca no Gerenciador de Credenciais), `rclone.conf`, repositório Restic e a
//! pasta de destino. Nenhum serviço real é usado.

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use serde_json::Value;

const SENHA: &str = "senha-cli-teste-456";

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
                .prefix("axp-cli-backup-")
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
            ("RESTIC_CACHE_DIR", self.user().join("restic-cache")),
            ("APPDATA", self.user()),
            ("LOCALAPPDATA", self.user()),
            ("USERPROFILE", self.user()),
            ("HOME", self.user()),
            ("XDG_CONFIG_HOME", self.user()),
            ("XDG_CACHE_HOME", self.user()),
            // O registro do projeto pode chamar o git: config isolada, nada sobe de target/.
            ("GIT_CONFIG_GLOBAL", self.path().join("gitconfig")),
            ("GIT_CONFIG_NOSYSTEM", "1".into()),
            ("GIT_TERMINAL_PROMPT", "0".into()),
            ("GIT_CEILING_DIRECTORIES", self.path().to_path_buf()),
        ]
    }

    fn run(&self, args: &[&str], stdin: Option<&str>) -> (bool, Value, String) {
        let mut cmd = Command::cargo_bin("axp").unwrap();
        cmd.envs(self.envs()).args(args).arg("--json");
        if let Some(i) = stdin {
            cmd.write_stdin(i);
        }
        let out = cmd.output().unwrap();
        let raw = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let v: Value = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|e| panic!("saída não é JSON ({e}): {raw}"));
        (out.status.success(), v, raw)
    }

    fn ok(&self, args: &[&str]) -> Value {
        let (ok, v, raw) = self.run(args, None);
        assert!(ok, "{args:?}: {raw}");
        v
    }
}

#[test]
fn repositorio_backup_snapshots_check_e_restauracao() {
    let sb = Sandbox::new();
    let dst = sb.path().join("destino");
    std::fs::create_dir_all(&dst).unwrap();
    let proj = sb.path().join("Demo");
    for (p, c) in [
        ("Demo.uproject", "{}"),
        ("Content/Mapa.umap", "mapa"),
        ("Saved/Logs/x.log", "log"),
    ] {
        let f = proj.join(p);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, c).unwrap();
    }

    let info = sb.ok(&["backup", "info"]);
    assert!(
        info["data"]["restic"]
            .as_str()
            .unwrap()
            .starts_with("restic ")
    );
    assert_eq!(info["data"]["secrets"]["kind"], "file");

    sb.ok(&[
        "remote",
        "add",
        "destino",
        "--kind",
        "local",
        "--set",
        &format!("remote={}", dst.display()),
        "--root",
        "AxChemy",
    ]);
    sb.ok(&[
        "project",
        "create",
        "demo",
        "--path",
        &proj.display().to_string(),
    ]);

    // Senha pela entrada padrão; nunca aparece na saída.
    let (ok, v, raw) = sb.run(
        &[
            "backup",
            "repo",
            "add",
            "r1",
            "--remote",
            "destino",
            "--path",
            "restic/r1",
            "--init",
            "--password-stdin",
        ],
        Some(&format!("{SENHA}\n")),
    );
    assert!(ok, "{raw}");
    assert!(!raw.contains(SENHA));
    assert_eq!(
        v["data"]["repo"]["location"],
        "rclone:destino:AxChemy/restic/r1"
    );

    // Senha importada de arquivo, errada: recusa.
    let pw = sb.path().join("senha.txt");
    std::fs::write(&pw, "errada\n").unwrap();
    let (ok, v, _) = sb.run(
        &[
            "backup",
            "repo",
            "add",
            "r1b",
            "--remote",
            "destino",
            "--path",
            "restic/r1",
            "--password-file",
            &pw.display().to_string(),
        ],
        None,
    );
    assert!(!ok);
    assert_eq!(v["error"]["code"], "wrong_password");

    let j = sb.ok(&["backup", "job", "add", "--project", "demo", "--repo", "r1"]);
    assert_eq!(j["data"]["job"]["id"], "proj-demo");
    let run = sb.ok(&["backup", "run", "proj-demo"]);
    assert_eq!(run["data"]["files"], 2);
    let snap = run["data"]["snapshot"].as_str().unwrap().to_string();

    let list = sb.ok(&["backup", "snapshots", "r1", "--project", "demo"]);
    assert_eq!(list["data"].as_array().unwrap().len(), 1);
    let none = sb.ok(&["backup", "snapshots", "r1", "--project", "outro"]);
    assert!(none["data"].as_array().unwrap().is_empty());

    let chk = sb.ok(&["backup", "check", "r1", "--subset", "100%"]);
    assert_eq!(chk["data"]["ok"], true);

    let out = sb.path().join("restaurado");
    let r = sb.ok(&[
        "backup",
        "restore",
        "r1",
        &snap,
        "--to",
        &out.display().to_string(),
    ]);
    assert!(r["data"]["files"].as_u64().unwrap() >= 2);
    assert_eq!(
        std::fs::read_to_string(out.join("Content/Mapa.umap")).unwrap(),
        "mapa"
    );
    assert!(!out.join("Saved").exists());
    // De novo no mesmo lugar: recusa (não sobrescreve).
    let (ok, v, _) = sb.run(
        &[
            "backup",
            "restore",
            "r1",
            &snap,
            "--to",
            &out.display().to_string(),
        ],
        None,
    );
    assert!(!ok);
    assert_eq!(v["error"]["code"], "restore_refused");

    let t = sb.ok(&["backup", "restore-test", "r1"]);
    assert_eq!(t["data"]["ok"], true);

    // Retenção sem política: recusa; com política, só simula.
    let (ok, v, _) = sb.run(&["backup", "forget", "r1"], None);
    assert!(!ok);
    assert_eq!(v["error"]["code"], "prune_refused");
    sb.ok(&["backup", "repo", "set", "r1", "--keep-daily", "7"]);
    let f = sb.ok(&["backup", "forget", "r1"]);
    assert_eq!(f["data"]["applied"], false);
    let (ok, v, _) = sb.run(
        &["backup", "forget", "r1", "--apply", "--confirm", "r1"],
        None,
    );
    assert!(!ok, "limpeza desligada por padrão");
    assert_eq!(v["error"]["code"], "prune_refused");

    let hist = sb.ok(&["activity", "list", "--limit", "100"]).to_string();
    assert!(!hist.contains(SENHA), "{hist}");
    assert!(hist.contains("axp backup run proj-demo"), "{hist}");
    let conf = std::fs::read_to_string(sb.path().join("home/config.json")).unwrap();
    assert!(!conf.contains(SENHA));
}
