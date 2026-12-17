//! Progresso, log e depuração de operações demoradas (B-008, D-042).
//!
//! Uma `Op` é uma operação em andamento (migrar LFS, verificar, backup...). Quem chama (app ou
//! CLI) cria a `Op` com um destino para os eventos e, opcionalmente, um arquivo de log, e roda
//! o trabalho dentro de [`scope`]. O núcleo não recebe a `Op` por parâmetro: cada passo pega a
//! operação atual com [`current`] e informa fase, contagem e bytes; o `GitRunner`, o restic e o
//! rclone registram sozinhos cada comando que rodam. Sem `Op` (testes, chamadas rápidas), tudo
//! isso não faz nada.
//!
//! A operação atual vive numa variável da tarefa tokio e é repassada à thread de
//! `spawn_blocking` por [`crate::service::blocking`].

use std::cell::RefCell;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;

/// Intervalo mínimo entre dois eventos de progresso (as fases e o log saem sempre).
const THROTTLE: Duration = Duration::from_millis(200);
/// Linhas de saída de um comando que vão para o log no modo de depuração.
const DEBUG_LINES: usize = 400;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    Start,
    Phase,
    Progress,
    Log,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Info,
    Warn,
    Error,
    Debug,
}

/// O que o app e a CLI recebem. `done`/`total` contam itens (objetos, arquivos) e
/// `bytes_done`/`bytes_total`, bytes; total 0 = sem total conhecido (barra indeterminada).
#[derive(Debug, Clone, Serialize)]
pub struct OpEvent {
    pub id: String,
    pub title: String,
    pub kind: EventKind,
    pub phase: String,
    pub label: String,
    pub done: u64,
    pub total: u64,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub elapsed_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<Level>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ok: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log_file: Option<String>,
}

pub type Sink = Arc<dyn Fn(&OpEvent) + Send + Sync>;

enum LogAt<'a> {
    Dir(&'a Path),
    File(&'a Path),
}

#[derive(Default)]
struct State {
    phase: String,
    label: String,
    done: u64,
    total: u64,
    bytes_done: u64,
    bytes_total: u64,
    last_emit: Option<Instant>,
    ended: bool,
}

struct Inner {
    id: String,
    title: String,
    started: Instant,
    debug: bool,
    sink: Option<Sink>,
    log: Mutex<Option<File>>,
    log_path: Option<PathBuf>,
    state: Mutex<State>,
}

/// Operação em andamento. Clonar é barato (mesmo estado).
#[derive(Clone)]
pub struct Op(Arc<Inner>);

impl std::fmt::Debug for Op {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Op").field("id", &self.0.id).finish()
    }
}

/// Nome de arquivo seguro a partir de um texto (`lfs use meujogo` → `lfs-use-meujogo`).
fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').chars().take(60).collect()
}

fn stamp(fmt: &[time::format_description::BorrowedFormatItem<'_>]) -> String {
    let now = time::OffsetDateTime::now_local().unwrap_or_else(|_| time::OffsetDateTime::now_utc());
    now.format(fmt).unwrap_or_default()
}

/// Pasta dos logs dentro da pasta de dados.
pub fn logs_dir(home_root: &Path) -> PathBuf {
    home_root.join("logs")
}

/// Registro geral do app, um arquivo por dia: `logs/app_AAAA-MM-DD.log`. Guarda o que o app
/// fez (comandos chamados, tempo, erros, operações e falhas da interface) para investigar
/// depois. Nunca recebe senhas: quem chama manda só o nome do comando e o resultado.
pub fn app_log_path(home_root: &Path) -> PathBuf {
    logs_dir(home_root).join(format!(
        "app_{}.log",
        stamp(time::macros::format_description!("[year]-[month]-[day]"))
    ))
}

/// Acrescenta linhas ao registro do dia (`level` é info, warn, error ou debug).
pub fn app_log(home_root: &Path, lines: &[(String, String)]) -> std::io::Result<PathBuf> {
    let path = app_log_path(home_root);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)?;
    let t = stamp(time::macros::format_description!(
        "[hour]:[minute]:[second]"
    ));
    for (level, line) in lines {
        let tag = match level.as_str() {
            "warn" => "AVISO ",
            "error" => "ERRO ",
            "debug" => "DEBUG ",
            _ => "",
        };
        // Uma entrada por linha: quebras viram " | ".
        let one = line.replace("\r\n", " | ").replace('\n', " | ");
        writeln!(f, "{t} {tag}{one}")?;
    }
    Ok(path)
}

