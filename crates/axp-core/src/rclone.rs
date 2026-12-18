//! Execução do `rclone` (spec 004). Como o git na 003: o app não reimplementa backend nenhum,
//! só monta comandos, lê a saída e classifica.
//!
//! - O `rclone.conf` vem de quem chama (D-018) e vai sempre em `RCLONE_CONFIG`.
//! - Só `rclone copy` transfere arquivos (D-020); não existe função de sync, move ou exclusão.
//! - Segredos ficam no `rclone.conf`; o que sai daqui passa por `RemoteView`, sem eles.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::error::{Error, Result};
use crate::remote::{self, RemoteKind, RemoteSettings, TestResult, TestStatus, TokenInfo};

/// Opções para falhar rápido em testes e consultas (sem novas tentativas).
const FAST: &[&str] = &[
    "--contimeout",
    "5s",
    "--timeout",
    "10s",
    "--low-level-retries",
    "1",
    "--retries",
    "1",
];

/// Prazo de comandos de cadastro e consulta.
const QUICK_LIMIT: Duration = Duration::from_secs(120);
/// Prazo de uma cópia (o teto diário já limita o volume).
const COPY_LIMIT: Duration = Duration::from_secs(24 * 3600);

#[derive(Debug, Clone)]
pub struct RcloneRunner {
    program: OsString,
    config: Option<PathBuf>,
    env: Vec<(OsString, OsString)>,
}

#[derive(Debug, Clone)]
pub struct RcloneOutput {
    pub success: bool,
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl RcloneRunner {
    /// `rclone` do PATH com o `rclone.conf` dado (`None` = o padrão do rclone).
    pub fn system(config: Option<PathBuf>) -> Self {
        RcloneRunner {
            program: "rclone".into(),
            config,
            env: Vec::new(),
        }
    }

    /// Outro programa no lugar do `rclone` (testes do OAuth com um rclone falso).
    pub fn with_program(mut self, program: impl Into<OsString>) -> Self {
        self.program = program.into();
        self
    }

    pub fn with_env(mut self, key: impl Into<OsString>, value: impl Into<OsString>) -> Self {
        self.env.push((key.into(), value.into()));
        self
    }

    pub fn config_path(&self) -> Option<&Path> {
        self.config.as_deref()
    }

    /// Variáveis extras (os testes isolam caches); o restic repassa ao rclone que ele chama.
    pub fn extra_env(&self) -> &[(OsString, OsString)] {
        &self.env
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(&self.program);
        cmd.args(args);
        if let Some(c) = &self.config {
            cmd.env("RCLONE_CONFIG", c);
        }
        // Nunca pedir senha do rclone.conf num terminal invisível.
        cmd.env("RCLONE_ASK_PASSWORD", "false");
        for (k, v) in &self.env {
            cmd.env(k, v);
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

    fn spawn(&self, args: &[&str]) -> Result<std::process::Child> {
        self.command(args).spawn().map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                Error::RcloneMissing
            } else {
                Error::io("rclone", e)
            }
        })
    }

    /// Roda e devolve a saída, mesmo com erro. Comandos de cadastro e consulta nunca
    /// passam de 2 minutos: um rclone preso (esperando entrada) é encerrado.
    pub fn run(&self, args: &[&str]) -> Result<RcloneOutput> {
        self.run_timeout(args, QUICK_LIMIT)
    }

