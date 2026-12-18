//! `axp settings ...` e `axp home set` (spec 007, D-033 e D-034).

use axp_core::Workspace;
use axp_core::settings::{SettingsUpdate, SettingsView};
use clap::Subcommand;

use crate::print_json;

#[derive(Debug, Subcommand)]
pub enum SettingsCmd {
    /// Shows the data folder, password vault, scheduler and the tasks' axp.exe
    Show,
    /// Changes the settings (auto = back to automatic)
    Set {
        /// Where the passwords are kept: windows (Credential Manager), file (secrets.json in the
        /// data folder) or auto
        #[arg(long, value_name = "MODO")]
        secrets: Option<String>,
        /// Scheduler: windows (Task Scheduler), folder (files only, for tests) or auto
        #[arg(long, value_name = "MODO")]
        scheduler: Option<String>,
        /// Full path of the axp.exe the tasks call, or auto
        #[arg(long, value_name = "PATH")]
        axp: Option<String>,
        /// Debug mode for the logs (full command output and GIT_TRACE): on or off
        #[arg(long, value_name = "on|off", value_parser = ["on", "off"])]
        debug: Option<String>,
        /// App theme: dark, light or system (follows Windows)
        #[arg(long, value_name = "TEMA", value_parser = ["dark", "light", "system"])]
        theme: Option<String>,
        /// App language: pt-BR or en
        #[arg(long, value_name = "IDIOMA", value_parser = ["pt-BR", "en"])]
        language: Option<String>,
    },
}

fn mode<T: serde::Serialize>(v: &T) -> String {
    serde_json::to_value(v)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

pub fn print_settings(v: &SettingsView, json: bool) {
    if json {
        print_json(v);
        return;
    }
    let auto = |c: bool| if c { "" } else { " (automatic)" };
    println!(
        "data folder: {} ({}{})",
        v.home.root.display(),
        v.home.source.as_str(),
        if v.dev { ", desenvolvimento" } else { "" }
    );
    println!(
        "passwords:      {}{} · {}",
        mode(&v.secrets.effective),
        auto(v.secrets.configured.is_some()),
        v.secrets.label
    );
    println!(
        "scheduler:      {}{} · {}",
        mode(&v.scheduler.effective),
        auto(v.scheduler.configured.is_some()),
        v.scheduler.label
    );
    println!(
        "axp.exe:        {}{}{}",
        v.axp.effective.display(),
        auto(v.axp.configured.is_some()),
        if v.axp.found { "" } else { " (not found)" }
    );
    println!(
        "debug:          {} · logs at {}",
        if v.debug { "on" } else { "off" },
        v.logs_dir.display()
    );
    println!(
        "appearance:     theme {} · language {}",
        mode(&v.theme),
        mode(&v.language)
    );
}

pub fn run(ws: &Workspace, cmd: SettingsCmd, json: bool) -> axp_core::Result<()> {
    match cmd {
        SettingsCmd::Show => print_settings(&ws.settings(), json),
        SettingsCmd::Set {
            secrets,
            scheduler,
            axp,
            debug,
            theme,
            language,
        } => {
            let v = ws.set_settings(SettingsUpdate {
                secrets,
                scheduler,
                axp_path: axp,
                debug: debug.map(|d| d == "on"),
                theme,
                language,
            })?;
            print_settings(&v, json);
        }
    }
    Ok(())
}
