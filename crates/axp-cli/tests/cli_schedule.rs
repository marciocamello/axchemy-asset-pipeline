//! Testes de integração de `axp schedule`.
//!
//! Tudo em `target/test-tmp`. Com `AXP_HOME` de teste o "agendador" é a pasta
//! `<pasta de dados>\scheduler` (D-028): nenhuma tarefa é registrada no Agendador do Windows e
//! nenhuma tarefa dele é lida.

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
                .prefix("axp-cli-schedule-")
                .tempdir_in(root)
                .unwrap(),
        };
        std::fs::create_dir_all(s.user()).unwrap();
        std::fs::create_dir_all(s.home()).unwrap();
        s
    }

    fn path(&self) -> &Path {
        self.dir.path()
    }

    fn user(&self) -> PathBuf {
        self.path().join("user")
    }

    fn home(&self) -> PathBuf {
        self.path().join("home")
    }

    /// Ambiente isolado. Sem `AXP_HOME`: cada chamada passa `--home` (como a tarefa faz).
    fn cmd(&self) -> Command {
        let mut cmd = Command::cargo_bin("axp").unwrap();
        let conf = self.home().join("rclone.conf");
        cmd.env_remove("AXP_HOME")
            .env("AXP_LOCATION_FILE", self.path().join("location.json"))
            .env_remove("AXP_RCLONE_CONFIG")
            .env("RCLONE_CONFIG", &conf)
            .env("RCLONE_CACHE_DIR", self.user().join("rclone-cache"))
            .env("RESTIC_CACHE_DIR", self.user().join("restic-cache"))
            .env("APPDATA", self.user())
            .env("LOCALAPPDATA", self.user())
            .env("USERPROFILE", self.user())
            .env("HOME", self.user())
            .env("XDG_CONFIG_HOME", self.user())
            .env("XDG_CACHE_HOME", self.user())
            .env("GIT_CONFIG_GLOBAL", self.path().join("gitconfig"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_CEILING_DIRECTORIES", self.path());
        cmd
    }

    fn run(&self, args: &[&str], stdin: Option<&str>) -> (i32, Value, String) {
        let mut cmd = self.cmd();
        cmd.arg("--home").arg(self.home()).args(args).arg("--json");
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
        (out.status.code().unwrap_or(-1), v, raw)
    }

    fn ok(&self, args: &[&str]) -> Value {
        let (code, v, raw) = self.run(args, None);
        assert_eq!(code, 0, "{args:?}: {raw}");
        v
    }
}

fn utf16(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes[2..]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes(*c))
        .collect();
    String::from_utf16(&units).unwrap()
}

fn between<'a>(s: &'a str, a: &str, b: &str) -> &'a str {
    let i = s.find(a).unwrap() + a.len();
    let j = s[i..].find(b).unwrap() + i;
    &s[i..j]
}