    /// Roda com prazo; passado o prazo, encerra o processo (autorização no navegador).
    pub fn run_timeout(&self, args: &[&str], limit: Duration) -> Result<RcloneOutput> {
        let op = crate::progress::current();
        if let Some(op) = &op {
            op.command("rclone", args, None);
        }
        let mut child = self.spawn(args)?;
        let mut so = child.stdout.take();
        let mut se = child.stderr.take();
        let t_out = std::thread::spawn(move || {
            let mut s = String::new();
            if let Some(o) = so.as_mut() {
                let _ = o.read_to_string(&mut s);
            }
            s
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
            if let Some(st) = child.try_wait().map_err(|e| Error::io("rclone", e))? {
                break Some(st);
            }
            if start.elapsed() > limit {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
            std::thread::sleep(Duration::from_millis(100));
        };
        let stdout = t_out.join().unwrap_or_default();
        let stderr = t_err.join().unwrap_or_default();
        if let Some(op) = &op {
            // A saída do rclone pode ter token (config show/dump): só o stderr vai para o log.
            let ok = status.is_some_and(|s| s.success());
            op.command_done("rclone", ok, "", &stderr, start.elapsed().as_secs_f64());
        }
        match status {
            Some(st) => Ok(RcloneOutput {
                success: st.success(),
                code: st.code(),
                stdout,
                stderr,
            }),
            None => Err(Error::Rclone {
                command: describe(args),
                message: format!("no answer in {} s; process stopped", limit.as_secs()),
            }),
        }
    }

    /// Roda e exige sucesso; devolve o stdout.
    pub fn ok(&self, args: &[&str]) -> Result<String> {
        let out = self.run(args)?;
        if out.success {
            Ok(out.stdout)
        } else {
            Err(Error::Rclone {
                command: describe(args),
                message: concise(&out.stderr),
            })
        }
    }

    /// `rclone v1.76.0`.
    pub fn version(&self) -> Result<String> {
        let out = self.ok(&["version"])?;
        Ok(out.lines().next().unwrap_or_default().trim().to_string())
    }
}

/// `rclone config create gdrive drive ...` sem valores (podem ser segredos).
fn describe(args: &[&str]) -> String {
    let shown: Vec<&str> = args
        .iter()
        .copied()
        .take_while(|a| !a.contains('='))
        .take(4)
        .collect();
    format!("rclone {}", shown.join(" "))
}

/// Linhas úteis do stderr do rclone, sem data/hora e sem avisos (`NOTICE`).
pub(crate) fn concise(stderr: &str) -> String {
    let lines: Vec<String> = stderr
        .lines()
        .map(strip_log_prefix)
        .filter(|l| !l.is_empty() && !l.starts_with("NOTICE"))
        .collect();
    let pick = lines
        .iter()
        .rev()
        .find(|l| l.starts_with("CRITICAL") || l.starts_with("ERROR") || l.starts_with("Failed"))
        .or(lines.last())
        .cloned()
        .unwrap_or_default();
    let pick = pick
        .trim_start_matches("CRITICAL : ")
        .trim_start_matches("CRITICAL: ")
        .trim_start_matches("ERROR : ")
        .to_string();
    let mut out: String = pick.chars().take(300).collect();
    if pick.chars().count() > 300 {
        out.push('…');
    }
    out
}

/// `2026/12/15 20:16:53 ERROR : x` → `ERROR : x`.
fn strip_log_prefix(line: &str) -> String {
    let l = line.trim();
    let b = l.as_bytes();
    if b.len() > 20 && b[4] == b'/' && b[7] == b'/' && b[13] == b':' {
        l[20..].trim().to_string()
    } else {
        l.to_string()
    }
}

/* ------------------------------ leitura ------------------------------ */

pub type Dump = BTreeMap<String, BTreeMap<String, String>>;

/// Todos os remotes do `rclone.conf` com as opções (inclusive segredos; não expor).
pub fn dump(r: &RcloneRunner) -> Result<Dump> {
    let out = r.ok(&["config", "dump"])?;
    let raw: BTreeMap<String, BTreeMap<String, serde_json::Value>> =
        serde_json::from_str(out.trim()).map_err(|e| Error::Rclone {
            command: "rclone config dump".into(),
            message: format!("unexpected output: {e}"),
        })?;
    Ok(raw
        .into_iter()
        .map(|(name, opts)| {
            let opts = opts
                .into_iter()
                .map(|(k, v)| {
                    let v = match v {
                        serde_json::Value::String(s) => s,
                        other => other.to_string(),
                    };
                    (k, v)
                })
                .collect();
            (name, opts)
        })
        .collect())
}

/// Um remote como o app e a CLI mostram: sem segredos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RemoteView {
    pub name: String,
    pub kind: RemoteKind,
    pub rclone_type: String,
    /// Opções não secretas.
    pub fields: BTreeMap<String, String>,
    /// Segredos: só se estão definidos.
    pub secrets: BTreeMap<String, bool>,
    pub settings: RemoteSettings,
    pub token: TokenInfo,
    /// `nome:raiz`.
    pub base: String,
    /// O app sabe editar os campos deste tipo.
    pub editable: bool,
    /// Drive com client OAuth próprio (`client_id` e `client_secret`). Sem ele, o rclone usa o
    /// cliente compartilhado, bem mais lento por causa dos limites do Google (D-038).
    pub own_client: bool,
}

pub fn view(
    name: &str,
    opts: &BTreeMap<String, String>,
    settings: RemoteSettings,
    now: time::OffsetDateTime,
) -> RemoteView {
    let rclone_type = opts.get("type").cloned().unwrap_or_default();
    let kind = RemoteKind::from_rclone_type(&rclone_type);
    let mut fields = BTreeMap::new();
    let mut secrets: BTreeMap<String, bool> = kind
        .fields()
        .iter()
        .filter(|(_, secret)| *secret)
        .map(|(k, _)| (k.to_string(), false))
        .collect();
    if kind == RemoteKind::Drive {
        secrets.insert("token".into(), false);
    }
    for (k, v) in opts {
        if k == "type" {
            continue;
        }
        if remote::is_secret_key(k) {
            secrets.insert(k.clone(), !v.is_empty());
        } else {
            fields.insert(k.clone(), v.clone());
        }
    }
    let own_client = kind == RemoteKind::Drive
        && fields
            .get("client_id")
            .is_some_and(|v| !v.trim().is_empty())
        && secrets.get("client_secret") == Some(&true);
    // Os 7 dias do modo Teste só valem para um client próprio (D-038).
    let tracked = if own_client {
        settings.clone()
    } else {
        RemoteSettings {
            oauth_test_mode: false,
            ..settings.clone()
        }
    };
    let mut token = remote::token_info(kind, &tracked, now);
    // Drive sem token: o que importa é autorizar, não a data.
    if kind == RemoteKind::Drive && secrets.get("token") == Some(&false) {
        token = remote::TokenInfo {
            state: remote::TokenState::Unknown,
            expires_at: None,
            hours_left: None,
            message: "not authorized yet; authorize it in the browser".into(),
        };
    }
    RemoteView {
        name: name.to_string(),
        kind,
        rclone_type,
        fields,
        secrets,
        base: settings.base(),
        settings,
        token,
        own_client,
        editable: kind != RemoteKind::Other,
    }
}

/* ------------------------------ cadastro ------------------------------ */

/// Resposta JSON do `rclone config create/update --non-interactive`.
fn check_state(command: &str, stdout: &str) -> Result<()> {
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(stdout.trim())
        && let Some(err) = v.get("Error").and_then(|e| e.as_str())
        && !err.is_empty()
    {
        return Err(Error::Rclone {
            command: command.into(),
            message: err.to_string(),
        });
    }
    // `State` não vazio é o rclone perguntando pelo OAuth: o app faz isso por `authorize`.
    Ok(())
}

fn kv(opts: &[(String, String)]) -> Vec<String> {
    opts.iter().map(|(k, v)| format!("{k}={v}")).collect()
}

/// `rclone config create`. Senha do SFTP é cifrada pelo rclone (`--obscure`).
pub fn create(
    r: &RcloneRunner,
    name: &str,
    kind: RemoteKind,
    opts: &[(String, String)],
) -> Result<()> {
    let pairs = kv(opts);
    let mut args: Vec<&str> = vec!["config", "create", name, kind.rclone_type()];
    args.extend(pairs.iter().map(String::as_str));
    if kind == RemoteKind::Drive {
        args.push("config_refresh_token=false");
    }
    args.push("--non-interactive");
    if opts.iter().any(|(k, _)| k == "pass") {
        args.push("--obscure");
    }
    let out = r.ok(&args)?;
    check_state("rclone config create", &out)
}

/// `rclone config update` só dos campos dados.
pub fn update(r: &RcloneRunner, name: &str, opts: &[(String, String)]) -> Result<()> {
    if opts.is_empty() {
        return Ok(());
    }
    let pairs = kv(opts);
    let mut args: Vec<&str> = vec!["config", "update", name];
    args.extend(pairs.iter().map(String::as_str));
    args.push("--non-interactive");
    if opts.iter().any(|(k, _)| k == "pass") {
        args.push("--obscure");
    }
    let out = r.ok(&args)?;
    check_state("rclone config update", &out)
}

/// `rclone config delete`: só tira do `rclone.conf`; nada é apagado no destino.
pub fn delete(r: &RcloneRunner, name: &str) -> Result<()> {
    r.ok(&["config", "delete", name]).map(|_| ())
}

/* --------------------------- teste e espaço --------------------------- */

/// Lista a pasta raiz com tempo curto e classifica (FR-004).
pub fn test(r: &RcloneRunner, base: &str) -> Result<TestResult> {
    let mut args = vec!["lsjson", "--max-depth", "1", base];
    args.extend_from_slice(FAST);
    let start = Instant::now();
    let out = r.run(&args)?;
    let ms = start.elapsed().as_millis() as u64;
    // O lsjson do rclone 1.76 pode sair com 0 mesmo com erro: o stderr manda.
    let (status, message) = classify(&out.stderr, out.success);
    Ok(TestResult {
        status,
        message,
        ms,
    })
}

pub fn classify(stderr: &str, success: bool) -> (TestStatus, String) {
    let lower = stderr.to_lowercase();
    let has = |needles: &[&str]| needles.iter().any(|n| lower.contains(n));
    let errors = stderr
        .lines()
        .any(|l| l.contains("ERROR") || l.contains("CRITICAL") || l.contains("Failed"));
    if !errors && success {
        return (
            TestStatus::Ok,
            "connected and listed the root folder".into(),
        );
    }
    if has(&[
        "directory not found",
        "dir not found",
        "not found: directory",
    ]) {
        return (
            TestStatus::OkEmpty,
            "connected; the root folder does not exist yet and is created on the first copy".into(),
        );
    }
    if has(&[
        "autherror",
        "invalid credentials",
        "invalid_grant",
        "invalid_client",
        "unauthorized",
        "accessdenied",
        "access denied",
        "signaturedoesnotmatch",
        "invalidaccesskeyid",
        "unable to authenticate",
        "permission denied",
        "empty token",
        "token expired",
        "statuscode: 401",
        "statuscode: 403",
    ]) {
        return (
            TestStatus::Auth,
            format!("the service refused the credential: {}", concise(stderr)),
        );
    }
    if has(&[
        "dial tcp",
        "connectex",
        "no such host",
        "connection refused",
        "actively refused",
        "i/o timeout",
        "network is unreachable",
        "couldn't connect",
    ]) {
        return (
            TestStatus::Unreachable,
            format!("could not connect: {}", concise(stderr)),
        );
    }
    (TestStatus::Error, concise(stderr))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Usage {
    pub total: Option<u64>,
    pub used: Option<u64>,
    pub free: Option<u64>,
}

/// `rclone about --json`. `Ok(None)` se o serviço não informa espaço (S3).
pub fn about(r: &RcloneRunner, name: &str) -> Result<Option<Usage>> {
    let target = format!("{name}:");
    let mut args = vec!["about", target.as_str(), "--json"];
    args.extend_from_slice(FAST);
    let out = r.run(&args)?;
    if !out.success || out.stdout.trim().is_empty() {
        if out.stderr.to_lowercase().contains("doesn't support about") {
            return Ok(None);
        }
        return Err(Error::Rclone {
            command: format!("rclone about {target}"),
            message: concise(&out.stderr),
        });
    }
    let v: serde_json::Value =
        serde_json::from_str(out.stdout.trim()).map_err(|e| Error::Rclone {
            command: format!("rclone about {target}"),
            message: format!("unexpected output: {e}"),
        })?;
    let n = |k: &str| v.get(k).and_then(|x| x.as_u64());
    Ok(Some(Usage {
        total: n("total"),
        used: n("used"),
        free: n("free"),
    }))
}

/* ------------------------------- OAuth ------------------------------- */

const PASTE_START: &str = "--->";
const PASTE_END: &str = "<---End paste";

/// Token impresso pelo `rclone authorize` entre os marcadores.
pub fn parse_authorize(stdout: &str) -> Option<String> {
    let start = stdout.find(PASTE_START)? + PASTE_START.len();
    let end = stdout[start..].find(PASTE_END)? + start;
    let token = stdout[start..end].trim();
    let ok = serde_json::from_str::<serde_json::Value>(token)
        .ok()
        .is_some_and(|v| v.get("access_token").is_some() || v.get("refresh_token").is_some());
    ok.then(|| token.to_string())
}

/// Abre o navegador (`rclone authorize drive <id> <secret>`) e devolve o token. Sem `client_id`
/// e `client_secret`, usa o cliente compartilhado do rclone (`rclone authorize drive`).
/// Espera até `limit` pela conclusão no navegador.
pub fn authorize_drive(
    r: &RcloneRunner,
    client_id: &str,
    client_secret: &str,
    limit: Duration,
) -> Result<String> {
    let mut args = vec!["authorize", "drive"];
    if !client_id.is_empty() && !client_secret.is_empty() {
        args.extend([client_id, client_secret]);
    }
    let out = r.run_timeout(&args, limit)?;
    let all = format!("{}\n{}", out.stdout, out.stderr);
    parse_authorize(&all).ok_or_else(|| Error::Rclone {
        command: "rclone authorize drive".into(),
        message: if out.success {
            "rclone did not return a token".into()
        } else {
            concise(&out.stderr)
        },
    })
}

/// Grava o token no remote (`rclone config update`).
pub fn save_token(r: &RcloneRunner, name: &str, token: &str) -> Result<()> {
    update(
        r,
        name,
        &[
            ("token".into(), token.to_string()),
            ("config_refresh_token".into(), "false".into()),
        ],
    )
}

/* ------------------------------- cópia ------------------------------- */

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CopyOutcome {
    pub files: u64,
    pub bytes: u64,
    /// Parou no teto de 24 h (`--max-transfer`).
    pub cap_reached: bool,
    pub dry_run: bool,
    /// Comando rclone executado (sem segredos: não há segredo nos argumentos).
    pub rclone: String,
}

/// Argumentos do `rclone copy` com os limites do remote. Nunca `sync` (D-020).
pub fn copy_args(
    src: &Path,
    dest: &str,
    s: &RemoteSettings,
    max_transfer: Option<u64>,
    dry_run: bool,
) -> Vec<String> {
    let mut args: Vec<String> = vec![
        "copy".into(),
        src.display().to_string(),
        dest.to_string(),
        "--transfers".into(),
        s.transfers.to_string(),
    ];
    if !s.bwlimit.trim().eq_ignore_ascii_case("off") {
        args.push("--bwlimit".into());
        args.push(s.bwlimit.trim().to_string());
    }
    if let Some(max) = max_transfer {
        args.push("--max-transfer".into());
        args.push(format!("{max}B"));
        args.push("--cutoff-mode".into());
        args.push("soft".into());
    }
    if dry_run {
        args.push("--dry-run".into());
    }
    args.extend(
        ["--use-json-log", "-v", "--stats", "0"]
            .iter()
            .map(|a| a.to_string()),
    );
    args
}

/// `rclone copy`; conta arquivos e bytes pelo log JSON.
pub fn copy(
    r: &RcloneRunner,
    src: &Path,
    dest: &str,
    s: &RemoteSettings,
    max_transfer: Option<u64>,
    dry_run: bool,
) -> Result<CopyOutcome> {
    let args = copy_args(src, dest, s, max_transfer, dry_run);
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let shown = format!(
        "rclone {}",
        args.iter()
            .take_while(|a| a.as_str() != "--use-json-log")
            .map(|a| if a.contains(' ') {
                format!("\"{a}\"")
            } else {
                a.clone()
            })
            .collect::<Vec<_>>()
            .join(" ")
    );
    let out = r.run_timeout(&refs, COPY_LIMIT)?;
    let (files, bytes) = count_copied(&out.stderr, dry_run);
    // 8 = "--max-transfer reached" (documentação do rclone, exit codes).
    let cap_reached = out.code == Some(8);
    if !out.success && !cap_reached {
        return Err(Error::Rclone {
            command: "rclone copy".into(),
            message: concise_json_log(&out.stderr),
        });
    }
    Ok(CopyOutcome {
        files,
        bytes,
        cap_reached,
        dry_run,
        rclone: shown,
    })
}

fn count_copied(log: &str, dry_run: bool) -> (u64, u64) {
    let mut files = 0;
    let mut bytes = 0;
    for line in log.lines() {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line.trim()) else {
            continue;
        };
        let msg = v.get("msg").and_then(|m| m.as_str()).unwrap_or_default();
        let counted = if dry_run {
            msg.starts_with("Skipped copy as --dry-run is set")
        } else {
            msg.starts_with("Copied")
        };
        if counted {
            files += 1;
            bytes += v.get("size").and_then(|s| s.as_u64()).unwrap_or(0);
        }
    }
    (files, bytes)
}

/// Última mensagem de erro de um log JSON do rclone.
fn concise_json_log(log: &str) -> String {
    let msg = log
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l.trim()).ok())
        .filter(|v| {
            matches!(
                v.get("level").and_then(|x| x.as_str()),
                Some("error" | "critical")
            )
        })
        .filter_map(|v| v.get("msg").and_then(|m| m.as_str()).map(str::to_string))
        .next_back();
    msg.unwrap_or_else(|| concise(log))
}