/// As últimas `n` linhas do registro do dia (vazio se ainda não há).
pub fn app_log_tail(home_root: &Path, n: usize) -> (PathBuf, String) {
    let path = app_log_path(home_root);
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.len().saturating_sub(n);
    (path, lines[start..].join("\n"))
}

impl Op {
    /// `id` identifica a operação nos eventos; `title` é o texto mostrado ("Migrar LFS de
    /// meujogo"). Com `log_dir`, grava `<log_dir>/<data>_<hora>_<id>.log`.
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        sink: Option<Sink>,
        log_dir: Option<&Path>,
        debug: bool,
    ) -> Op {
        Self::build(
            id.into(),
            title.into(),
            sink,
            log_dir.map(LogAt::Dir),
            debug,
        )
    }

    /// Como [`Op::new`], com o log num arquivo escolhido (CLI `--log-file`; acrescenta).
    pub fn to_file(
        id: impl Into<String>,
        title: impl Into<String>,
        sink: Option<Sink>,
        file: &Path,
        debug: bool,
    ) -> Op {
        Self::build(
            id.into(),
            title.into(),
            sink,
            Some(LogAt::File(file)),
            debug,
        )
    }

    fn build(
        id: String,
        title: String,
        sink: Option<Sink>,
        log: Option<LogAt<'_>>,
        debug: bool,
    ) -> Op {
        let (file, path) = match log {
            Some(LogAt::File(p)) => {
                if let Some(d) = p.parent().filter(|d| !d.as_os_str().is_empty()) {
                    let _ = std::fs::create_dir_all(d);
                }
                let f = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(p)
                    .ok();
                let path = f.as_ref().map(|_| p.to_path_buf());
                (f, path)
            }
            Some(LogAt::Dir(dir)) => {
                let name = format!(
                    "{}_{}.log",
                    stamp(time::macros::format_description!(
                        "[year]-[month]-[day]_[hour][minute][second]"
                    )),
                    slug(&id)
                );
                let path = dir.join(name);
                let file = std::fs::create_dir_all(dir)
                    .ok()
                    .and_then(|_| File::create(&path).ok());
                let path = file.as_ref().map(|_| path);
                (file, path)
            }
            None => (None, None),
        };
        let op = Op(Arc::new(Inner {
            id,
            title,
            started: Instant::now(),
            debug,
            sink,
            log: Mutex::new(file),
            log_path: path,
            state: Mutex::new(State::default()),
        }));
        op.write_log(&format!("== {} ==", op.0.title));
        op.emit(EventKind::Start, None, None, None);
        op
    }

    /// Operação que não informa nada (o padrão quando ninguém pediu progresso).
    pub fn quiet() -> Op {
        Op::new("", "", None, None, false)
    }

    pub fn id(&self) -> &str {
        &self.0.id
    }

    pub fn debug(&self) -> bool {
        self.0.debug
    }

    pub fn log_file(&self) -> Option<&Path> {
        self.0.log_path.as_deref()
    }

    fn write_log(&self, line: &str) {
        if let Ok(mut g) = self.0.log.lock()
            && let Some(f) = g.as_mut()
        {
            let t = stamp(time::macros::format_description!(
                "[hour]:[minute]:[second]"
            ));
            let _ = writeln!(f, "{t} {line}");
        }
    }

    fn emit(&self, kind: EventKind, line: Option<String>, level: Option<Level>, ok: Option<bool>) {
        let Some(sink) = &self.0.sink else { return };
        let ev = {
            let s = self.0.state.lock().expect("estado da operação");
            OpEvent {
                id: self.0.id.clone(),
                title: self.0.title.clone(),
                kind,
                phase: s.phase.clone(),
                label: s.label.clone(),
                done: s.done,
                total: s.total,
                bytes_done: s.bytes_done,
                bytes_total: s.bytes_total,
                elapsed_ms: self.0.started.elapsed().as_millis() as u64,
                line,
                level,
                ok,
                log_file: self.0.log_path.as_ref().map(|p| p.display().to_string()),
            }
        };
        sink(&ev);
    }

    /// Começa uma fase. `total`/`bytes_total` 0 = sem total conhecido.
    pub fn phase(&self, key: &str, label: &str, total: u64, bytes_total: u64) {
        {
            let mut s = self.0.state.lock().expect("estado da operação");
            s.phase = key.to_string();
            s.label = label.to_string();
            s.done = 0;
            s.total = total;
            s.bytes_done = 0;
            s.bytes_total = bytes_total;
            s.last_emit = Some(Instant::now());
        }
        let detail = match (total, bytes_total) {
            (0, 0) => String::new(),
            (t, 0) => format!(" ({t})"),
            (t, b) => format!(" ({t}, {})", human_bytes(b)),
        };
        self.write_log(&format!("-- {label}{detail}"));
        self.emit(EventKind::Phase, None, None, None);
    }

    fn progress_emit(&self, force: bool) {
        let due = {
            let mut s = self.0.state.lock().expect("estado da operação");
            let due = force
                || s.last_emit.is_none_or(|t| t.elapsed() >= THROTTLE)
                || (s.total > 0 && s.done >= s.total);
            if due {
                s.last_emit = Some(Instant::now());
            }
            due
        };
        if due {
            self.emit(EventKind::Progress, None, None, None);
        }
    }

    /// Valores absolutos da fase atual.
    pub fn set(&self, done: u64, bytes_done: u64) {
        {
            let mut s = self.0.state.lock().expect("estado da operação");
            s.done = done;
            s.bytes_done = bytes_done;
        }
        self.progress_emit(false);
    }

    /// Soma ao que já foi feito na fase atual.
    pub fn add(&self, items: u64, bytes: u64) {
        {
            let mut s = self.0.state.lock().expect("estado da operação");
            s.done += items;
            s.bytes_done += bytes;
        }
        self.progress_emit(false);
    }

    /// Troca o total da fase (quando só se descobre no meio).
    pub fn set_total(&self, total: u64, bytes_total: u64) {
        {
            let mut s = self.0.state.lock().expect("estado da operação");
            s.total = total;
            s.bytes_total = bytes_total;
        }
        self.progress_emit(true);
    }

    pub fn log(&self, level: Level, line: impl Into<String>) {
        if level == Level::Debug && !self.0.debug {
            return;
        }
        let line = line.into();
        let tag = match level {
            Level::Info => "",
            Level::Warn => "AVISO ",
            Level::Error => "ERRO ",
            Level::Debug => "debug ",
        };
        self.write_log(&format!("{tag}{line}"));
        self.emit(EventKind::Log, Some(line), Some(level), None);
    }

    pub fn info(&self, line: impl Into<String>) {
        self.log(Level::Info, line)
    }

    pub fn warn(&self, line: impl Into<String>) {
        self.log(Level::Warn, line)
    }

    /// Fecha a operação (uma vez só): `Ok` ou a mensagem de erro.
    pub fn end(&self, result: std::result::Result<(), String>) {
        {
            let mut s = self.0.state.lock().expect("estado da operação");
            if s.ended {
                return;
            }
            s.ended = true;
        }
        let secs = self.0.started.elapsed().as_secs_f64();
        let ok = result.is_ok();
        let line = match result {
            Ok(()) => format!("concluído em {}", human_secs(secs)),
            Err(m) => format!("falhou depois de {}: {m}", human_secs(secs)),
        };
        self.write_log(&format!("== {line}"));
        self.emit(
            EventKind::End,
            Some(line),
            Some(if ok { Level::Info } else { Level::Error }),
            Some(ok),
        );
    }

    /// Registra um comando externo antes de rodar (valores de senha e token viram `***`).
    pub fn command(&self, program: &str, args: &[&str], cwd: Option<&Path>) {
        let mut line = format!("$ {program} {}", redact(args).join(" "));
        if let Some(d) = cwd
            && self.0.debug
        {
            line.push_str(&format!("   (em {})", d.display()));
        }
        self.info(line);
    }

    /// Registra o fim de um comando externo: em erro, as últimas linhas do stderr; no modo de
    /// depuração, a saída inteira (até `DEBUG_LINES` linhas de cada).
    pub fn command_done(
        &self,
        program: &str,
        success: bool,
        stdout: &str,
        stderr: &str,
        secs: f64,
    ) {
        if !success {
            let tail: Vec<&str> = stderr.lines().filter(|l| !l.trim().is_empty()).collect();
            let from = tail.len().saturating_sub(8);
            self.warn(format!(
                "{program} terminou com erro ({})",
                human_secs(secs)
            ));
            for l in &tail[from..] {
                self.warn(format!("  {l}"));
            }
        } else if secs >= 2.0 {
            self.info(format!("  ok ({})", human_secs(secs)));
        }
        if self.0.debug {
            for (name, text) in [("stdout", stdout), ("stderr", stderr)] {
                let lines: Vec<&str> = text.lines().collect();
                for l in lines.iter().take(DEBUG_LINES) {
                    self.log(Level::Debug, format!("  [{name}] {l}"));
                }
                if lines.len() > DEBUG_LINES {
                    self.log(
                        Level::Debug,
                        format!("  [{name}] … mais {} linhas", lines.len() - DEBUG_LINES),
                    );
                }
            }
        }
    }
}

