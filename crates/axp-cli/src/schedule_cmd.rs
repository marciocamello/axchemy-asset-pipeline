//! `axp schedule ...` (spec 006). Mesmas ações da tela Agendamentos.

use std::path::PathBuf;

use axp_core::Workspace;
use axp_core::schedule::{NewSchedule, RunOrigin, ScheduleAction, Trigger, Weekday};
use axp_core::service_schedule::{ScheduleRunDone, ScheduleUpdate, ScheduleView};
use clap::{Args, Subcommand};

use crate::print_json;

#[derive(Debug, Subcommand)]
pub enum ScheduleCmd {
    /// Where the tasks live and which axp.exe they call
    Info,
    /// Path of the axp.exe the tasks call (same as `axp settings set --axp`)
    Config {
        /// Full path of axp.exe, or auto to detect it
        #[arg(long, value_name = "PATH")]
        axp: String,
    },
    /// Lists the schedules with the next run and the last result
    List,
    Show {
        id: String,
    },
    /// Creates a schedule and the \AxChemy\<id> task
    Add(AddArgs),
    /// Changes the time or options
    Set {
        id: String,
        #[command(flatten)]
        when: When,
        #[command(flatten)]
        opts: Opts,
    },
    /// Enables the schedule (the task runs again)
    Enable {
        id: String,
    },
    /// Disables the schedule (the task stays registered, disabled)
    Disable {
        id: String,
    },
    /// Removes the schedule and the \AxChemy\<id> task; the history stays
    Remove {
        id: String,
    },
    /// Runs now
    Run {
        id: String,
    },
    /// Run by the Task Scheduler task (recorded as "agendador")
    #[command(hide = true)]
    Exec {
        id: String,
    },
    /// Recent runs
    Runs {
        id: Option<String>,
        #[arg(long, default_value_t = 20)]
        limit: u32,
    },
}

#[derive(Debug, Args)]
pub struct When {
    /// Every day at this time (HH:MM)
    #[arg(long, value_name = "HH:MM", conflicts_with = "weekly")]
    daily: Option<String>,
    /// Days of the week: mon,tue,... (or seg,ter,...)
    #[arg(long, value_name = "DAYS", requires = "at")]
    weekly: Option<String>,
    /// Time of the weekly schedule (HH:MM)
    #[arg(long, value_name = "HH:MM")]
    at: Option<String>,
}

impl When {
    fn trigger(&self) -> axp_core::Result<Option<Trigger>> {
        if let Some(t) = &self.daily {
            return Ok(Some(Trigger::Daily { time: t.clone() }));
        }
        if let Some(days) = &self.weekly {
            let days = days
                .split(',')
                .filter(|d| !d.trim().is_empty())
                .map(Weekday::parse)
                .collect::<axp_core::Result<Vec<_>>>()?;
            return Ok(Some(Trigger::Weekly {
                days,
                time: self.at.clone().unwrap_or_default(),
            }));
        }
        Ok(None)
    }
}

#[derive(Debug, Args)]
pub struct Opts {
    /// Runs as soon as possible if the time passed with the PC off (default: true)
    #[arg(long, value_name = "true|false")]
    run_if_missed: Option<bool>,
    /// Only on AC power (default: false)
    #[arg(long, value_name = "true|false")]
    ac_only: Option<bool>,
    /// Only with network (default: true)
    #[arg(long, value_name = "true|false")]
    network_only: Option<bool>,
}

#[derive(Debug, Args)]
pub struct AddArgs {
    /// Runs a backup job
    #[arg(long, value_name = "JOB", group = "action")]
    backup: Option<String>,
    /// Checks a repository (restic check)
    #[arg(long, value_name = "REPO", group = "action")]
    check: Option<String>,
    /// Restore test of a repository
    #[arg(long, value_name = "REPO", group = "action")]
    restore_test: Option<String>,
    /// Copies this folder to a remote (with --remote)
    #[arg(long, value_name = "FOLDER", group = "action", requires = "remote")]
    copy: Option<PathBuf>,
    #[arg(long)]
    remote: Option<String>,
    /// Subfolder on the remote (copy)
    #[arg(long)]
    to: Option<String>,
    /// Id (default: bk-<job>, check-<repo>, rt-<repo>, copy-<remote>)
    #[arg(long)]
    id: Option<String>,
    #[command(flatten)]
    when: When,
    #[command(flatten)]
    opts: Opts,
}