/// O arquivo `remote:caminho` existe?
pub fn file_exists(r: &RcloneRunner, path: &str) -> Result<bool> {
    let mut args = vec!["lsjson", path, "--stat"];
    args.extend_from_slice(FAST);
    let out = r.run(&args)?;
    if out.success && out.stdout.trim_start().starts_with('{') {
        return Ok(true);
    }
    let lower = out.stderr.to_lowercase();
    if lower.contains("not found") || lower.contains("doesn't exist") {
        return Ok(false);
    }
    Err(Error::Rclone {
        command: format!("rclone lsjson {path} --stat"),
        message: concise(&out.stderr),
    })
}

/// `rclone rcat dest`: o que `write` escrever vira o arquivo no destino (sem arquivo temporário).
/// Respeita `--bwlimit` do remote.
pub fn rcat<T>(
    r: &RcloneRunner,
    dest: &str,
    s: &RemoteSettings,
    write: impl FnOnce(&mut dyn std::io::Write) -> Result<T>,
) -> Result<T> {
    let mut args: Vec<String> = vec!["rcat".into(), dest.into()];
    if s.bwlimit != "off" {
        args.push("--bwlimit".into());
        args.push(s.bwlimit.clone());
    }
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut cmd = r.command(&refs);
    cmd.stdin(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            Error::RcloneMissing
        } else {
            Error::io("rclone", e)
        }
    })?;
    let stdin = child.stdin.take().expect("rclone stdin");
    let mut se = child.stderr.take();
    let t_err = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(e) = se.as_mut() {
            let _ = e.read_to_string(&mut s);
        }
        s
    });
    let mut w = std::io::BufWriter::with_capacity(1 << 20, stdin);
    let result = write(&mut w);
    let flushed = std::io::Write::flush(&mut w);
    drop(w);
    if result.is_err() || flushed.is_err() {
        // Interrompe o envio: o rclone não grava um arquivo pela metade como se fosse completo.
        let _ = child.kill();
    }
    let status = child.wait().map_err(|e| Error::io("rclone", e))?;
    let stderr = t_err.join().unwrap_or_default();
    let value = result?;
    flushed.map_err(|e| Error::io("rclone rcat", e))?;
    if !status.success() {
        return Err(Error::Rclone {
            command: format!("rclone rcat {dest}"),
            message: concise(&stderr),
        });
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::remote::NewRemote;
    use crate::testutil::{TestRclone, temp_dir};

    #[test]
    fn classifica_mensagens_reais() {
        let refused = "2026/12/15 20:16:53 NOTICE: box: No host key validation is being performed.\n2026/12/15 20:16:53 CRITICAL: Failed to create file system for \"box:\": NewFs: couldn't connect SSH: dial tcp 127.0.0.1:1: connectex: No connection could be made because the target machine actively refused it.\n";
        let (s, m) = classify(refused, true);
        assert_eq!(s, TestStatus::Unreachable);
        assert!(
            m.starts_with("could not connect: Failed to create file system"),
            "{m}"
        );
        assert!(!m.contains("NOTICE"), "{m}");

        let missing = "2026/12/15 20:16:53 ERROR : error listing: directory not found\n2026/12/15 20:16:53 NOTICE: Failed to lsjson with 2 errors: last error was: error in ListJSON: directory not found\n";
        assert_eq!(classify(missing, true).0, TestStatus::OkEmpty);

        let auth = "2026/12/15 20:17:10 ERROR : : error listing: couldn't list directory: googleapi: Error 401: Request had invalid authentication credentials., authError\n";
        assert_eq!(classify(auth, false).0, TestStatus::Auth);
        assert_eq!(classify("", true).0, TestStatus::Ok);
        assert_eq!(
            classify("2026/12/15 20:17:10 CRITICAL: algo novo\n", false).0,
            TestStatus::Error
        );
    }

    #[test]
    fn token_do_authorize() {
        let out = "If your browser doesn't open automatically go to the following link: http://127.0.0.1:53682/auth?state=x\nLog in and authorize rclone for access\nWaiting for code...\nGot code\nPaste the following into your remote machine --->\n{\"access_token\":\"ya29.a\",\"token_type\":\"Bearer\",\"refresh_token\":\"1//r\",\"expiry\":\"2026-12-15T21:00:00Z\"}\n<---End paste\n";
        let t = parse_authorize(out).unwrap();
        assert!(t.starts_with("{\"access_token\""));
        assert!(parse_authorize("Paste the following ---> nada <---End paste").is_none());
        assert!(parse_authorize("sem marcadores").is_none());
    }

    #[test]
    fn copy_so_copia_e_aplica_limites() {
        let mut s = RemoteSettings::new("gdrive");
        s.transfers = 2;
        s.bwlimit = "08:00,5M 23:00,off".into();
        let args = copy_args(Path::new("X:\\p"), "gdrive:x", &s, Some(1024), false);
        assert_eq!(args[0], "copy");
        assert!(
            !args
                .iter()
                .any(|a| a == "sync" || a == "move" || a == "delete")
        );
        let joined = args.join(" ");
        assert!(joined.contains("--transfers 2"), "{joined}");
        assert!(joined.contains("--bwlimit 08:00,5M 23:00,off"), "{joined}");
        assert!(
            joined.contains("--max-transfer 1024B --cutoff-mode soft"),
            "{joined}"
        );
        s.bwlimit = "off".into();
        let args = copy_args(Path::new("X:\\p"), "gdrive:x", &s, None, true);
        assert!(
            !args
                .iter()
                .any(|a| a == "--bwlimit" || a == "--max-transfer")
        );
        assert!(args.iter().any(|a| a == "--dry-run"));
    }

    /// Cadastro, leitura sem segredos, edição, teste, espaço e remoção com rclone de verdade,
    /// `rclone.conf` e pastas temporárias.
    #[test]
    fn ciclo_completo_com_pasta_local_e_portas_fechadas() {
        let d = temp_dir();
        let tr = TestRclone::new(d.path());
        let r = &tr.runner;
        let dst = d.path().join("destino");
        std::fs::create_dir_all(&dst).unwrap();

        let local = NewRemote {
            name: "local-teste".into(),
            kind: "local".into(),
            fields: BTreeMap::from([("remote".into(), dst.display().to_string())]),
            ..Default::default()
        };
        let (kind, opts) = remote::create_options(&local).unwrap();
        create(r, &local.name, kind, &opts).unwrap();

        let box_ = NewRemote {
            name: "box".into(),
            kind: "sftp".into(),
            fields: BTreeMap::from([
                ("host".into(), "127.0.0.1".into()),
                ("port".into(), "1".into()),
                ("user".into(), "u1".into()),
                ("pass".into(), "SENHA-SECRETA".into()),
            ]),
            ..Default::default()
        };
        let (kind, opts) = remote::create_options(&box_).unwrap();
        create(r, "box", kind, &opts).unwrap();

        let s3 = NewRemote {
            name: "r2".into(),
            kind: "s3".into(),
            fields: BTreeMap::from([
                ("provider".into(), "Cloudflare".into()),
                ("access_key_id".into(), "AKID".into()),
                ("secret_access_key".into(), "CHAVE-SECRETA".into()),
                ("endpoint".into(), "http://127.0.0.1:1".into()),
            ]),
            ..Default::default()
        };
        let (kind, opts) = remote::create_options(&s3).unwrap();
        create(r, "r2", kind, &opts).unwrap();

        // O rclone.conf é o temporário, e a senha do SFTP foi cifrada.
        let conf = std::fs::read_to_string(tr.config()).unwrap();
        assert!(
            conf.contains("[local-teste]") && conf.contains("[box]"),
            "{conf}"
        );
        assert!(!conf.contains("SENHA-SECRETA"), "{conf}");

        let all = dump(r).unwrap();
        let now = time::OffsetDateTime::now_utc();
        let views: Vec<RemoteView> = all
            .iter()
            .map(|(n, o)| view(n, o, RemoteSettings::new(n), now))
            .collect();
        let json = serde_json::to_string(&views).unwrap();
        for secret in ["SENHA-SECRETA", "CHAVE-SECRETA", "AKID\",\"secret"] {
            assert!(!json.contains(secret), "{json}");
        }
        let b = views.iter().find(|v| v.name == "box").unwrap();
        assert_eq!(b.kind, RemoteKind::Sftp);
        assert_eq!(b.secrets.get("pass"), Some(&true));
        assert!(!b.fields.contains_key("pass"));
        let l = views.iter().find(|v| v.name == "local-teste").unwrap();
        assert_eq!(l.kind, RemoteKind::Local);

        // Edição sem segredo mantém o segredo.
        update(r, "box", &[("user".into(), "u2".into())]).unwrap();
        let after = dump(r).unwrap();
        assert_eq!(after["box"]["user"], "u2");
        assert_eq!(after["box"]["pass"], all["box"]["pass"]);

        // Testes: pasta local OK, raiz inexistente, portas fechadas.
        let t = test(r, "local-teste:").unwrap();
        assert_eq!(t.status, TestStatus::Ok, "{}", t.message);
        let t = test(r, "local-teste:naoexiste").unwrap();
        assert_eq!(t.status, TestStatus::OkEmpty, "{}", t.message);
        let t = test(r, "box:").unwrap();
        assert_eq!(t.status, TestStatus::Unreachable, "{}", t.message);
        assert!(t.ms < 15_000);
        let t = test(r, "r2:bucket").unwrap();
        assert_eq!(t.status, TestStatus::Unreachable, "{}", t.message);

        // Espaço: a pasta local informa; S3 não.
        let u = about(r, "local-teste").unwrap().unwrap();
        assert!(u.total.unwrap() > 0);
        assert!(about(r, "r2").unwrap().is_none());

        delete(r, "box").unwrap();
        assert!(!dump(r).unwrap().contains_key("box"));
    }

    #[test]
    fn copia_nunca_apaga_no_destino_e_respeita_teto() {
        let d = temp_dir();
        let tr = TestRclone::new(d.path());
        let r = &tr.runner;
        let src = d.path().join("origem");
        let dst = d.path().join("destino");
        std::fs::create_dir_all(src.join("sub")).unwrap();
        std::fs::create_dir_all(dst.join("proj")).unwrap();
        std::fs::write(src.join("a.txt"), b"ola").unwrap();
        std::fs::write(src.join("sub").join("b.bin"), vec![7u8; 40_000]).unwrap();
        std::fs::write(dst.join("proj").join("so-no-destino.txt"), b"fica").unwrap();
        create(
            r,
            "loc",
            RemoteKind::Local,
            &[("remote".into(), dst.display().to_string())],
        )
        .unwrap();
        let s = RemoteSettings::new("loc");

        let dry = copy(r, &src, "loc:proj", &s, None, true).unwrap();
        assert_eq!((dry.files, dry.bytes), (2, 40_003));
        assert!(!dst.join("proj").join("a.txt").exists());

        let out = copy(r, &src, "loc:proj", &s, None, false).unwrap();
        assert_eq!((out.files, out.bytes), (2, 40_003));
        assert!(!out.cap_reached);
        assert!(dst.join("proj").join("so-no-destino.txt").exists());
        assert!(dst.join("proj").join("sub").join("b.bin").exists());

        // Teto menor que o que falta: o rclone para no teto (código 8).
        std::fs::write(src.join("c.bin"), vec![1u8; 50_000]).unwrap();
        std::fs::write(src.join("d.bin"), vec![2u8; 50_000]).unwrap();
        let mut s2 = s.clone();
        s2.transfers = 1;
        let capped = copy(r, &src, "loc:proj", &s2, Some(10_000), false).unwrap();
        assert!(capped.cap_reached, "{capped:?}");
        assert!(capped.files < 2, "{capped:?}");
    }

    #[test]
    fn authorize_grava_token_com_rclone_falso() {
        let d = temp_dir();
        let tr = TestRclone::new(d.path());
        create(
            &tr.runner,
            "gdrive",
            RemoteKind::Drive,
            &[
                ("client_id".into(), "id.apps.googleusercontent.com".into()),
                ("client_secret".into(), "segredo".into()),
                ("scope".into(), "drive".into()),
            ],
        )
        .unwrap();
        let fake = tr.fake_authorize(d.path());
        let token = authorize_drive(&fake, "id", "segredo", Duration::from_secs(30)).unwrap();
        save_token(&tr.runner, "gdrive", &token).unwrap();
        let after = dump(&tr.runner).unwrap();
        assert!(after["gdrive"]["token"].contains("ya29.falso"), "{after:?}");

        let broken = tr
            .runner
            .clone()
            .with_program(d.path().join("nao-existe.exe"));
        assert_eq!(broken.version().unwrap_err().code(), "rclone_missing");
    }
}