fn sensitive(key: &str) -> bool {
    let k = key.trim_start_matches('-').to_ascii_lowercase();
    ["token", "pass", "secret", "key", "auth", "credential"]
        .iter()
        .any(|s| k.contains(s))
        && !k.ends_with("-file")
        && !k.ends_with("-stdin")
}

/// Argumentos sem segredos: `chave=valor`, `--chave valor` e pares `chave valor` (como no
/// `rclone config create`) cujo nome lembre senha ou token ficam com `***`.
pub fn redact(args: &[&str]) -> Vec<String> {
    let mut out = Vec::with_capacity(args.len());
    let mut hide_next = false;
    for a in args {
        if hide_next {
            out.push("***".to_string());
            hide_next = false;
            continue;
        }
        if let Some((k, _)) = a.split_once('=')
            && sensitive(k)
        {
            out.push(format!("{k}=***"));
            continue;
        }
        if !a.contains(['/', '\\', ' ']) && sensitive(a) {
            hide_next = true;
        }
        out.push(a.to_string());
    }
    out
}

pub fn human_bytes(b: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = b as f64;
    let mut i = 0;
    while v >= 1024.0 && i < UNITS.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{b} B")
    } else {
        format!("{v:.1} {}", UNITS[i]).replace('.', ",")
    }
}

