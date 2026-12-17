//! `axp schedule ...` (spec 006). Mesmas ações da tela Agendamentos.

use std::path::PathBuf;

use axp_core::Workspace;
use axp_core::schedule::{NewSchedule, RunOrigin, ScheduleAction, Trigger, Weekday};
use axp_core::service_schedule::{ScheduleRunDone, ScheduleUpdate, ScheduleView};
use clap::{Args, Subcommand};

use crate::print_json;

#[derive(Debug, Subcommand)]
pub enum ScheduleCmd {
    /// Onde as tarefas ficam e qual axp.exe elas chamam
    Info,
    /// Caminho do axp.exe que as tarefas chamam (igual a `axp settings set --axp`)
    Config {
        /// Caminho completo do axp.exe, ou auto para detectar
        #[arg(long, value_name = "CAMINHO")]
        axp: String,
    },
    /// Lista os agendamentos com a próxima execução e o último resultado
    List,
    Show {
        id: String,
    },
    /// Cria um agendamento e a tarefa \AxChemy\<id>
    Add(AddArgs),
    /// Muda horário ou opções
    Set {
        id: String,
        #[command(flatten)]
        when: When,
        #[command(flatten)]
        opts: Opts,
    },
    /// Liga o agendamento (a tarefa volta a rodar)
    Enable {
        id: String,
    },
    /// Desliga o agendamento (a tarefa fica registrada, desligada)
    Disable {
        id: String,
    },
    /// Tira o agendamento e a tarefa \AxChemy\<id>; o histórico fica
    Remove {
        id: String,
    },
    /// Executa agora
    Run {
        id: String,
    },
    /// Executado pela tarefa do Agendador (grava como "agendador")
    #[command(hide = true)]
    Exec {
        id: String,
    },
    /// Execuções recentes
    Runs {
        id: Option<String>,
        #[arg(long, default_value_t = 20)]
        limit: u32,
    },
}

#[derive(Debug, Args)]
pub struct When {
    /// Todo dia neste horário (HH:MM)
    #[arg(long, value_name = "HH:MM", conflicts_with = "weekly")]
    daily: Option<String>,
    /// Dias da semana: mon,tue,... ou seg,ter,...
    #[arg(long, value_name = "DIAS", requires = "at")]
    weekly: Option<String>,
    /// Horário do agendamento semanal (HH:MM)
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
    /// Roda assim que possível se o horário passou com o PC desligado (padrão: true)
    #[arg(long, value_name = "true|false")]
    run_if_missed: Option<bool>,
    /// Só na tomada (padrão: false)
    #[arg(long, value_name = "true|false")]
    ac_only: Option<bool>,
    /// Só com rede (padrão: true)
    #[arg(long, value_name = "true|false")]
    network_only: Option<bool>,
}

#[derive(Debug, Args)]
pub struct AddArgs {
    /// Roda um trabalho de backup
    #[arg(long, value_name = "TRABALHO", group = "action")]
    backup: Option<String>,
    /// Verifica um repositório (restic check)
    #[arg(long, value_name = "REPO", group = "action")]
    check: Option<String>,
    /// Teste de restauração de um repositório
    #[arg(long, value_name = "REPO", group = "action")]
    restore_test: Option<String>,
    /// Copia esta pasta para um remote (com --remote)
    #[arg(long, value_name = "PASTA", group = "action", requires = "remote")]
    copy: Option<PathBuf>,
    #[arg(long)]
    remote: Option<String>,
    /// Subpasta no remote (cópia)
    #[arg(long)]
    to: Option<String>,
    /// Id (padrão: bk-<trabalho>, check-<repo>, rt-<repo>, copy-<remote>)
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
    println!("ação:      {}  ({})", v.action_label, v.action_cli);
    println!(
        "quando:    {}{}",
        v.trigger_label,
        if s.enabled { "" } else { " · DESLIGADO" }
    );
    let mut opts = Vec::new();
    if s.run_if_missed {
        opts.push("executa se perdido");
    }
    if s.ac_only {
        opts.push("só na tomada");
    }
    if s.network_only {
        opts.push("só com rede");
    }
    println!(
        "opções:    {}",
        if opts.is_empty() {
            "—".into()
        } else {
            opts.join(", ")
        }
    );
    println!(
        "próxima:   {}",
        v.next_run.as_deref().unwrap_or("—").replace('T', " ")
    );
    match &s.last_run {
        Some(r) => println!(
            "última:    {} · {} · {} ({} s, {})",
            if r.ok { "ok" } else { "falhou" },
            r.at,
            r.message,
            r.seconds,
            r.origin.as_str()
        ),
        None => println!("última:    nunca rodou"),
    }
    println!(
        "tarefa:    {}",
        if v.registered {
            "registrada"
        } else {
            "NÃO registrada (rode `axp schedule set` para gravar de novo)"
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
            if ok { "ok" } else { "falhou" },
            done.message,
            done.seconds
        );
        if let Some(w) = &done.warning {
            eprintln!("aviso: {w}");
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
                    "agendador: {} ({})",
                    info.scheduler.label, info.scheduler.location
                );
                println!(
                    "axp:       {}{}",
                    info.axp.display(),
                    if info.axp_found {
                        ""
                    } else {
                        " (não encontrado)"
                    }
                );
                println!("agendamentos: {} ({} ligados)", info.total, info.enabled);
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
                println!("Nenhum agendamento. Crie com `axp schedule add`.");
            } else {
                for v in list {
                    let last = v
                        .schedule
                        .last_run
                        .as_ref()
                        .map(|r| if r.ok { "ok" } else { "falhou" })
                        .unwrap_or("nunca rodou");
                    println!(
                        "{:<20} {:<36} {:<26} próxima {:<17} {last}",
                        v.schedule.id,
                        v.action_label,
                        v.trigger_label,
                        v.next_run
                            .as_deref()
                            .unwrap_or("desligado")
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
                        "informe uma ação: --backup, --check, --restore-test ou --copy",
                    ));
                }
            };
            let trigger = a
                .when
                .trigger()?
                .ok_or_else(|| bad("informe --daily HH:MM ou --weekly dias --at HH:MM"))?;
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
                    "Agendamento '{}' criado: {} · {}",
                    done.schedule.schedule.id,
                    done.schedule.action_label,
                    done.schedule.trigger_label
                );
                println!("tarefa:  {}", done.schedule.task);
                println!(
                    "próxima: {}",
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
                println!("Agendamento '{id}' ligado.");
            }
        }
        ScheduleCmd::Disable { id } => {
            let done = ws.enable_schedule(&id, false).await?;
            if json {
                print_json(&done);
            } else {
                println!("Agendamento '{id}' desligado (a tarefa fica registrada, desligada).");
            }
        }
        ScheduleCmd::Remove { id } => {
            let cli = ws.remove_schedule(&id).await?;
            if json {
                print_json(&serde_json::json!({ "id": id, "cli": cli }));
            } else {
                println!(
                    "Agendamento '{id}' e tarefa \\AxChemy\\{id} removidos. O histórico fica."
                );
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
                println!("Nenhuma execução registrada.");
            } else {
                for r in runs {
                    println!(
                        "{}  {:<20} {:<9} {:<6} {:>4} s  {}",
                        r.started_at,
                        r.schedule,
                        r.origin,
                        if r.ok { "ok" } else { "falhou" },
                        r.seconds,
                        r.message
                    );
                }
            }
        }
    }
    Ok(())
}
