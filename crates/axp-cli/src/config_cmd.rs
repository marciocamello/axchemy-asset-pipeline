//! `axp config export|import` (spec 010, D-045): levar a configuração para outro PC.

use std::path::PathBuf;

use axp_core::Workspace;
use axp_core::portable::{ExportOptions, ImportOptions, ImportPreview, ItemState};
use clap::Subcommand;

use crate::backup_cmd::read_password;
use crate::print_json;

#[derive(Debug, Subcommand)]
pub enum ConfigCmd {
    /// Grava projetos, backends, remotes, repositórios, trabalhos, agendamentos e o histórico
    /// num arquivo .axpbackup
    Export {
        /// Arquivo de saída (.axpbackup)
        file: PathBuf,
        /// Não inclui o histórico (banco de atividades)
        #[arg(long)]
        no_history: bool,
        /// Inclui as senhas dos repositórios Restic e os remotes do rclone.conf, cifrados com
        /// a senha dada (pelo menos 8 caracteres). Guarde o arquivo em lugar seguro.
        #[arg(long)]
        with_secrets: bool,
        /// Senha do arquivo: primeira linha da entrada padrão
        #[arg(long, requires = "with_secrets", conflicts_with = "password_file")]
        password_stdin: bool,
        /// Senha do arquivo: primeira linha deste arquivo
        #[arg(long, requires = "with_secrets")]
        password_file: Option<PathBuf>,
    },
    /// Mostra o que entraria; com --apply, importa. Nada é apagado; antes de aplicar, o estado
    /// atual é exportado para <pasta de dados>\config-backups
    Import {
        file: PathBuf,
        /// Aplica (sem isso, só mostra a prévia)
        #[arg(long)]
        apply: bool,
        /// Troca os itens com o mesmo id e conteúdo diferente
        #[arg(long)]
        overwrite: bool,
        /// Não acrescenta o histórico do arquivo
        #[arg(long)]
        no_history: bool,
        /// Senha das senhas/remotes do arquivo: primeira linha da entrada padrão
        #[arg(long, conflicts_with = "password_file")]
        password_stdin: bool,
        /// Senha das senhas/remotes do arquivo: primeira linha deste arquivo
        #[arg(long)]
        password_file: Option<PathBuf>,
    },
}

fn state(s: ItemState) -> &'static str {
    match s {
        ItemState::New => "novo",
        ItemState::Same => "igual",
        ItemState::Different => "diferente",
        ItemState::Blocked => "não entra",
    }
}

fn action(a: &str) -> &'static str {
    match a {
        "add" => "acrescenta",
        "replace" => "troca",
        "skip" => "pula",
        _ => "mantém o daqui",
    }
}

fn section(s: &str) -> &'static str {
    match s {
        "projects" => "Projetos",
        "backends" => "Backends LFS",
        "remotes" => "Remotes",
        "repos" => "Repositórios",
        "jobs" => "Trabalhos",
        "schedules" => "Agendamentos",
        _ => "Outros",
    }
}

fn print_preview(p: &ImportPreview) {
    let m = &p.manifest;
    println!(
        "arquivo: {} (exportado em {}{}, app {})",
        p.file.display(),
        m.created_at,
        m.machine
            .as_deref()
            .map(|x| format!(" no {x}"))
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
            "histórico: {} atividades, {} envios, {} execuções (só entra o que falta)",
            h.activity, h.transfers, h.schedule_runs
        );
    }
    if let Some(s) = &p.secrets {
        println!(
            "senhas: {} repositórios · remotes do rclone: {}",
            s.restic.len(),
            if s.rclone.is_empty() {
                "nenhum".to_string()
            } else {
                s.rclone.join(", ")
            }
        );
    }
    for w in &p.warnings {
        println!("aviso: {w}");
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
                    "{} projetos, {} backends, {} remotes, {} repositórios, {} trabalhos, {} agendamentos{}{}",
                    c.projects,
                    c.backends,
                    c.remotes,
                    c.repos,
                    c.jobs,
                    c.schedules,
                    if e.manifest.has_history {
                        ", histórico"
                    } else {
                        ""
                    },
                    if e.manifest.has_secrets {
                        ", senhas (cifradas)"
                    } else {
                        ""
                    }
                );
                for w in &e.warnings {
                    println!("aviso: {w}");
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
                    println!("nada mudou; para importar, rode de novo com --apply");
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
                    "importado: {} novos, {} trocados, {} senhas, {} remotes do rclone",
                    i.added, i.replaced, i.passwords, i.rclone_remotes
                );
                if let Some(h) = i.history {
                    println!(
                        "histórico: +{} atividades, +{} envios, +{} execuções",
                        h.activity, h.transfers, h.schedule_runs
                    );
                }
                println!("estado anterior salvo em {}", i.safety_backup.display());
                for w in &i.warnings {
                    println!("aviso: {w}");
                }
            }
        }
    }
    Ok(())
}
