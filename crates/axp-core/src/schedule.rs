//! Agendamentos (spec 006): tipos, validação, próxima execução e o XML da tarefa do
//! Agendador de Tarefas do Windows (D-028, D-029). Funções puras: nada aqui fala com o Windows.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use time::{Date, Duration, PrimitiveDateTime, Time};

use crate::config::Config;
use crate::error::{Error, Result};

/// Pasta do app no Agendador de Tarefas. O app só mexe em tarefas dentro dela.
pub const TASK_FOLDER: &str = r"\AxChemy\";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ScheduleAction {
    /// `axp backup run <job>`
    Backup { job: String },
    /// `axp backup check <repo>`
    Check { repo: String },
    /// `axp backup restore-test <repo>`
    RestoreTest { repo: String },
    /// `axp remote copy <source> <remote> [--to <to>]`
    Copy {
        remote: String,
        source: PathBuf,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<String>,
    },
}

impl ScheduleAction {
    /// Comando `axp` equivalente à ação.
    pub fn command(&self) -> String {
        match self {
            ScheduleAction::Backup { job } => format!("axp backup run {job}"),
            ScheduleAction::Check { repo } => format!("axp backup check {repo}"),
            ScheduleAction::RestoreTest { repo } => format!("axp backup restore-test {repo}"),
            ScheduleAction::Copy { remote, source, to } => {
                let mut s = format!(
                    "axp remote copy {} {remote}",
                    crate::service_remote::quote(&source.display().to_string())
                );
                if let Some(t) = to {
                    s.push_str(&format!(" --to {}", crate::service_remote::quote(t)));
                }
                s
            }
        }
    }

    pub fn label(&self) -> String {
        match self {
            ScheduleAction::Backup { job } => format!("Backup · {job}"),
            ScheduleAction::Check { repo } => format!("Check · {repo}"),
            ScheduleAction::RestoreTest { repo } => format!("Restore test · {repo}"),
            ScheduleAction::Copy { remote, source, .. } => {
                format!("Copy · {} → {remote}", source.display())
            }
        }
    }

    /// Id sugerido: `bk-<job>`, `check-<repo>`, `rt-<repo>`, `copy-<remote>`.
    pub fn default_id(&self) -> String {
        let id = match self {
            ScheduleAction::Backup { job } => format!("bk-{job}"),
            ScheduleAction::Check { repo } => format!("check-{repo}"),
            ScheduleAction::RestoreTest { repo } => format!("rt-{repo}"),
            ScheduleAction::Copy { remote, .. } => format!("copy-{remote}"),
        };
        let id: String = id
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        id.trim_matches('-').chars().take(40).collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Weekday {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

impl Weekday {
    pub const ALL: [Weekday; 7] = [
        Weekday::Mon,
        Weekday::Tue,
        Weekday::Wed,
        Weekday::Thu,
        Weekday::Fri,
        Weekday::Sat,
        Weekday::Sun,
    ];

    fn xml(self) -> &'static str {
        match self {
            Weekday::Mon => "Monday",
            Weekday::Tue => "Tuesday",
            Weekday::Wed => "Wednesday",
            Weekday::Thu => "Thursday",
            Weekday::Fri => "Friday",
            Weekday::Sat => "Saturday",
            Weekday::Sun => "Sunday",
        }
    }

    pub fn short_en(self) -> &'static str {
        match self {
            Weekday::Mon => "Mon",
            Weekday::Tue => "Tue",
            Weekday::Wed => "Wed",
            Weekday::Thu => "Thu",
            Weekday::Fri => "Fri",
            Weekday::Sat => "Sat",
            Weekday::Sun => "Sun",
        }
    }

    /// Portuguese short name, still accepted as input (`--days seg,qua`).
    pub fn short_pt(self) -> &'static str {
        match self {
            Weekday::Mon => "seg",
            Weekday::Tue => "ter",
            Weekday::Wed => "qua",
            Weekday::Thu => "qui",
            Weekday::Fri => "sex",
            Weekday::Sat => "sáb",
            Weekday::Sun => "dom",
        }
    }