fn bad(msg: &str) -> axp_core::Error {
    axp_core::Error::InvalidSchedule(msg.into())
}

fn print_view(v: &ScheduleView) {
    let s = &v.schedule;
    println!("{}  {}", s.id, v.task);
    println!("action:    {}  ({})", v.action_label, v.action_cli);
    println!(
        "quando:    {}{}",
        v.trigger_label,
        if s.enabled { "" } else { " · DISABLED" }
    );
    let mut opts = Vec::new();
    if s.run_if_missed {
        opts.push("executa se perdido");
    }
    if s.ac_only {
        opts.push("only on AC power");
    }
    if s.network_only {
        opts.push("only with network");
    }
    println!(
        "options:   {}",
        if opts.is_empty() {
            "—".into()
        } else {
            opts.join(", ")
        }
    );
    println!(
        "next:      {}",
        v.next_run.as_deref().unwrap_or("—").replace('T', " ")
    );
    match &s.last_run {
        Some(r) => println!(
            "last:      {} · {} · {} ({} s, {})",
            if r.ok { "ok" } else { "failed" },
            r.at,
            r.message,
            r.seconds,
            r.origin.as_str()
        ),
        None => println!("last:      never ran"),
    }
    println!(
        "task:      {}",
        if v.registered {
            "registrada"
        } else {
            "NOT registered (run `axp schedule set` to write it again)"
        }
    );
    println!("executa:   {}", v.command);
}

fn finish_run(done: ScheduleRunDone, json: bool) {
    let ok = done.ok;
    if json {
        print_json(&done);
    } else {
        println!(
            "{}: {} ({} s)",
            if ok { "ok" } else { "failed" },
            done.message,
            done.seconds
        );
        if let Some(w) = &done.warning {
            eprintln!("warning: {w}");
        }
    }
    if !ok {
        // A ação falhou: código de saída diferente de zero (o Agendador mostra "último resultado").
        std::process::exit(2);
    }
}

