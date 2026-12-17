//! `axp settings ...` e `axp home set` (spec 007, D-033 e D-034).

use axp_core::Workspace;
use axp_core::settings::{SettingsUpdate, SettingsView};
use clap::Subcommand;

use crate::print_json;

#[derive(Debug, Subcommand)]
pub enum SettingsCmd {
    /// Mostra pasta de dados, cofre das senhas, agendador e axp.exe das tarefas
    Show,
    /// Muda os ajustes (auto = volta ao automático)
    Set {
        /// Onde ficam as senhas: windows (Gerenciador de Credenciais), file (secrets.json na
        /// pasta de dados) ou auto
        #[arg(long, value_name = "MODO")]
        secrets: Option<String>,
        /// Agendador: windows (Agendador de Tarefas), folder (só arquivos, para testes) ou auto
        #[arg(long, value_name = "MODO")]
        scheduler: Option<String>,
        /// Caminho completo do axp.exe que as tarefas chamam, ou auto
        #[arg(long, value_name = "CAMINHO")]
        axp: Option<String>,
        /// Modo de depuração dos logs (saída inteira dos comandos e GIT_TRACE): on ou off
        #[arg(long, value_name = "on|off", value_parser = ["on", "off"])]
        debug: Option<String>,
        /// Tema do app: dark, light ou system (segue o Windows)
        #[arg(long, value_name = "TEMA", value_parser = ["dark", "light", "system"])]
        theme: Option<String>,
        /// Idioma do app: pt-BR ou en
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
    let auto = |c: bool| if c { "" } else { " (automático)" };
    println!(
        "pasta de dados: {} ({}{})",
        v.home.root.display(),
        v.home.source.as_str(),
        if v.dev { ", desenvolvimento" } else { "" }
    );
    println!(
        "senhas:         {}{} · {}",
        mode(&v.secrets.effective),
        auto(v.secrets.configured.is_some()),
        v.secrets.label
    );
    println!(
        "agendador:      {}{} · {}",
        mode(&v.scheduler.effective),
        auto(v.scheduler.configured.is_some()),
        v.scheduler.label
    );
    println!(
        "axp.exe:        {}{}{}",
        v.axp.effective.display(),
        auto(v.axp.configured.is_some()),
        if v.axp.found {
            ""
        } else {
            " (não encontrado)"
        }
    );
    println!(
        "depuração:      {} · logs em {}",
        if v.debug { "ligada" } else { "desligada" },
        v.logs_dir.display()
    );
    println!(
        "aparência:      tema {} · idioma {}",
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
