//! Chamadas ao `restic` (spec 005).
//!
//! - A senha vai só por `RESTIC_PASSWORD` no ambiente do processo filho; nunca em argumento.
//! - `RCLONE_CONFIG` vai junto, para o `rclone serve restic` usar o mesmo `rclone.conf` do app.
//! - O cache fica em `--cache-dir` quando há um (desenvolvimento e testes sempre têm).
//! - Toda saída é `--json`; erros chegam em stderr como `{"message_type":"exit_error",...}`.

use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

const QUICK_LIMIT: Duration = Duration::from_secs(600);
const LONG_LIMIT: Duration = Duration::from_secs(24 * 3600);

/// Programa do restic e o ambiente comum a todas as chamadas.
#[derive(Debug, Clone)]
pub struct ResticRunner {
    program: OsString,
    rclone_config: Option<PathBuf>,
    env: Vec<(OsString, OsString)>,
}

/// Um repositório aberto: endereço, senha e opções.
#[derive(Clone)]
pub struct Repo {
    pub location: String,
    pub password: String,
    pub cache_dir: Option<PathBuf>,
    /// `--bwlimit` repassado ao `rclone serve restic`.
    pub bwlimit: Option<String>,
}

impl std::fmt::Debug for Repo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Repo")
            .field("location", &self.location)
            .field("password", &"***")
            .finish()
    }
}

#[derive(Debug, Clone)]
pub struct ResticOutput {
    pub success: bool,
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

/// Progresso de um backup (linhas `message_type: status`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Progress {
    #[serde(default)]
    pub percent_done: f64,
    #[serde(default)]
    pub total_files: u64,
    #[serde(default)]
    pub files_done: u64,
    #[serde(default)]
    pub total_bytes: u64,
    #[serde(default)]
    pub bytes_done: u64,
    #[serde(default)]
    pub seconds_elapsed: u64,
}

pub type ProgressFn = Arc<dyn Fn(Progress) + Send + Sync>;