pub fn human_secs(s: f64) -> String {
    if s < 60.0 {
        format!("{s:.1} s").replace('.', ",")
    } else if s < 3600.0 {
        format!("{} min {:02} s", (s / 60.0) as u64, (s % 60.0) as u64)
    } else {
        format!(
            "{} h {:02} min",
            (s / 3600.0) as u64,
            ((s % 3600.0) / 60.0) as u64
        )
    }
}

tokio::task_local! {
    static TASK_OP: Op;
}

thread_local! {
    static THREAD_OP: RefCell<Option<Op>> = const { RefCell::new(None) };
}

/// A operação em andamento nesta tarefa ou thread, se houver.
pub fn current() -> Option<Op> {
    THREAD_OP
        .with(|t| t.borrow().clone())
        .or_else(|| TASK_OP.try_with(Op::clone).ok())
}

/// Roda `fut` com `op` como operação atual e fecha a operação com o resultado.
pub async fn scope<T, E: std::fmt::Display>(
    op: Op,
    fut: impl std::future::Future<Output = std::result::Result<T, E>>,
) -> std::result::Result<T, E> {
    let r = TASK_OP.scope(op.clone(), fut).await;
    op.end(r.as_ref().map(|_| ()).map_err(|e| e.to_string()));
    r
}

/// Roda `f` nesta thread com `op` como operação atual (usado ao passar para `spawn_blocking`
/// e em código síncrono, como a CLI).
pub fn with_op<T>(op: Option<Op>, f: impl FnOnce() -> T) -> T {
    let prev = THREAD_OP.with(|t| t.replace(op));
    let r = f();
    THREAD_OP.with(|t| *t.borrow_mut() = prev);
    r
}

/// Informa a fase na operação atual (atalho).
pub fn phase(key: &str, label: &str, total: u64, bytes_total: u64) {
    if let Some(op) = current() {
        op.phase(key, label, total, bytes_total);
    }
}

/// Soma progresso na operação atual (atalho).
pub fn add(items: u64, bytes: u64) {
    if let Some(op) = current() {
        op.add(items, bytes);
    }
}

/// Linha de log na operação atual (atalho).
pub fn info(line: impl Into<String>) {
    if let Some(op) = current() {
        op.info(line);
    }
}

