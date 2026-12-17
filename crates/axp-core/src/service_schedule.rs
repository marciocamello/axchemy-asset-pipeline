//! `Workspace`: agendamentos (spec 006). As tarefas chamam `axp schedule exec <id>` (D-029);
//! cada execução vai para `schedule_runs` (D-030). O app só mexe em `\AxChemy\<id>` (D-028).

use std::path::PathBuf;
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::activity::{ActivityStatus, ActivityStore, NewActivity, ScheduleRun};
use crate::config;
use crate::error::{Error, Result};
use crate::home::HomeSource;
use crate::remote::human;
use crate::schedule::{
    self, NewSchedule, RunOrigin, Schedule, ScheduleAction, ScheduleLastRun, TaskCommand, Trigger,
};
use crate::scheduler::{Scheduler, SchedulerInfo};
use crate::service::{Workspace, blocking, now};
use crate::service_remote::quote;

#[derive(Debug, Clone, Serialize)]
pub struct ScheduleInfo {
    pub scheduler: SchedulerInfo,
    /// `axp.exe` que as tarefas chamam.
    pub axp: PathBuf,
    pub axp_found: bool,
    pub total: usize,
    pub enabled: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScheduleView {
    #[serde(flatten)]
    pub schedule: Schedule,
    /// `\AxChemy\<id>`.
    pub task: String,
    pub action_label: String,
    pub trigger_label: String,
    /// Próxima execução, hora local `AAAA-MM-DDTHH:MM`; `None` se desligado.
    pub next_run: Option<String>,
    /// A tarefa existe no agendador.
    pub registered: bool,
    /// O que a tarefa executa.
    pub command: String,
    /// Comando `axp` da ação.
    pub action_cli: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScheduleDone {
    pub schedule: ScheduleView,
    pub cli: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ScheduleUpdate {
    pub id: String,
    #[serde(default)]
    pub trigger: Option<Trigger>,
    #[serde(default)]
    pub run_if_missed: Option<bool>,
    #[serde(default)]
    pub ac_only: Option<bool>,
    #[serde(default)]
    pub network_only: Option<bool>,
    #[serde(default)]
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScheduleRunDone {
    pub schedule: String,
    pub ok: bool,
    pub message: String,
    pub seconds: u64,
    pub origin: RunOrigin,
    pub started_at: String,
    pub cli: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

fn opt_args(run_if_missed: Option<bool>, ac: Option<bool>, net: Option<bool>) -> String {
    let mut s = String::new();
    if let Some(v) = run_if_missed {
        s.push_str(&format!(" --run-if-missed {v}"));
    }
    if let Some(v) = ac {
        s.push_str(&format!(" --ac-only {v}"));
    }
    if let Some(v) = net {
        s.push_str(&format!(" --network-only {v}"));
    }
    s
}

fn action_args(a: &ScheduleAction) -> String {
    match a {
        ScheduleAction::Backup { job } => format!("--backup {job}"),
        ScheduleAction::Check { repo } => format!("--check {repo}"),
        ScheduleAction::RestoreTest { repo } => format!("--restore-test {repo}"),
        ScheduleAction::Copy { remote, source, to } => {
            let mut s = format!(
                "--copy {} --remote {remote}",
                quote(&source.display().to_string())
            );
            if let Some(t) = to {
                s.push_str(&format!(" --to {}", quote(t)));
            }
            s
        }
    }
}

impl Workspace {
    fn task_command(&self, id: &str) -> TaskCommand {
        // Fora da pasta padrão, a tarefa precisa saber qual pasta de dados usar.
        let home = (self.home.source() != HomeSource::AppData).then(|| self.home.root());
        TaskCommand::exec(&self.axp_path(), home, self.home.root(), id)
    }

    pub fn schedule_info(&self) -> Result<ScheduleInfo> {
        let c = config::load(&self.home)?;
        let axp = self.axp_path();
        Ok(ScheduleInfo {
            scheduler: self.scheduler().info(),
            axp_found: axp.is_file(),
            axp,
            total: c.schedules.len(),
            enabled: c.schedules.iter().filter(|s| s.enabled).count(),
        })
    }

    fn schedule_view(&self, s: &Schedule, sched: &Scheduler) -> ScheduleView {
        ScheduleView {
            task: s.task_name(),
            action_label: s.action.label(),
            trigger_label: s.trigger.describe(),
            next_run: schedule::next_run(s, schedule::local_now()).map(schedule::format_local),
            registered: sched.exists(&s.id).unwrap_or(false),
            command: self.task_command(&s.id).display(),
            action_cli: s.action.command(),
            schedule: s.clone(),
        }
    }

    pub async fn list_schedules(&self) -> Result<Vec<ScheduleView>> {
        let c = config::load(&self.home)?;
        let ws = self.clone();
        blocking(move || {
            let sched = ws.scheduler();
            Ok(c.schedules
                .iter()
                .map(|s| ws.schedule_view(s, &sched))
                .collect())
        })
        .await
    }

    pub async fn get_schedule(&self, id: &str) -> Result<ScheduleView> {
        self.list_schedules()
            .await?
            .into_iter()
            .find(|s| s.schedule.id == id)
            .ok_or_else(|| Error::ScheduleNotFound(id.to_string()))
    }

    /// Comando `axp schedule add` equivalente.
    pub fn add_schedule_command(n: &NewSchedule) -> String {
        let mut s = format!("axp schedule add {}", action_args(&n.action));
        s.push(' ');
        let t = schedule::normalize_trigger(&n.trigger).unwrap_or_else(|_| n.trigger.clone());
        s.push_str(&t.args());
        if let Some(id) = &n.id {
            s.push_str(&format!(" --id {id}"));
        }
        s.push_str(&opt_args(n.run_if_missed, n.ac_only, n.network_only));
        s
    }

    /// Grava a tarefa no agendador (cria ou substitui).
    async fn register(&self, s: &Schedule) -> Result<()> {
        let xml = schedule::task_xml(s, &self.task_command(&s.id), schedule::local_now().date())?;
        let sched = self.scheduler();
        let id = s.id.clone();
        blocking(move || sched.register(&id, &xml)).await
    }

    async fn schedule_note(
        &self,
        status: ActivityStatus,
        action: &str,
        detail: String,
        cli: &str,
    ) -> Option<String> {
        self.log(
            NewActivity {
                status,
                action: action.into(),
                detail,
                cli: cli.to_string(),
            },
            &now(),
        )
        .await
    }

    pub async fn add_schedule(&self, n: NewSchedule) -> Result<ScheduleDone> {
        let mut c = config::load(&self.home)?;
        let id = n.id.clone().unwrap_or_else(|| n.action.default_id());
        schedule::validate_id(&id)?;
        if c.schedules.iter().any(|s| s.id == id) {
            return Err(Error::DuplicateSchedule(id));
        }
        schedule::validate_action(&c, &n.action)?;
        if let ScheduleAction::Copy { remote, .. } = &n.action {
            self.get_remote(remote).await?;
        }
        let s = Schedule {
            id: id.clone(),
            action: n.action.clone(),
            trigger: schedule::normalize_trigger(&n.trigger)?,
            run_if_missed: n.run_if_missed.unwrap_or(true),
            ac_only: n.ac_only.unwrap_or(false),
            network_only: n.network_only.unwrap_or(true),
            enabled: true,
            created_at: now(),
            last_run: None,
        };
        self.register(&s).await?;
        c.schedules.push(s.clone());
        if let Err(e) = config::save(&self.home, &c) {
            let sched = self.scheduler();
            let _ = blocking(move || sched.unregister(&id)).await;
            return Err(e);
        }
        let cli = Self::add_schedule_command(&n);
        let warning = self
            .schedule_note(
                ActivityStatus::Ok,
                "schedule add",
                format!("{} · {} · {}", s.id, s.action.label(), s.trigger.describe()),
                &cli,
            )
            .await;
        let sched = self.scheduler();
        Ok(ScheduleDone {
            schedule: self.schedule_view(&s, &sched),
            cli,
            warning,
        })
    }

    pub async fn set_schedule(&self, u: ScheduleUpdate) -> Result<ScheduleDone> {
        let mut c = config::load(&self.home)?;
        let s = c
            .schedules
            .iter_mut()
            .find(|s| s.id == u.id)
            .ok_or_else(|| Error::ScheduleNotFound(u.id.clone()))?;
        let before = s.clone();
        if let Some(t) = &u.trigger {
            s.trigger = schedule::normalize_trigger(t)?;
        }
        if let Some(v) = u.run_if_missed {
            s.run_if_missed = v;
        }
        if let Some(v) = u.ac_only {
            s.ac_only = v;
        }
        if let Some(v) = u.network_only {
            s.network_only = v;
        }
        if let Some(v) = u.enabled {
            s.enabled = v;
        }
        let s = s.clone();
        self.register(&s).await?;
        if let Err(e) = config::save(&self.home, &c) {
            let _ = self.register(&before).await;
            return Err(e);
        }
        let (action, cli) = match (
            u.enabled,
            &u.trigger,
            u.run_if_missed,
            u.ac_only,
            u.network_only,
        ) {
            (Some(true), None, None, None, None) => {
                ("schedule enable", format!("axp schedule enable {}", s.id))
            }
            (Some(false), None, None, None, None) => {
                ("schedule disable", format!("axp schedule disable {}", s.id))
            }
            _ => {
                let mut cli = format!("axp schedule set {}", s.id);
                if u.trigger.is_some() {
                    cli.push(' ');
                    cli.push_str(&s.trigger.args());
                }
                cli.push_str(&opt_args(u.run_if_missed, u.ac_only, u.network_only));
                ("schedule set", cli)
            }
        };
        let warning = self
            .schedule_note(
                ActivityStatus::Ok,
                action,
                format!(
                    "{} · {}{}",
                    s.id,
                    s.trigger.describe(),
                    if s.enabled { "" } else { " · desligado" }
                ),
                &cli,
            )
            .await;
        let sched = self.scheduler();
        Ok(ScheduleDone {
            schedule: self.schedule_view(&s, &sched),
            cli,
            warning,
        })
    }

    pub async fn enable_schedule(&self, id: &str, enabled: bool) -> Result<ScheduleDone> {
        self.set_schedule(ScheduleUpdate {
            id: id.to_string(),
            enabled: Some(enabled),
            ..Default::default()
        })
        .await
    }

    /// Tira a tarefa `\AxChemy\<id>` e o agendamento. O histórico de execuções fica.
    pub async fn remove_schedule(&self, id: &str) -> Result<String> {
        let mut c = config::load(&self.home)?;
        if !c.schedules.iter().any(|s| s.id == id) {
            return Err(Error::ScheduleNotFound(id.to_string()));
        }
        let sched = self.scheduler();
        let tid = id.to_string();
        blocking(move || sched.unregister(&tid)).await?;
        c.schedules.retain(|s| s.id != id);
        config::save(&self.home, &c)?;
        let cli = format!("axp schedule remove {id}");
        let _ = self
            .schedule_note(
                ActivityStatus::Info,
                "schedule remove",
                format!("{id} · tarefa {} removida", schedule::task_name(id)),
                &cli,
            )
            .await;
        Ok(cli)
    }

    /// Roda a ação do agendamento e grava a execução. Falha da ação vira `ok: false`
    /// (com a mensagem); só erros do próprio agendamento (id inexistente) viram `Err`.
    pub async fn run_schedule(&self, id: &str, origin: RunOrigin) -> Result<ScheduleRunDone> {
        let c = config::load(&self.home)?;
        let s = c
            .schedules
            .iter()
            .find(|s| s.id == id)
            .cloned()
            .ok_or_else(|| Error::ScheduleNotFound(id.to_string()))?;
        let started_at = now();
        let t = Instant::now();
        let result: Result<(bool, String)> = match &s.action {
            ScheduleAction::Backup { job } => self
                .run_job(job, false, None)
                .await
                .map(|d| (true, d.message)),
            ScheduleAction::Check { repo } => {
                self.check_repo(repo, None).await.map(|d| (d.ok, d.message))
            }
            ScheduleAction::RestoreTest { repo } => self
                .restore_test(repo, None)
                .await
                .map(|d| (d.ok, d.message)),
            ScheduleAction::Copy { remote, source, to } => self
                .copy_to_remote(source, remote, to.as_deref(), false)
                .await
                .map(|d| {
                    let mut m = format!(
                        "{} arquivos · {} → {}",
                        d.outcome.files,
                        human(d.outcome.bytes),
                        d.dest
                    );
                    if d.outcome.cap_reached {
                        m.push_str(" · parou no teto de 24 h");
                    }
                    (true, m)
                }),
        };
        let (ok, message) = result.unwrap_or_else(|e| (false, e.to_string()));
        let seconds = t.elapsed().as_secs();
        let finished_at = now();
        let cli = match origin {
            RunOrigin::Agendador => format!("axp schedule exec {id}"),
            RunOrigin::Manual => format!("axp schedule run {id}"),
        };

        let run = ScheduleRun {
            id: 0,
            schedule: id.to_string(),
            started_at: started_at.clone(),
            finished_at,
            seconds,
            origin: origin.as_str().to_string(),
            ok,
            message: message.clone(),
        };
        let mut warning = async {
            let store = ActivityStore::open(&self.home).await?;
            let r = store.record_schedule_run(&run).await;
            store.close().await;
            r
        }
        .await
        .err()
        .map(|e| format!("execução concluída, mas o registro falhou: {e}"));

        // Último resultado no config (relê: a ação pode ter gravado o config).
        let last = ScheduleLastRun {
            at: started_at.clone(),
            ok,
            message: message.clone(),
            seconds,
            origin: origin.clone(),
        };
        let saved = config::load(&self.home).and_then(|mut c| {
            if let Some(x) = c.schedules.iter_mut().find(|x| x.id == id) {
                x.last_run = Some(last);
            }
            config::save(&self.home, &c)
        });
        if let Err(e) = saved {
            warning.get_or_insert(format!("não gravou o último resultado: {e}"));
        }
        let w = self
            .schedule_note(
                if ok {
                    ActivityStatus::Ok
                } else {
                    ActivityStatus::Error
                },
                if origin == RunOrigin::Agendador {
                    "schedule exec"
                } else {
                    "schedule run"
                },
                format!("{id} · {} · {message}", s.action.label()),
                &cli,
            )
            .await;
        Ok(ScheduleRunDone {
            schedule: id.to_string(),
            ok,
            message,
            seconds,
            origin,
            started_at,
            cli,
            warning: warning.or(w),
        })
    }

    pub async fn schedule_runs(&self, id: Option<&str>, limit: u32) -> Result<Vec<ScheduleRun>> {
        if !self.home.db_path().exists() {
            return Ok(Vec::new());
        }
        let store = ActivityStore::open(&self.home).await?;
        let r = store.schedule_runs(id, limit).await;
        store.close().await;
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backup::{JobFormat, JobSource, NewJob};
    use crate::schedule::Weekday;
    use crate::service_backup::tests::{SENHA, new_repo, setup};
    use crate::testutil::temp_dir;

    async fn with_job(d: &std::path::Path) -> Workspace {
        let (ws, _dest) = setup(d).await;
        ws.add_repo(new_repo("r1", true, SENHA)).await.unwrap();
        ws.add_job(NewJob {
            id: None,
            source: JobSource::Project {
                project: "demo".into(),
            },
            format: JobFormat::Restic,
            repo: Some("r1".into()),
            zip_remote: None,
            zip_path: None,
            excludes: None,
        })
        .await
        .unwrap();
        ws.with_axp_path(PathBuf::from(r"X:\Apps\AxChemy\axp.exe"))
    }

    #[tokio::test]
    async fn cria_muda_desliga_e_remove_so_na_pasta_de_teste() {
        let d = temp_dir();
        let ws = with_job(d.path()).await;
        let sched = ws.scheduler();
        assert!(
            matches!(sched, Scheduler::Folder(_)),
            "teste nunca usa o Windows"
        );

        // O que a ação usa precisa existir.
        let e = ws
            .add_schedule(NewSchedule {
                id: None,
                action: ScheduleAction::Backup {
                    job: "nao-existe".into(),
                },
                trigger: Trigger::Daily {
                    time: "03:00".into(),
                },
                run_if_missed: None,
                ac_only: None,
                network_only: None,
            })
            .await
            .unwrap_err();
        assert_eq!(e.code(), "job_not_found");

        let n = NewSchedule {
            id: None,
            action: ScheduleAction::Backup {
                job: "proj-demo".into(),
            },
            trigger: Trigger::Daily {
                time: "3:00".into(),
            },
            run_if_missed: None,
            ac_only: Some(true),
            network_only: None,
        };
        let done = ws.add_schedule(n.clone()).await.unwrap();
        let v = &done.schedule;
        assert_eq!(v.schedule.id, "bk-proj-demo");
        assert_eq!(v.task, r"\AxChemy\bk-proj-demo");
        assert_eq!(
            v.schedule.trigger,
            Trigger::Daily {
                time: "03:00".into()
            }
        );
        assert!(v.registered && v.schedule.enabled && v.next_run.is_some());
        assert_eq!(
            done.cli,
            "axp schedule add --backup proj-demo --daily 03:00 --ac-only true"
        );
        let xml = sched.read_folder_xml("bk-proj-demo").unwrap();
        assert!(xml.contains(r"<Command>X:\Apps\AxChemy\axp.exe</Command>"));
        assert!(xml.contains("schedule exec bk-proj-demo</Arguments>"));
        assert!(xml.contains("<DisallowStartIfOnBatteries>true</DisallowStartIfOnBatteries>"));
        assert!(
            xml.contains("--home "),
            "pasta de dados fora do padrão vai na tarefa"
        );

        let e = ws.add_schedule(n).await.unwrap_err();
        assert_eq!(e.code(), "duplicate_schedule");

        // Trabalho e repositório em uso não saem.
        assert_eq!(
            ws.remove_job("proj-demo").await.unwrap_err().code(),
            "used_by_schedule"
        );

        let set = ws
            .set_schedule(ScheduleUpdate {
                id: "bk-proj-demo".into(),
                trigger: Some(Trigger::Weekly {
                    days: vec![Weekday::Fri, Weekday::Mon],
                    time: "22:30".into(),
                }),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(
            set.cli,
            "axp schedule set bk-proj-demo --weekly mon,fri --at 22:30"
        );
        let xml = sched.read_folder_xml("bk-proj-demo").unwrap();
        assert!(xml.contains("<DaysOfWeek><Monday /><Friday /></DaysOfWeek>"));

        let off = ws.enable_schedule("bk-proj-demo", false).await.unwrap();
        assert!(off.schedule.next_run.is_none());
        assert_eq!(off.cli, "axp schedule disable bk-proj-demo");
        assert!(
            sched
                .read_folder_xml("bk-proj-demo")
                .unwrap()
                .contains("    <Enabled>false</Enabled>")
        );
        ws.enable_schedule("bk-proj-demo", true).await.unwrap();

        ws.remove_schedule("bk-proj-demo").await.unwrap();
        assert!(!sched.exists("bk-proj-demo").unwrap());
        assert!(ws.list_schedules().await.unwrap().is_empty());
        assert_eq!(
            ws.remove_schedule("bk-proj-demo").await.unwrap_err().code(),
            "schedule_not_found"
        );
        ws.remove_job("proj-demo").await.unwrap();
    }

    #[tokio::test]
    async fn executa_grava_execucoes_e_ultimo_resultado() {
        let d = temp_dir();
        let ws = with_job(d.path()).await;
        for (action, trigger) in [
            (
                ScheduleAction::Backup {
                    job: "proj-demo".into(),
                },
                Trigger::Daily {
                    time: "03:00".into(),
                },
            ),
            (
                ScheduleAction::Check { repo: "r1".into() },
                Trigger::Weekly {
                    days: vec![Weekday::Sun],
                    time: "04:00".into(),
                },
            ),
        ] {
            ws.add_schedule(NewSchedule {
                id: None,
                action,
                trigger,
                run_if_missed: None,
                ac_only: None,
                network_only: None,
            })
            .await
            .unwrap();
        }
        assert_eq!(
            ws.remove_repo("r1").await.unwrap_err().code(),
            "backup_repo_in_use"
        );

        let r = ws
            .run_schedule("bk-proj-demo", RunOrigin::Agendador)
            .await
            .unwrap();
        assert!(r.ok, "{}", r.message);
        assert!(r.message.starts_with("snapshot "), "{}", r.message);
        let r = ws
            .run_schedule("check-r1", RunOrigin::Manual)
            .await
            .unwrap();
        assert!(r.ok, "{}", r.message);

        // Ação que falha: grava "falhou" com a mensagem, sem Err.
        let mut c = config::load(ws.home()).unwrap();
        let p = c.projects.iter_mut().find(|p| p.id == "demo").unwrap();
        p.path = d.path().join("sumiu");
        config::save(ws.home(), &c).unwrap();
        let r = ws
            .run_schedule("bk-proj-demo", RunOrigin::Manual)
            .await
            .unwrap();
        assert!(!r.ok);
        assert!(!r.message.is_empty());

        let runs = ws.schedule_runs(None, 10).await.unwrap();
        assert_eq!(runs.len(), 3);
        assert!(!runs[0].ok && runs[0].origin == "manual");
        let only = ws.schedule_runs(Some("check-r1"), 10).await.unwrap();
        assert_eq!(only.len(), 1);
        assert!(only[0].ok);

        let list = ws.list_schedules().await.unwrap();
        let bk = list
            .iter()
            .find(|s| s.schedule.id == "bk-proj-demo")
            .unwrap();
        let last = bk.schedule.last_run.as_ref().unwrap();
        assert!(!last.ok);
        assert_eq!(last.origin, RunOrigin::Manual);

        let hist = ws.activity(50).await.unwrap();
        assert!(
            hist.iter()
                .any(|a| a.cli == "axp schedule exec bk-proj-demo")
        );
        assert!(hist.iter().any(|a| a.cli == "axp schedule run check-r1"));
        assert_eq!(
            ws.run_schedule("nao-existe", RunOrigin::Manual)
                .await
                .unwrap_err()
                .code(),
            "schedule_not_found"
        );
    }
}