/// Recebe cada linha de stdout assim que chega.
type LineFn = Box<dyn Fn(&str) + Send>;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct BackupSummary {
    #[serde(default)]
    pub files_new: u64,
    #[serde(default)]
    pub files_changed: u64,
    #[serde(default)]
    pub files_unmodified: u64,
    #[serde(default)]
    pub total_files_processed: u64,
    #[serde(default)]
    pub total_bytes_processed: u64,
    /// Bytes enviados de fato (já comprimidos e deduplicados).
    #[serde(default)]
    pub data_added_packed: u64,
    #[serde(default)]
    pub snapshot_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Snapshot {
    pub id: String,
    #[serde(default)]
    pub short_id: String,
    pub time: String,
    #[serde(default)]
    pub paths: Vec<String>,
    #[serde(default)]
    pub hostname: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub summary: Option<SnapshotSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SnapshotSummary {
    #[serde(default)]
    pub total_files_processed: u64,
    #[serde(default)]
    pub total_bytes_processed: u64,
    #[serde(default)]
    pub data_added_packed: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CheckSummary {
    #[serde(default)]
    pub num_errors: u64,
    #[serde(default)]
    pub suggest_repair_index: bool,
    #[serde(default)]
    pub suggest_prune: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct RestoreSummary {
    #[serde(default)]
    pub total_files: u64,
    #[serde(default)]
    pub files_restored: u64,
    #[serde(default)]
    pub files_skipped: u64,
    #[serde(default)]
    pub total_bytes: u64,
    #[serde(default)]
    pub bytes_restored: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Stats {
    #[serde(default)]
    pub total_size: u64,
    #[serde(default)]
    pub total_file_count: u64,
}

/// Política de retenção (`restic forget --keep-*`). Zero = não usa aquele critério.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Retention {
    #[serde(default)]
    pub keep_last: u32,
    #[serde(default)]
    pub keep_daily: u32,
    #[serde(default)]
    pub keep_weekly: u32,
    #[serde(default)]
    pub keep_monthly: u32,
}

impl Retention {
    pub fn is_empty(&self) -> bool {
        self.keep_last + self.keep_daily + self.keep_weekly + self.keep_monthly == 0
    }

    pub fn args(&self) -> Vec<String> {
        let mut a = Vec::new();
        for (flag, n) in [
            ("--keep-last", self.keep_last),
            ("--keep-daily", self.keep_daily),
            ("--keep-weekly", self.keep_weekly),
            ("--keep-monthly", self.keep_monthly),
        ] {
            if n > 0 {
                a.push(flag.to_string());
                a.push(n.to_string());
            }
        }
        a
    }

    /// "7 diários, 4 semanais, 12 mensais".
    pub fn describe(&self) -> String {
        let parts: Vec<String> = [
            (self.keep_last, "último", "últimos"),
            (self.keep_daily, "diário", "diários"),
            (self.keep_weekly, "semanal", "semanais"),
            (self.keep_monthly, "mensal", "mensais"),
        ]
        .iter()
        .filter(|(n, _, _)| *n > 0)
        .map(|(n, one, many)| format!("{n} {}", if *n == 1 { one } else { many }))
        .collect();
        if parts.is_empty() {
            "guardar tudo".into()
        } else {
            parts.join(", ")
        }
    }
}

/// Resultado de `forget` por grupo (host + caminhos + tags).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ForgetGroup {
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub paths: Option<Vec<String>>,
    #[serde(default)]
    pub keep: Option<Vec<Snapshot>>,
    #[serde(default)]
    pub remove: Option<Vec<Snapshot>>,
}

#[derive(Deserialize)]
struct ExitError {
    message_type: String,
    #[serde(default)]
    code: i32,
    #[serde(default)]
    message: String,
}

impl ResticRunner {
    /// `restic` do PATH; `rclone_config` vai como `RCLONE_CONFIG` (D-018).
    pub fn system(rclone_config: Option<PathBuf>) -> Self {
        ResticRunner {
            program: "restic".into(),
            rclone_config,
            env: Vec::new(),
        }
    }

    /// Mesmo `rclone.conf` e mesmas variáveis do rclone do app.
    pub fn from_rclone(r: &crate::rclone::RcloneRunner) -> Self {
        let mut x = ResticRunner::system(r.config_path().map(Path::to_path_buf));
        x.env = r.extra_env().to_vec();
        x
    }

    pub fn with_env(mut self, key: impl Into<OsString>, value: impl Into<OsString>) -> Self {
        self.env.push((key.into(), value.into()));
        self
    }

    fn command(&self, repo: Option<&Repo>, args: &[&str], cwd: Option<&Path>) -> Command {
        let mut cmd = Command::new(&self.program);
        // Nada do ambiente do usuário escolhe outro repositório ou outra senha.
        for k in [
            "RESTIC_REPOSITORY",
            "RESTIC_REPOSITORY_FILE",
            "RESTIC_PASSWORD",
            "RESTIC_PASSWORD_FILE",
            "RESTIC_PASSWORD_COMMAND",
        ] {
            cmd.env_remove(k);
        }
        if let Some(r) = repo {
            cmd.arg("-r").arg(&r.location);
            cmd.env("RESTIC_PASSWORD", &r.password);
            if let Some(c) = &r.cache_dir {
                cmd.arg("--cache-dir").arg(c);
            }
            if let Some(b) = r
                .bwlimit
                .as_deref()
                .filter(|b| *b != "off" && !b.is_empty())
            {
                cmd.arg("-o").arg(format!(
                    "rclone.args=serve restic --stdio --b2-hard-delete --bwlimit {}",
                    b.split_whitespace().collect::<Vec<_>>().join(",")
                ));
            }
        }
        cmd.args(args);
        if let Some(c) = &self.rclone_config {
            cmd.env("RCLONE_CONFIG", c);
        }
        cmd.env("RCLONE_ASK_PASSWORD", "false");
        // Uma linha de progresso por segundo em `--json`.
        cmd.env("RESTIC_PROGRESS_FPS", "1");
        for (k, v) in &self.env {
            cmd.env(k, v);
        }
        if let Some(d) = cwd {
            cmd.current_dir(d);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        cmd.stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        cmd
    }

    /// Roda e devolve a saída; `on_line` recebe cada linha de stdout assim que chega.
    fn run_full(
        &self,
        repo: Option<&Repo>,
        args: &[&str],
        cwd: Option<&Path>,
        limit: Duration,
        on_line: Option<LineFn>,
    ) -> Result<ResticOutput> {
        let op = crate::progress::current();
        if let Some(op) = &op {
            op.command("restic", args, cwd);
        }
        let mut child = self.command(repo, args, cwd).spawn().map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                Error::ResticMissing
            } else {
                Error::io("restic", e)
            }
        })?;
        let so = child.stdout.take();
        let mut se = child.stderr.take();
        let collected = Arc::new(Mutex::new(String::new()));
        let sink = collected.clone();
        let t_out = std::thread::spawn(move || {
            if let Some(o) = so {
                for line in BufReader::new(o).lines().map_while(std::io::Result::ok) {
                    if let Some(f) = &on_line {
                        f(&line);
                    }
                    // Linhas de progresso não precisam ficar na memória.
                    if !line.contains("\"message_type\":\"status\"") {
                        let mut s = sink.lock().expect("saída do restic");
                        s.push_str(&line);
                        s.push('\n');
                    }
                }
            }
        });
        let t_err = std::thread::spawn(move || {
            let mut s = String::new();
            if let Some(e) = se.as_mut() {
                let _ = e.read_to_string(&mut s);
            }
            s
        });
        let start = Instant::now();
        let status = loop {
            if let Some(st) = child.try_wait().map_err(|e| Error::io("restic", e))? {
                break Some(st);
            }
            if start.elapsed() > limit {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
            std::thread::sleep(Duration::from_millis(100));
        };
        let _ = t_out.join();
        let stderr = t_err.join().unwrap_or_default();
        let stdout = std::mem::take(&mut *collected.lock().expect("saída do restic"));
        if let Some(op) = &op {
            let ok = status.is_some_and(|s| s.success());
            op.command_done(
                "restic",
                ok,
                &stdout,
                &stderr,
                start.elapsed().as_secs_f64(),
            );
        }
        match status {
            Some(st) => Ok(ResticOutput {
                success: st.success(),
                code: st.code(),
                stdout,
                stderr,
            }),
            None => Err(Error::Restic {
                command: describe(args),
                message: format!("sem resposta em {} s; processo encerrado", limit.as_secs()),
            }),
        }
    }

    fn ok(&self, repo: &Repo, args: &[&str], limit: Duration) -> Result<String> {
        let out = self.run_full(Some(repo), args, None, limit, None)?;
        if out.success {
            Ok(out.stdout)
        } else {
            Err(classify(repo, args, &out))
        }
    }

    pub fn version(&self) -> Result<String> {
        let out = self.run_full(None, &["version"], None, QUICK_LIMIT, None)?;
        Ok(out
            .stdout
            .lines()
            .next()
            .unwrap_or_default()
            .trim()
            .to_string())
    }

    /// Cria o repositório. Devolve o id.
    pub fn init(&self, repo: &Repo) -> Result<String> {
        let out = self.ok(repo, &["init", "--json"], QUICK_LIMIT)?;
        Ok(last_json::<serde_json::Value>(&out, Some("initialized"))
            .and_then(|v| v.get("id").and_then(|i| i.as_str()).map(str::to_string))
            .unwrap_or_default())
    }

    /// Abre o repositório (valida endereço e senha). Devolve o id.
    pub fn open(&self, repo: &Repo) -> Result<String> {
        let out = self.ok(repo, &["cat", "config", "--json"], QUICK_LIMIT)?;
        let v: serde_json::Value = serde_json::from_str(out.trim()).unwrap_or_default();
        Ok(v.get("id")
            .and_then(|i| i.as_str())
            .unwrap_or_default()
            .to_string())
    }

    /// `restic backup .` rodando dentro de `source` (a pasta vira a raiz do snapshot).
    pub fn backup(
        &self,
        repo: &Repo,
        source: &Path,
        tags: &[String],
        excludes: &[String],
        dry_run: bool,
        progress: Option<ProgressFn>,
    ) -> Result<BackupSummary> {
        let mut args: Vec<String> = vec!["backup".into(), ".".into(), "--json".into()];
        for t in tags {
            args.push("--tag".into());
            args.push(t.clone());
        }
        for e in excludes {
            args.push("--exclude".into());
            args.push(e.clone());
        }
        if dry_run {
            args.push("--dry-run".into());
        }
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        let op = crate::progress::current();
        if let Some(o) = &op {
            o.phase(
                "backup",
                if dry_run {
                    "Simular o backup"
                } else {
                    "Enviar ao repositório"
                },
                0,
                0,
            );
        }
        let on_line: Option<LineFn> = (progress.is_some() || op.is_some()).then(|| {
            Box::new(move |line: &str| {
                if line.contains("\"message_type\":\"status\"")
                    && let Ok(pr) = serde_json::from_str::<Progress>(line)
                {
                    if let Some(o) = &op {
                        o.set_total(pr.total_files, pr.total_bytes);
                        o.set(pr.files_done, pr.bytes_done);
                    }
                    if let Some(p) = &progress {
                        p(pr);
                    }
                }
            }) as LineFn
        });
        let out = self.run_full(Some(repo), &refs, Some(source), LONG_LIMIT, on_line)?;
        // Código 3: alguns arquivos não puderam ser lidos, mas o snapshot foi criado.
        if !out.success && out.code != Some(3) {
            return Err(classify(repo, &refs, &out));
        }
        last_json::<BackupSummary>(&out.stdout, Some("summary")).ok_or_else(|| Error::Restic {
            command: "restic backup".into(),
            message: "o restic não devolveu o resumo do backup".into(),
        })
    }

    /// Snapshots, filtrados por tags (todas precisam bater).
    pub fn snapshots(&self, repo: &Repo, tags: &[String]) -> Result<Vec<Snapshot>> {
        let mut args: Vec<String> = vec!["snapshots".into(), "--json".into()];
        if !tags.is_empty() {
            args.push("--tag".into());
            args.push(tags.join(","));
        }
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        let out = self.ok(repo, &refs, QUICK_LIMIT)?;
        let mut list: Vec<Snapshot> =
            serde_json::from_str(out.trim()).map_err(|e| Error::Restic {
                command: "restic snapshots".into(),
                message: format!("resposta inesperada: {e}"),
            })?;
        list.sort_by(|a, b| b.time.cmp(&a.time));
        Ok(list)
    }

    /// `restic check`; `subset` como `5%` lê essa fração dos dados.
    pub fn check(&self, repo: &Repo, subset: Option<&str>) -> Result<CheckSummary> {
        let mut args = vec!["check", "--json"];
        if let Some(s) = subset {
            args.push("--read-data-subset");
            args.push(s);
        }
        let out = self.run_full(Some(repo), &args, None, LONG_LIMIT, None)?;
        if let Some(sum) = last_json::<CheckSummary>(&out.stdout, Some("summary")) {
            return Ok(sum);
        }
        if out.success {
            return Ok(CheckSummary {
                num_errors: 0,
                suggest_repair_index: false,
                suggest_prune: false,
            });
        }
        Err(classify(repo, &args, &out))
    }

    pub fn stats(&self, repo: &Repo, snapshot: &str) -> Result<Stats> {
        let out = self.ok(
            repo,
            &["stats", snapshot, "--mode", "restore-size", "--json"],
            QUICK_LIMIT,
        )?;
        serde_json::from_str(out.trim()).map_err(|e| Error::Restic {
            command: "restic stats".into(),
            message: format!("resposta inesperada: {e}"),
        })
    }

    /// Restaura com `--overwrite never`. Quem chama garante que `target` é nova ou vazia.
    pub fn restore(
        &self,
        repo: &Repo,
        snapshot: &str,
        target: &Path,
        include: Option<&str>,
        verify: bool,
    ) -> Result<RestoreSummary> {
        let target_s = target.display().to_string();
        let mut args = vec![
            "restore",
            snapshot,
            "--target",
            target_s.as_str(),
            "--overwrite",
            "never",
            "--json",
        ];
        if let Some(i) = include {
            args.push("--include");
            args.push(i);
        }
        if verify {
            args.push("--verify");
        }
        let out = self.ok(repo, &args, LONG_LIMIT)?;
        Ok(last_json::<RestoreSummary>(&out, Some("summary")).unwrap_or_default())
    }

    /// `restic forget` (com `--prune` se `prune`). `dry_run` não muda nada.
    pub fn forget(
        &self,
        repo: &Repo,
        tags: &[String],
        retention: &Retention,
        dry_run: bool,
        prune: bool,
    ) -> Result<Vec<ForgetGroup>> {
        if retention.is_empty() {
            return Ok(Vec::new());
        }
        let mut args: Vec<String> = vec!["forget".into(), "--json".into()];
        if !tags.is_empty() {
            args.push("--tag".into());
            args.push(tags.join(","));
        }
        args.extend(retention.args());
        if dry_run {
            args.push("--dry-run".into());
        } else if prune {
            args.push("--prune".into());
        }
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        let out = self.ok(repo, &refs, LONG_LIMIT)?;
        // Com --prune, o restic escreve mais coisas depois do JSON do forget.
        let first = out
            .lines()
            .find(|l| l.trim_start().starts_with('['))
            .unwrap_or("[]");
        serde_json::from_str(first).map_err(|e| Error::Restic {
            command: "restic forget".into(),
            message: format!("resposta inesperada: {e}"),
        })
    }
}

/// Último objeto JSON da saída com o `message_type` pedido.
fn last_json<T: for<'de> Deserialize<'de>>(out: &str, kind: Option<&str>) -> Option<T> {
    out.lines().rev().find_map(|l| {
        let l = l.trim();
        if !l.starts_with('{') {
            return None;
        }
        if let Some(k) = kind
            && !l.contains(&format!("\"message_type\":\"{k}\""))
        {
            return None;
        }
        serde_json::from_str(l).ok()
    })
}

fn describe(args: &[&str]) -> String {
    format!(
        "restic {}",
        args.iter()
            .take_while(|a| !a.starts_with('-'))
            .take(2)
            .copied()
            .collect::<Vec<_>>()
            .join(" ")
    )
}

/// Erro do restic em mensagem curta. Nunca inclui a senha.
pub fn classify(repo: &Repo, args: &[&str], out: &ResticOutput) -> Error {
    let exit = out
        .stderr
        .lines()
        .rev()
        .find_map(|l| serde_json::from_str::<ExitError>(l.trim()).ok())
        .filter(|e| e.message_type == "exit_error");
    let (code, message) = match exit {
        Some(e) => (Some(e.code), e.message),
        None => (out.code, concise(&out.stderr)),
    };
    let lower = message.to_lowercase();
    if code == Some(12) || lower.contains("wrong password") {
        return Error::WrongPassword(repo.location.clone());
    }
    if code == Some(10) || lower.contains("repository does not exist") {
        return Error::RepoMissing(repo.location.clone());
    }
    let message = message
        .replace(&repo.password, "***")
        .lines()
        .map(|l| l.trim_start_matches("Fatal: "))
        .filter(|l| !l.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    Error::Restic {
        command: describe(args),
        message: if message.is_empty() {
            format!("saiu com código {}", code.unwrap_or(-1))
        } else {
            message
        },
    }
}

fn concise(stderr: &str) -> String {
    stderr
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('{'))
        .take(3)
        .collect::<Vec<_>>()
        .join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo() -> Repo {
        Repo {
            location: "rclone:x:y".into(),
            password: "segredo".into(),
            cache_dir: None,
            bwlimit: None,
        }
    }

    fn out(code: i32, stderr: &str) -> ResticOutput {
        ResticOutput {
            success: false,
            code: Some(code),
            stdout: String::new(),
            stderr: stderr.into(),
        }
    }

    #[test]
    fn classifica_erros_reais() {
        let e = classify(
            &repo(),
            &["snapshots"],
            &out(
                12,
                r#"{"message_type":"exit_error","code":12,"message":"Fatal: wrong password or no key found"}"#,
            ),
        );
        assert_eq!(e.code(), "wrong_password");
        let e = classify(
            &repo(),
            &["snapshots"],
            &out(
                10,
                r#"{"message_type":"exit_error","code":10,"message":"Fatal: repository does not exist: unable to open config file"}"#,
            ),
        );
        assert_eq!(e.code(), "repo_missing");
        let e = classify(
            &repo(),
            &["check"],
            &out(1, "Fatal: algo deu errado com segredo"),
        );
        assert_eq!(e.code(), "restic");
        assert!(!e.to_string().contains("segredo"), "{e}");
    }

    #[test]
    fn retencao_vira_argumentos() {
        let r = Retention {
            keep_daily: 7,
            keep_weekly: 4,
            keep_monthly: 12,
            ..Default::default()
        };
        assert_eq!(
            r.args(),
            [
                "--keep-daily",
                "7",
                "--keep-weekly",
                "4",
                "--keep-monthly",
                "12"
            ]
        );
        assert_eq!(r.describe(), "7 diários, 4 semanais, 12 mensais");
        assert_eq!(Retention::default().describe(), "guardar tudo");
    }

    #[test]
    fn senha_nao_aparece_no_debug() {
        assert!(!format!("{:?}", repo()).contains("segredo"));
    }
}