    fn from_time(w: time::Weekday) -> Self {
        match w {
            time::Weekday::Monday => Weekday::Mon,
            time::Weekday::Tuesday => Weekday::Tue,
            time::Weekday::Wednesday => Weekday::Wed,
            time::Weekday::Thursday => Weekday::Thu,
            time::Weekday::Friday => Weekday::Fri,
            time::Weekday::Saturday => Weekday::Sat,
            time::Weekday::Sunday => Weekday::Sun,
        }
    }

    pub fn parse(s: &str) -> Result<Self> {
        let v = s.trim().to_lowercase();
        Weekday::ALL
            .into_iter()
            .find(|w| {
                let en = format!("{w:?}").to_lowercase();
                v == en || v == w.short_pt() || (w.short_pt() == "sáb" && v == "sab")
            })
            .ok_or_else(|| Error::InvalidSchedule(format!("invalid day of the week: '{s}'")))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Trigger {
    /// Todo dia em `time` (HH:MM, hora local).
    Daily { time: String },
    /// Nos dias escolhidos, em `time`.
    Weekly { days: Vec<Weekday>, time: String },
}

impl Trigger {
    pub fn time(&self) -> &str {
        match self {
            Trigger::Daily { time } | Trigger::Weekly { time, .. } => time,
        }
    }

    pub fn describe(&self) -> String {
        match self {
            Trigger::Daily { time } => format!("every day at {time}"),
            Trigger::Weekly { days, time } => {
                let d: Vec<&str> = days.iter().map(|d| d.short_en()).collect();
                format!("{} at {time}", d.join(", "))
            }
        }
    }

    /// Argumentos `axp schedule add|set` equivalentes.
    pub fn args(&self) -> String {
        match self {
            Trigger::Daily { time } => format!("--daily {time}"),
            Trigger::Weekly { days, time } => {
                let d: Vec<String> = days
                    .iter()
                    .map(|d| format!("{d:?}").to_lowercase())
                    .collect();
                format!("--weekly {} --at {time}", d.join(","))
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RunOrigin {
    /// Pela tarefa do Agendador (`axp schedule exec`).
    Agendador,
    /// "Executar agora" (app ou `axp schedule run`).
    Manual,
}

impl RunOrigin {
    pub fn as_str(&self) -> &'static str {
        match self {
            RunOrigin::Agendador => "agendador",
            RunOrigin::Manual => "manual",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleLastRun {
    pub at: String,
    pub ok: bool,
    pub message: String,
    pub seconds: u64,
    pub origin: RunOrigin,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Schedule {
    pub id: String,
    pub action: ScheduleAction,
    pub trigger: Trigger,
    /// Roda assim que possível se o horário passou com o PC desligado (`StartWhenAvailable`).
    #[serde(default = "yes")]
    pub run_if_missed: bool,
    /// Só na tomada (`DisallowStartIfOnBatteries`).
    #[serde(default)]
    pub ac_only: bool,
    /// Só com rede (`RunOnlyIfNetworkAvailable`).
    #[serde(default = "yes")]
    pub network_only: bool,
    #[serde(default = "yes")]
    pub enabled: bool,
    pub created_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_run: Option<ScheduleLastRun>,
}

impl Schedule {
    /// `\AxChemy\<id>`: o único nome de tarefa que o app monta.
    pub fn task_name(&self) -> String {
        task_name(&self.id)
    }
}

pub fn task_name(id: &str) -> String {
    format!("{TASK_FOLDER}{id}")
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewSchedule {
    #[serde(default)]
    pub id: Option<String>,
    pub action: ScheduleAction,
    pub trigger: Trigger,
    #[serde(default)]
    pub run_if_missed: Option<bool>,
    #[serde(default)]
    pub ac_only: Option<bool>,
    #[serde(default)]
    pub network_only: Option<bool>,
}

/// Id: minúsculas, dígitos e '-' (2 a 40), começando por letra. Vai no nome da tarefa.
pub fn validate_id(id: &str) -> Result<()> {
    let ok = (2..=40).contains(&id.len())
        && id.starts_with(|c: char| c.is_ascii_lowercase())
        && !id.ends_with('-')
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if ok {
        Ok(())
    } else {
        Err(Error::InvalidSchedule(format!(
            "invalid id '{id}': use 2 to 40 characters, lowercase letters, digits and '-', starting with a letter"
        )))
    }
}

pub fn parse_time(s: &str) -> Result<Time> {
    let bad = || Error::InvalidSchedule(format!("invalid time '{s}': use HH:MM (e.g. 03:00)"));
    let (h, m) = s.trim().split_once(':').ok_or_else(bad)?;
    if h.is_empty() || h.len() > 2 || m.len() != 2 {
        return Err(bad());
    }
    let h: u8 = h.parse().map_err(|_| bad())?;
    let m: u8 = m.parse().map_err(|_| bad())?;
    Time::from_hms(h, m, 0).map_err(|_| bad())
}

/// Normaliza "3:5"-like inválidos; devolve sempre "HH:MM".
pub fn normalize_trigger(t: &Trigger) -> Result<Trigger> {
    let time = parse_time(t.time())?;
    let hhmm = format!("{:02}:{:02}", time.hour(), time.minute());
    Ok(match t {
        Trigger::Daily { .. } => Trigger::Daily { time: hhmm },
        Trigger::Weekly { days, .. } => {
            if days.is_empty() {
                return Err(Error::InvalidSchedule(
                    "a weekly schedule needs at least one day".into(),
                ));
            }
            let mut d = days.clone();
            d.sort();
            d.dedup();
            Trigger::Weekly {
                days: d,
                time: hhmm,
            }
        }
    })
}

/// Confere se o que a ação usa existe (trabalho, repositório, remote, pasta).
pub fn validate_action(c: &Config, a: &ScheduleAction) -> Result<()> {
    match a {
        ScheduleAction::Backup { job } => {
            if !c.jobs.iter().any(|j| &j.id == job) {
                return Err(Error::JobNotFound(job.clone()));
            }
        }
        ScheduleAction::Check { repo } | ScheduleAction::RestoreTest { repo } => {
            if !c.repos.iter().any(|r| &r.id == repo) {
                return Err(Error::BackupRepoNotFound(repo.clone()));
            }
        }
        ScheduleAction::Copy { source, .. } => {
            if !source.is_absolute() {
                return Err(Error::InvalidSchedule(format!(
                    "the source folder needs a full path: {}",
                    source.display()
                )));
            }
            if !source.is_dir() {
                return Err(Error::NotAFolder(source.clone()));
            }
        }
    }
    Ok(())
}

/// Agendamentos que usam o trabalho, ou o repositório.
pub fn users_of_job(c: &Config, job: &str) -> Vec<String> {
    c.schedules
        .iter()
        .filter(|s| matches!(&s.action, ScheduleAction::Backup { job: j } if j == job))
        .map(|s| s.id.clone())
        .collect()
}

pub fn users_of_repo(c: &Config, repo: &str) -> Vec<String> {
    c.schedules
        .iter()
        .filter(|s| {
            matches!(&s.action,
                ScheduleAction::Check { repo: r } | ScheduleAction::RestoreTest { repo: r } if r == repo)
        })
        .map(|s| s.id.clone())
        .collect()
}

/// Próxima execução depois de `now` (hora local). `None` se desligado.
pub fn next_run(s: &Schedule, now: PrimitiveDateTime) -> Option<PrimitiveDateTime> {
    if !s.enabled {
        return None;
    }
    let time = parse_time(s.trigger.time()).ok()?;
    let days: Vec<Weekday> = match &s.trigger {
        Trigger::Daily { .. } => Weekday::ALL.to_vec(),
        Trigger::Weekly { days, .. } => days.clone(),
    };
    (0..=7).find_map(|offset| {
        let date: Date = now.date().checked_add(Duration::days(offset))?;
        let at = PrimitiveDateTime::new(date, time);
        (at > now && days.contains(&Weekday::from_time(date.weekday()))).then_some(at)
    })
}

/// "AAAA-MM-DDTHH:MM" (hora local).
pub fn format_local(t: PrimitiveDateTime) -> String {
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}",
        t.year(),
        u8::from(t.month()),
        t.day(),
        t.hour(),
        t.minute()
    )
}

/// Hora local agora (sem fuso, como o Agendador do Windows usa).
pub fn local_now() -> PrimitiveDateTime {
    let now = time::OffsetDateTime::now_local().unwrap_or_else(|_| time::OffsetDateTime::now_utc());
    PrimitiveDateTime::new(now.date(), now.time())
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Aspas para um argumento do Windows (`CommandLineToArgvW`).
pub fn win_arg(s: &str) -> String {
    if !s.is_empty() && !s.chars().any(|c| c.is_whitespace() || c == '"') {
        return s.to_string();
    }
    let mut out = String::from("\"");
    let mut slashes = 0;
    for c in s.chars() {
        match c {
            '\\' => slashes += 1,
            '"' => {
                out.push_str(&"\\".repeat(slashes * 2 + 1));
                out.push('"');
                slashes = 0;
            }
            _ => {
                out.push_str(&"\\".repeat(slashes));
                out.push(c);
                slashes = 0;
            }
        }
    }
    out.push_str(&"\\".repeat(slashes * 2));
    out.push('"');
    out
}

/// O que a tarefa executa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TaskCommand {
    pub program: PathBuf,
    pub arguments: String,
    pub working_dir: PathBuf,
}

impl TaskCommand {
    /// `axp [--home <pasta>] schedule exec <id>`. `home` só quando não é a pasta padrão.
    pub fn exec(axp: &Path, home: Option<&Path>, work: &Path, id: &str) -> Self {
        let mut arguments = String::new();
        if let Some(h) = home {
            arguments.push_str(&format!("--home {} ", win_arg(&h.display().to_string())));
        }
        arguments.push_str(&format!("schedule exec {id}"));
        TaskCommand {
            program: axp.to_path_buf(),
            arguments,
            working_dir: work.to_path_buf(),
        }
    }

    pub fn display(&self) -> String {
        format!(
            "{} {}",
            win_arg(&self.program.display().to_string()),
            self.arguments
        )
    }
}

/// XML da tarefa (Task Scheduler 1.2). `start` é a data do primeiro disparo.
pub fn task_xml(s: &Schedule, cmd: &TaskCommand, start: Date) -> Result<String> {
    let time = parse_time(s.trigger.time())?;
    let boundary = format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:00",
        start.year(),
        u8::from(start.month()),
        start.day(),
        time.hour(),
        time.minute()
    );
    let schedule = match &s.trigger {
        Trigger::Daily { .. } => {
            "<ScheduleByDay><DaysInterval>1</DaysInterval></ScheduleByDay>".to_string()
        }
        Trigger::Weekly { days, .. } => {
            let d: String = days.iter().map(|d| format!("<{} />", d.xml())).collect();
            format!(
                "<ScheduleByWeek><DaysOfWeek>{d}</DaysOfWeek><WeeksInterval>1</WeeksInterval></ScheduleByWeek>"
            )
        }
    };
    let b = |v: bool| if v { "true" } else { "false" };
    Ok(format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Author>AxChemy Asset Pipeline</Author>
    <Description>{desc}</Description>
    <URI>{uri}</URI>
  </RegistrationInfo>
  <Triggers>
    <CalendarTrigger>
      <StartBoundary>{boundary}</StartBoundary>
      <Enabled>true</Enabled>
      {schedule}
    </CalendarTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>LeastPrivilege</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>{ac}</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>{ac}</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <StartWhenAvailable>{missed}</StartWhenAvailable>
    <RunOnlyIfNetworkAvailable>{net}</RunOnlyIfNetworkAvailable>
    <IdleSettings>
      <StopOnIdleEnd>false</StopOnIdleEnd>
      <RestartOnIdle>false</RestartOnIdle>
    </IdleSettings>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>{enabled}</Enabled>
    <Hidden>false</Hidden>
    <RunOnlyIfIdle>false</RunOnlyIfIdle>
    <WakeToRun>false</WakeToRun>
    <ExecutionTimeLimit>PT12H</ExecutionTimeLimit>
    <Priority>7</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>{program}</Command>
      <Arguments>{args}</Arguments>
      <WorkingDirectory>{work}</WorkingDirectory>
    </Exec>
  </Actions>
</Task>
"#,
        desc = esc(&format!("{} · {}", s.action.label(), s.trigger.describe())),
        uri = esc(&s.task_name()),
        ac = b(s.ac_only),
        missed = b(s.run_if_missed),
        net = b(s.network_only),
        enabled = b(s.enabled),
        program = esc(&cmd.program.display().to_string()),
        args = esc(&cmd.arguments),
        work = esc(&cmd.working_dir.display().to_string()),
    ))
}

/// UTF-16 LE com BOM: o formato que o `schtasks /XML` aceita sem surpresas.
pub fn utf16_bytes(xml: &str) -> Vec<u8> {
    let mut out = vec![0xFF, 0xFE];
    for u in xml.encode_utf16() {
        out.extend_from_slice(&u.to_le_bytes());
    }
    out
}

/// Argumentos do `schtasks` (o nome da tarefa é sempre `\AxChemy\<id>`).
pub fn schtasks_create(id: &str, xml_file: &Path) -> Vec<String> {
    vec![
        "/Create".into(),
        "/TN".into(),
        task_name(id),
        "/XML".into(),
        xml_file.display().to_string(),
        "/F".into(),
    ]
}

pub fn schtasks_delete(id: &str) -> Vec<String> {
    vec!["/Delete".into(), "/TN".into(), task_name(id), "/F".into()]
}

pub fn schtasks_query(id: &str) -> Vec<String> {
    vec!["/Query".into(), "/TN".into(), task_name(id)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::datetime;

    fn sched(trigger: Trigger) -> Schedule {
        Schedule {
            id: "bk-proj-meujogo".into(),
            action: ScheduleAction::Backup {
                job: "proj-meujogo".into(),
            },
            trigger,
            run_if_missed: true,
            ac_only: true,
            network_only: true,
            enabled: true,
            created_at: "2026-12-16T00:00:00Z".into(),
            last_run: None,
        }
    }

    #[test]
    fn valida_horario_id_e_dias() {
        assert!(parse_time("03:00").is_ok());
        assert!(parse_time("3:05").is_ok());
        for bad in ["24:00", "03:60", "3", "03:0", "aa:bb", ""] {
            assert!(parse_time(bad).is_err(), "{bad}");
        }
        assert!(validate_id("bk-proj-meujogo").is_ok());
        for bad in ["a", "Bk", "1bk", "bk-", r"..\x", "bk proj"] {
            assert!(validate_id(bad).is_err(), "{bad}");
        }
        let t = normalize_trigger(&Trigger::Weekly {
            days: vec![Weekday::Fri, Weekday::Mon, Weekday::Fri],
            time: "3:05".into(),
        })
        .unwrap();
        assert_eq!(
            t,
            Trigger::Weekly {
                days: vec![Weekday::Mon, Weekday::Fri],
                time: "03:05".into()
            }
        );
        assert!(
            normalize_trigger(&Trigger::Weekly {
                days: vec![],
                time: "03:00".into()
            })
            .is_err()
        );
        assert_eq!(Weekday::parse("sáb").unwrap(), Weekday::Sat);
        assert_eq!(Weekday::parse("sab").unwrap(), Weekday::Sat);
        assert_eq!(Weekday::parse("MON").unwrap(), Weekday::Mon);
        assert_eq!(
            ScheduleAction::Copy {
                remote: "Drive_X".into(),
                source: "C:\\x".into(),
                to: None
            }
            .default_id(),
            "copy-drive-x"
        );
    }

    #[test]
    fn proxima_execucao() {
        // 2026-12-16 é uma quarta-feira.
        let now = datetime!(2026-12-16 02:30);
        let d = sched(Trigger::Daily {
            time: "03:00".into(),
        });
        assert_eq!(next_run(&d, now), Some(datetime!(2026-12-16 03:00)));
        assert_eq!(
            next_run(&d, datetime!(2026-12-16 03:00)),
            Some(datetime!(2026-12-17 03:00))
        );
        let w = sched(Trigger::Weekly {
            days: vec![Weekday::Mon, Weekday::Wed],
            time: "01:00".into(),
        });
        assert_eq!(next_run(&w, now), Some(datetime!(2026-12-21 01:00)));
        let w2 = sched(Trigger::Weekly {
            days: vec![Weekday::Wed],
            time: "01:00".into(),
        });
        assert_eq!(next_run(&w2, now), Some(datetime!(2026-12-23 01:00)));
        let mut off = d.clone();
        off.enabled = false;
        assert_eq!(next_run(&off, now), None);
        assert_eq!(
            format_local(datetime!(2026-12-16 03:00)),
            "2026-12-16T03:00"
        );
    }

    #[test]
    fn xml_da_tarefa_e_argumentos_do_schtasks() {
        let s = sched(Trigger::Weekly {
            days: vec![Weekday::Mon, Weekday::Fri],
            time: "03:00".into(),
        });
        let cmd = TaskCommand::exec(
            Path::new(r"X:\Apps\AxChemy\axp.exe"),
            Some(Path::new(r"X:\dados com espaço")),
            Path::new(r"X:\dados com espaço"),
            &s.id,
        );
        assert_eq!(
            cmd.arguments,
            r#"--home "X:\dados com espaço" schedule exec bk-proj-meujogo"#
        );
        let xml = task_xml(&s, &cmd, time::macros::date!(2026 - 12 - 16)).unwrap();
        for part in [
            r"<URI>\AxChemy\bk-proj-meujogo</URI>",
            "<StartBoundary>2026-12-16T03:00:00</StartBoundary>",
            "<DaysOfWeek><Monday /><Friday /></DaysOfWeek>",
            "<DisallowStartIfOnBatteries>true</DisallowStartIfOnBatteries>",
            "<StartWhenAvailable>true</StartWhenAvailable>",
            "<RunOnlyIfNetworkAvailable>true</RunOnlyIfNetworkAvailable>",
            "<MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>",
            "<LogonType>InteractiveToken</LogonType>",
            r"<Command>X:\Apps\AxChemy\axp.exe</Command>",
            "<Arguments>--home &quot;X:\\dados com espaço&quot; schedule exec bk-proj-meujogo</Arguments>",
            "<Enabled>true</Enabled>",
        ] {
            assert!(xml.contains(part), "falta {part} em\n{xml}");
        }
        let mut off = s.clone();
        off.enabled = false;
        off.ac_only = false;
        let xml = task_xml(&off, &cmd, time::macros::date!(2026 - 12 - 16)).unwrap();
        assert!(xml.contains("<Settings>") && xml.contains("    <Enabled>false</Enabled>"));
        assert!(xml.contains("<DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>"));
        let bytes = utf16_bytes("<a>");
        assert_eq!(bytes, vec![0xFF, 0xFE, b'<', 0, b'a', 0, b'>', 0]);
        assert_eq!(
            schtasks_create("bk-x", Path::new(r"X:\t\x.xml")),
            vec![
                "/Create",
                "/TN",
                r"\AxChemy\bk-x",
                "/XML",
                r"X:\t\x.xml",
                "/F"
            ]
        );
        assert_eq!(
            schtasks_delete("bk-x"),
            vec!["/Delete", "/TN", r"\AxChemy\bk-x", "/F"]
        );
        assert_eq!(win_arg(r"C:\a b\"), r#""C:\a b\\""#);
        assert_eq!(win_arg("simples"), "simples");
    }
}