pub async fn run(ws: &Workspace, cmd: ScheduleCmd, json: bool) -> axp_core::Result<()> {
    match cmd {
        ScheduleCmd::Info => {
            let info = ws.schedule_info()?;
            if json {
                print_json(&info);
            } else {
                println!(
                    "scheduler: {} ({})",
                    info.scheduler.label, info.scheduler.location
                );
                println!(
                    "axp:       {}{}",
                    info.axp.display(),
                    if info.axp_found { "" } else { " (not found)" }
                );
                println!("schedules: {} ({} enabled)", info.total, info.enabled);
            }
        }
        ScheduleCmd::Config { axp } => {
            let v = ws.set_settings(axp_core::settings::SettingsUpdate {
                axp_path: Some(axp),
                ..Default::default()
            })?;
            crate::settings_cmd::print_settings(&v, json);
        }
        ScheduleCmd::List => {
            let list = ws.list_schedules().await?;
            if json {
                print_json(&list);
            } else if list.is_empty() {
                println!("No schedules. Create one with `axp schedule add`.");
            } else {
                for v in list {
                    let last = v
                        .schedule
                        .last_run
                        .as_ref()
                        .map(|r| if r.ok { "ok" } else { "failed" })
                        .unwrap_or("nunca rodou");
                    println!(
                        "{:<20} {:<36} {:<26} next {:<17} {last}",
                        v.schedule.id,
                        v.action_label,
                        v.trigger_label,
                        v.next_run
                            .as_deref()
                            .unwrap_or("disabled")
                            .replace('T', " ")
                    );
                }
            }
        }
        ScheduleCmd::Show { id } => {
            let v = ws.get_schedule(&id).await?;
            if json {
                print_json(&v);
            } else {
                print_view(&v);
            }
        }
        ScheduleCmd::Add(a) => {
            let action = match (a.backup, a.check, a.restore_test, a.copy) {
                (Some(job), None, None, None) => ScheduleAction::Backup { job },
                (None, Some(repo), None, None) => ScheduleAction::Check { repo },
                (None, None, Some(repo), None) => ScheduleAction::RestoreTest { repo },
                (None, None, None, Some(source)) => ScheduleAction::Copy {
                    remote: a.remote.unwrap_or_default(),
                    source: std::path::absolute(&source).unwrap_or(source),
                    to: a.to,
                },
                _ => {
                    return Err(bad(
                        "enter an action: --backup, --check, --restore-test or --copy",
                    ));
                }
            };
            let trigger = a
                .when
                .trigger()?
                .ok_or_else(|| bad("enter --daily HH:MM or --weekly days --at HH:MM"))?;
            let done = ws
                .add_schedule(NewSchedule {
                    id: a.id,
                    action,
                    trigger,
                    run_if_missed: a.opts.run_if_missed,
                    ac_only: a.opts.ac_only,
                    network_only: a.opts.network_only,
                })
                .await?;
            if json {
                print_json(&done);
            } else {
                println!(
                    "Schedule '{}' created: {} · {}",
                    done.schedule.schedule.id,
                    done.schedule.action_label,
                    done.schedule.trigger_label
                );
                println!("task:    {}", done.schedule.task);
                println!(
                    "next:    {}",
                    done.schedule
                        .next_run
                        .as_deref()
                        .unwrap_or("—")
                        .replace('T', " ")
                );
            }
        }
        ScheduleCmd::Set { id, when, opts } => {
            let done = ws
                .set_schedule(ScheduleUpdate {
                    id,
                    trigger: when.trigger()?,
                    run_if_missed: opts.run_if_missed,
                    ac_only: opts.ac_only,
                    network_only: opts.network_only,
                    enabled: None,
                })
                .await?;
            if json {
                print_json(&done);
            } else {
                print_view(&done.schedule);
            }
        }
        ScheduleCmd::Enable { id } => {
            let done = ws.enable_schedule(&id, true).await?;
            if json {
                print_json(&done);
            } else {
                println!("Schedule '{id}' enabled.");
            }
        }
        ScheduleCmd::Disable { id } => {
            let done = ws.enable_schedule(&id, false).await?;
            if json {
                print_json(&done);
            } else {
                println!("Schedule '{id}' disabled (the task stays registered, disabled).");
            }
        }
        ScheduleCmd::Remove { id } => {
            let cli = ws.remove_schedule(&id).await?;
            if json {
                print_json(&serde_json::json!({ "id": id, "cli": cli }));
            } else {
                println!("Schedule '{id}' and task \\AxChemy\\{id} removed. The history stays.");
            }
        }
        ScheduleCmd::Run { id } => finish_run(ws.run_schedule(&id, RunOrigin::Manual).await?, json),
        ScheduleCmd::Exec { id } => {
            finish_run(ws.run_schedule(&id, RunOrigin::Agendador).await?, json)
        }
        ScheduleCmd::Runs { id, limit } => {
            let runs = ws.schedule_runs(id.as_deref(), limit).await?;
            if json {
                print_json(&runs);
            } else if runs.is_empty() {
                println!("No runs recorded.");
            } else {
                for r in runs {
                    println!(
                        "{}  {:<20} {:<9} {:<6} {:>4} s  {}",
                        r.started_at,
                        r.schedule,
                        r.origin,
                        if r.ok { "ok" } else { "failed" },
                        r.seconds,
                        r.message
                    );
                }
            }
        }
    }
    Ok(())
}