/// Acompanha arquivos que vão aparecendo (cópia para um store em pasta, download de objetos):
/// a cada segundo conta quantos dos `files` existem e soma os tamanhos esperados. Para quando o
/// guarda volta (drop).
pub struct FileWatch {
    stop: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl FileWatch {
    pub fn start(files: Vec<(PathBuf, u64)>) -> Option<FileWatch> {
        let op = current()?;
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let handle = std::thread::spawn(move || {
            let mut seen = vec![false; files.len()];
            let (mut n, mut bytes) = (0u64, 0u64);
            loop {
                for (i, (p, size)) in files.iter().enumerate() {
                    if !seen[i] && p.is_file() {
                        seen[i] = true;
                        n += 1;
                        bytes += size;
                    }
                }
                op.set(n, bytes);
                if n as usize == files.len() {
                    break;
                }
                for _ in 0..10 {
                    if flag.load(Ordering::Relaxed) {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
        });
        Some(FileWatch {
            stop,
            handle: Some(handle),
        })
    }
}

impl Drop for FileWatch {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registro_do_app_por_dia() {
        let dir = tempfile::tempdir().unwrap();
        let p = app_log(
            dir.path(),
            &[
                ("info".into(), "app aberto".into()),
                ("error".into(), "lfs_use falhou\nsegunda linha".into()),
            ],
        )
        .unwrap();
        assert!(p.starts_with(logs_dir(dir.path())));
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        assert!(name.starts_with("app_") && name.ends_with(".log"), "{name}");
        let (p2, tail) = app_log_tail(dir.path(), 1);
        assert_eq!(p, p2);
        assert!(
            tail.ends_with("ERRO lfs_use falhou | segunda linha"),
            "{tail}"
        );
        assert!(!tail.contains("app aberto"));
    }

    #[test]
    fn eventos_e_log_em_arquivo() {
        let dir = tempfile::tempdir().unwrap();
        let got: Arc<Mutex<Vec<OpEvent>>> = Arc::default();
        let g = got.clone();
        let sink: Sink = Arc::new(move |e| g.lock().unwrap().push(e.clone()));
        let op = Op::new(
            "lfs use MeuJogo",
            "Migrar LFS",
            Some(sink),
            Some(dir.path()),
            false,
        );
        with_op(Some(op.clone()), || {
            phase("push", "Enviar", 2, 30);
            add(1, 10);
            add(1, 20);
            info("linha");
            current()
                .unwrap()
                .log(Level::Debug, "só no modo de depuração");
        });
        assert!(
            current().is_none(),
            "a operação não vaza para fora do escopo"
        );
        op.end(Ok(()));
        op.end(Err("de novo".into()));

        let ev = got.lock().unwrap();
        assert_eq!(ev.first().unwrap().kind, EventKind::Start);
        let last = ev.last().unwrap();
        assert_eq!((last.kind, last.ok), (EventKind::End, Some(true)));
        assert_eq!(ev.iter().filter(|e| e.kind == EventKind::End).count(), 1);
        let p = ev.iter().rfind(|e| e.kind == EventKind::Progress).unwrap();
        assert_eq!((p.done, p.total, p.bytes_done), (2, 2, 30));
        assert!(!ev.iter().any(|e| e.level == Some(Level::Debug)));

        let path = op.log_file().unwrap();
        assert!(
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .ends_with("_lfs-use-meujogo.log")
        );
        let text = std::fs::read_to_string(path).unwrap();
        assert!(text.contains("-- Enviar (2, 30 B)") && text.contains("linha"));
        assert!(text.contains("concluído em"));
    }

    #[test]
    fn comandos_no_log_sem_segredos() {
        let r = redact(&[
            "config",
            "create",
            "nuvem",
            "drive",
            "token",
            "{\"a\":1}",
            "client_secret=xyz",
            "--password-file",
            "X:\\s.txt",
            "--pass",
            "abc",
        ]);
        assert_eq!(
            r,
            [
                "config",
                "create",
                "nuvem",
                "drive",
                "token",
                "***",
                "client_secret=***",
                "--password-file",
                "X:\\s.txt",
                "--pass",
                "***"
            ]
        );
    }

    #[tokio::test]
    async fn escopo_passa_para_blocking() {
        let got: Arc<Mutex<Vec<OpEvent>>> = Arc::default();
        let g = got.clone();
        let sink: Sink = Arc::new(move |e| g.lock().unwrap().push(e.clone()));
        let op = Op::new("x", "X", Some(sink), None, true);
        let r: Result<u8, String> = scope(op, async {
            crate::service::blocking(|| {
                info("dentro da thread");
                Ok(7)
            })
            .await
            .map_err(|e| e.to_string())
        })
        .await;
        assert_eq!(r.unwrap(), 7);
        let ev = got.lock().unwrap();
        assert!(
            ev.iter()
                .any(|e| e.line.as_deref() == Some("dentro da thread"))
        );
        assert_eq!(ev.last().unwrap().ok, Some(true));
    }
}