#[test]
fn agenda_executa_como_a_tarefa_e_remove() {
    let sb = Sandbox::new();
    let dst = sb.path().join("destino");
    std::fs::create_dir_all(&dst).unwrap();
    let proj = sb.path().join("Demo");
    std::fs::create_dir_all(proj.join("Content")).unwrap();
    std::fs::write(proj.join("Demo.uproject"), "{}").unwrap();
    std::fs::write(proj.join("Content/Mapa.umap"), "mapa").unwrap();

    let info = sb.ok(&["schedule", "info"]);
    assert_eq!(info["data"]["scheduler"]["kind"], "folder");
    assert_eq!(info["data"]["axp_found"], true);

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
    let (code, _, raw) = sb.run(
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
        Some("senha-agenda-1\n"),
    );
    assert_eq!(code, 0, "{raw}");
    sb.ok(&["backup", "job", "add", "--project", "demo", "--repo", "r1"]);

    // Sem horário: recusa. Dia inválido: recusa.
    let (code, v, _) = sb.run(&["schedule", "add", "--backup", "proj-demo"], None);
    assert_ne!(code, 0);
    assert_eq!(v["error"]["code"], "invalid_schedule");
    let (code, v, _) = sb.run(
        &[
            "schedule", "add", "--check", "r1", "--weekly", "dia", "--at", "04:00",
        ],
        None,
    );
    assert_ne!(code, 0);
    assert_eq!(v["error"]["code"], "invalid_schedule");

    let add = sb.ok(&[
        "schedule",
        "add",
        "--backup",
        "proj-demo",
        "--daily",
        "03:00",
        "--ac-only",
        "true",
    ]);
    let s = &add["data"]["schedule"];
    assert_eq!(s["id"], "bk-proj-demo");
    assert_eq!(s["task"], r"\AxChemy\bk-proj-demo");
    assert_eq!(s["registered"], true);
    sb.ok(&[
        "schedule", "add", "--check", "r1", "--weekly", "seg,sex", "--at", "4:00",
    ]);

    let xml_path = sb.home().join("scheduler/AxChemy/bk-proj-demo.xml");
    let xml = utf16(&std::fs::read(&xml_path).unwrap());
    assert!(xml.contains("<DisallowStartIfOnBatteries>true</DisallowStartIfOnBatteries>"));
    let check_xml =
        utf16(&std::fs::read(sb.home().join("scheduler/AxChemy/check-r1.xml")).unwrap());
    assert!(check_xml.contains("<DaysOfWeek><Monday /><Friday /></DaysOfWeek>"));

    // O que o Agendador faria: roda o programa e os argumentos do XML, sem AXP_HOME.
    let program = between(&xml, "<Command>", "</Command>").to_string();
    let args = between(&xml, "<Arguments>", "</Arguments>").replace("&quot;", "\"");
    assert!(Path::new(&program).is_file(), "{program}");
    assert!(args.ends_with("schedule exec bk-proj-demo"), "{args}");
    let home_arg = between(&args, "--home ", " schedule")
        .trim_matches('"')
        .to_string();
    assert_eq!(PathBuf::from(&home_arg), sb.home());
    let out = sb
        .cmd()
        .args(["--home", &home_arg, "schedule", "exec", "bk-proj-demo"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );

    let run = sb.ok(&["schedule", "run", "check-r1"]);
    assert_eq!(run["data"]["ok"], true);
    assert_eq!(run["data"]["origin"], "manual");

    let runs = sb.ok(&["schedule", "runs"]);
    let runs = runs["data"].as_array().unwrap();
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[1]["origin"], "agendador");
    assert_eq!(runs[1]["schedule"], "bk-proj-demo");
    assert_eq!(runs[1]["ok"], true);

    let list = sb.ok(&["schedule", "list"]);
    let bk = list["data"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "bk-proj-demo")
        .unwrap()
        .clone();
    assert_eq!(bk["last_run"]["ok"], true);
    assert_eq!(bk["last_run"]["origin"], "agendador");
    assert!(bk["next_run"].as_str().unwrap().ends_with("T03:00"));

    let off = sb.ok(&["schedule", "disable", "bk-proj-demo"]);
    assert!(off["data"]["schedule"]["next_run"].is_null());
    let xml = utf16(&std::fs::read(&xml_path).unwrap());
    assert!(xml.contains("    <Enabled>false</Enabled>"));
    sb.ok(&["schedule", "enable", "bk-proj-demo"]);
    sb.ok(&["schedule", "set", "bk-proj-demo", "--daily", "22:15"]);
    let xml = utf16(&std::fs::read(&xml_path).unwrap());
    assert!(xml.contains("T22:15:00</StartBoundary>"));

    // Trabalho em uso por agendamento não sai.
    let (code, v, _) = sb.run(&["backup", "job", "remove", "proj-demo"], None);
    assert_ne!(code, 0);
    assert_eq!(v["error"]["code"], "used_by_schedule");

    sb.ok(&["schedule", "remove", "bk-proj-demo"]);
    assert!(!xml_path.exists());
    let (code, v, _) = sb.run(&["schedule", "show", "bk-proj-demo"], None);
    assert_ne!(code, 0);
    assert_eq!(v["error"]["code"], "schedule_not_found");

    let hist = sb.ok(&["activity", "list", "--limit", "100"]).to_string();
    for cli in [
        "axp schedule add --backup proj-demo --daily 03:00 --ac-only true",
        "axp schedule exec bk-proj-demo",
        "axp schedule run check-r1",
        "axp schedule disable bk-proj-demo",
        "axp schedule remove bk-proj-demo",
    ] {
        assert!(hist.contains(cli), "{cli}: {hist}");
    }
}
