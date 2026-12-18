//! `axp config export|import` (spec 010, D-045): levar a configuração para outro PC.

use std::path::PathBuf;

use axp_core::Workspace;
use axp_core::portable::{ExportOptions, ImportOptions, ImportPreview, ItemState};
use clap::Subcommand;

use crate::backup_cmd::read_password;
use crate::print_json;

#[derive(Debug, Subcommand)]
pub enum ConfigCmd {
    /// Saves projects, backends, remotes, repositories, jobs, schedules and the history
    /// to an .axpbackup file
    Export {
        /// Output file (.axpbackup)
        file: PathBuf,
        /// Leaves out the history (activity database)
        #[arg(long)]
        no_history: bool,
        /// Includes the Restic repository passwords and the rclone.conf remotes, encrypted with
        /// the given password (at least 8 characters). Keep the file in a safe place.
        #[arg(long)]
        with_secrets: bool,
        /// File password: first line of standard input
        #[arg(long, requires = "with_secrets", conflicts_with = "password_file")]
        password_stdin: bool,
        /// File password: first line of this file
        #[arg(long, requires = "with_secrets")]
        password_file: Option<PathBuf>,
    },
    /// Shows what would come in; with --apply, imports it. Nothing is deleted; before applying, the
    /// current state is exported to <data folder>\config-backups
    Import {
        file: PathBuf,
        /// Applies (without it, only shows the preview)
        #[arg(long)]
        apply: bool,
        /// Replaces the items with the same id and different content
        #[arg(long)]
        overwrite: bool,
        /// Does not add the history from the file
        #[arg(long)]
        no_history: bool,
        /// Password for the file's passwords/remotes: first line of standard input
        #[arg(long, conflicts_with = "password_file")]
        password_stdin: bool,
        /// Password for the file's passwords/remotes: first line of this file
        #[arg(long)]
        password_file: Option<PathBuf>,
    },
}

fn state(s: ItemState) -> &'static str {
    match s {
        ItemState::New => "new",
        ItemState::Same => "same",
        ItemState::Different => "diferente",
        ItemState::Blocked => "not imported",
    }
}

fn action(a: &str) -> &'static str {
    match a {
        "add" => "acrescenta",
        "replace" => "troca",
        "skip" => "pula",
        _ => "keeps the one here",
    }
}

fn section(s: &str) -> &'static str {
    match s {
        "projects" => "Projetos",
        "backends" => "Backends LFS",
        "remotes" => "Remotes",
        "repos" => "Repositories",
        "jobs" => "Jobs",
        "schedules" => "Schedules",
        _ => "Outros",
    }
}

fn print_preview(p: &ImportPreview) {
    let m = &p.manifest;
    println!(
        "file: {} (exported on {}{}, app {})",
        p.file.display(),
        m.created_at,
        m.machine
            .as_deref()
            .map(|x| format!(" on {x}"))
            .unwrap_or_default(),
        m.app_version
    );
    for s in &p.sections {
        if s.items.is_empty() {
            continue;
        }
        println!("{}:", section(s.section));
        for it in &s.items {
            println!(
                "  {:<24} {:<10} → {}{}",
                it.id,
                state(it.state),
                action(it.action),
                it.note
                    .as_deref()
                    .map(|n| format!(" ({n})"))
                    .unwrap_or_default()
            );
        }
    }
    if let Some(h) = p.history {
        println!(
            "history: {} activities, {} uploads, {} runs (only what is missing comes in)",
            h.activity, h.transfers, h.schedule_runs
        );
    }
    if let Some(s) = &p.secrets {
        println!(
            "passwords: {} repositories · rclone remotes: {}",
            s.restic.len(),
            if s.rclone.is_empty() {
                "none".to_string()
            } else {
                s.rclone.join(", ")
            }
        );
    }
    for w in &p.warnings {
        println!("warning: {w}");
    }
}

pub async fn run(ws: &Workspace, cmd: ConfigCmd, json: bool) -> axp_core::Result<()> {
    match cmd {
        ConfigCmd::Export {
            file,
            no_history,
            with_secrets,
            password_stdin,
            password_file,
        } => {
            let secrets_password = if with_secrets {
                Some(read_password(password_stdin, password_file)?)
            } else {
                None
            };
            let e = ws
                .config_export(
                    &file,
                    ExportOptions {
                        history: !no_history,
                        secrets_password,
                        machine: std::env::var("COMPUTERNAME").ok(),
                    },
                )
                .await?;
            if json {
                print_json(&e);
            } else {
                let c = &e.manifest.counts;
                println!("exportado: {} ({} bytes)", e.file.display(), e.bytes);
                println!(
                    "{} projects, {} backends, {} remotes, {} repositories, {} jobs, {} schedules{}{}",
                    c.projects,
                    c.backends,
                    c.remotes,
                    c.repos,
                    c.jobs,
                    c.schedules,
                    if e.manifest.has_history {
                        ", history"
                    } else {
                        ""
                    },
                    if e.manifest.has_secrets {
                        ", passwords (encrypted)"
                    } else {
                        ""
                    }
                );
                for w in &e.warnings {
                    println!("warning: {w}");
                }
            }
        }
        ConfigCmd::Import {
            file,
            apply,
            overwrite,
            no_history,
            password_stdin,
            password_file,
        } => {
            let password = if password_stdin || password_file.is_some() {
                Some(read_password(password_stdin, password_file)?)
            } else {
                None
            };
            if !apply {
                let p = ws
                    .config_inspect(&file, overwrite, password.as_deref())
                    .await?;
                if json {
                    print_json(&p);
                } else {
                    print_preview(&p);
                    println!("nothing changed; to import, run again with --apply");
                }
                return Ok(());
            }
            let i = ws
                .config_import(
                    &file,
                    ImportOptions {
                        overwrite,
                        history: !no_history,
                        password,
                    },
                )
                .await?;
            if json {
                print_json(&i);
            } else {
                print_preview(&i.preview);
                println!(
                    "imported: {} new, {} replaced, {} passwords, {} rclone remotes",
                    i.added, i.replaced, i.passwords, i.rclone_remotes
                );
                if let Some(h) = i.history {
                    println!(
                        "history: +{} activities, +{} uploads, +{} runs",
                        h.activity, h.transfers, h.schedule_runs
                    );
                }
                println!("previous state saved at {}", i.safety_backup.display());
                for w in &i.warnings {
                    println!("warning: {w}");
                }
            }
        }
    }
    Ok(())
}
