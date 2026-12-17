//! `axp remote ...` (spec 004). Mesmas ações da tela Remotes.

use std::collections::BTreeMap;
use std::io::BufRead;
use std::path::PathBuf;

use axp_core::Workspace;
use axp_core::rclone::RemoteView;
use axp_core::remote::{NewRemote, TestStatus, TokenState};
use axp_core::service_remote::RemoteUpdate;
use clap::Subcommand;

use crate::{human_bytes, print_json};

#[derive(Debug, Subcommand)]
pub enum RemoteCmd {
    /// Versão do rclone e qual rclone.conf está em uso
    Info,
    /// Lista os remotes do rclone.conf (sem segredos)
    List,
    /// Mostra um remote (sem segredos)
    Show { name: String },
    /// Cadastra um remote: drive, sftp, s3 (AWS, R2, B2...) ou local (pasta)
    Add {
        name: String,
        /// drive, sftp, s3 ou local
        #[arg(long)]
        kind: String,
        /// Campo do rclone, repetível: --set host=sftp.example.com --set user=backup
        #[arg(long = "set", value_name = "CAMPO=VALOR")]
        set: Vec<String>,
        /// Lê o valor de um campo secreto da entrada padrão (fora do histórico do shell)
        #[arg(long = "secret-stdin", value_name = "CAMPO")]
        secret_stdin: Vec<String>,
        /// Pasta dentro do remote onde o app grava (ex.: AxChemyBackups)
        #[arg(long)]
        root: Option<String>,
        /// Client OAuth do Drive em modo Teste (token vale 7 dias)
        #[arg(long)]
        oauth_test_mode: bool,
    },
    /// Altera campos e limites; campo secreto em branco mantém o atual
    Set {
        name: String,
        #[arg(long = "set", value_name = "CAMPO=VALOR")]
        set: Vec<String>,
        #[arg(long = "secret-stdin", value_name = "CAMPO")]
        secret_stdin: Vec<String>,
        /// Pasta raiz ("" tira)
        #[arg(long)]
        root: Option<String>,
        /// Transferências paralelas (1–32)
        #[arg(long)]
        transfers: Option<u32>,
        /// Limite de banda no formato do rclone: off, 5M, "08:00,5M 23:00,off"
        #[arg(long)]
        bwlimit: Option<String>,
        /// Teto de upload em 24 h: 700G, off
        #[arg(long)]
        daily_cap: Option<String>,
        /// true/false
        #[arg(long)]
        oauth_test_mode: Option<bool>,
    },
    /// Tira do rclone.conf; nada é apagado no destino
    Remove { name: String },
    /// Testa a conexão listando a pasta raiz
    Test { name: String },
    /// Espaço, uploads nas últimas 24 h e estado do token
    Status { name: String },
    /// Abre o navegador para autorizar um Google Drive e grava o token
    Authorize { name: String },
    /// Copia uma pasta local para o remote (rclone copy; nunca apaga no destino)
    Copy {
        /// Pasta de origem
        src: PathBuf,
        /// Remote de destino
        name: String,
        /// Subpasta dentro da pasta raiz do remote
        #[arg(long)]
        to: Option<String>,
        /// Só simula
        #[arg(long)]
        dry_run: bool,
    },
}

fn parse_sets(
    set: Vec<String>,
    secret_stdin: Vec<String>,
) -> axp_core::Result<BTreeMap<String, String>> {
    let mut fields = BTreeMap::new();
    for kv in set {
        let (k, v) = kv.split_once('=').ok_or_else(|| {
            axp_core::Error::InvalidRemote(format!("'{kv}' não está no formato CAMPO=VALOR"))
        })?;
        fields.insert(k.trim().to_string(), v.to_string());
    }
    let stdin = std::io::stdin();
    let mut lines = stdin.lock().lines();
    for key in secret_stdin {
        let value = lines
            .next()
            .transpose()
            .map_err(|e| axp_core::Error::InvalidRemote(format!("entrada padrão: {e}")))?
            .unwrap_or_default();
        fields.insert(key, value.trim_end_matches(['\r', '\n']).to_string());
    }
    Ok(fields)
}

fn token_label(v: &RemoteView) -> Option<String> {
    match v.token.state {
        TokenState::NotTracked => None,
        _ => Some(v.token.message.clone()),
    }
}

fn print_view(v: &RemoteView) {
    println!(
        "{}  ({}, rclone {})",
        v.name,
        v.kind.as_str(),
        v.rclone_type
    );
    println!("base:       {}", v.base);
    for (k, val) in &v.fields {
        println!("{k:<11} {val}");
    }
    for (k, set) in &v.secrets {
        println!("{k:<11} {}", if *set { "definido" } else { "não definido" });
    }
    let s = &v.settings;
    println!(
        "limites:    {} transferências · banda {} · teto 24 h {}",
        s.transfers, s.bwlimit, s.daily_cap
    );
    if let Some(t) = token_label(v) {
        println!("token:      {t}");
    }
    if let Some(t) = &s.last_test {
        println!(
            "último teste: {} · {} ms · {}",
            status_label(t.status),
            t.ms,
            t.at
        );
    }
}

fn status_label(s: TestStatus) -> &'static str {
    match s {
        TestStatus::Ok => "ok",
        TestStatus::OkEmpty => "ok (pasta raiz ainda não existe)",
        TestStatus::Auth => "credencial",
        TestStatus::Unreachable => "fora do ar",
        TestStatus::Error => "erro",
    }
}

pub async fn run(ws: &Workspace, cmd: RemoteCmd, json: bool) -> axp_core::Result<()> {
    match cmd {
        RemoteCmd::Info => {
            let info = ws.rclone_info().await;
            if json {
                print_json(&info);
            } else {
                match (&info.version, &info.error) {
                    (Some(v), _) => println!("{v}"),
                    (None, Some(e)) => println!("rclone indisponível: {}", e.message),
                    _ => {}
                }
                match &info.config {
                    Some(p) => println!("rclone.conf: {}", p.display()),
                    None => println!("rclone.conf: o padrão do rclone (`rclone config file`)"),
                }
            }
        }
        RemoteCmd::List => {
            let list = ws.list_remotes().await?;
            if json {
                print_json(&list);
            } else if list.is_empty() {
                println!("Nenhum remote no rclone.conf. Cadastre com `axp remote add`.");
            } else {
                for v in list {
                    println!(
                        "{:<16} {:<7} {:<32} {}",
                        v.name,
                        v.kind.as_str(),
                        v.base,
                        token_label(&v).unwrap_or_default()
                    );
                }
            }
        }
        RemoteCmd::Show { name } => {
            let v = ws.get_remote(&name).await?;
            if json {
                print_json(&v);
            } else {
                print_view(&v);
            }
        }
        RemoteCmd::Add {
            name,
            kind,
            set,
            secret_stdin,
            root,
            oauth_test_mode,
        } => {
            let fields = parse_sets(set, secret_stdin)?;
            let done = ws
                .add_remote(NewRemote {
                    name,
                    kind,
                    fields,
                    root,
                    oauth_test_mode,
                })
                .await?;
            if json {
                print_json(&done);
            } else {
                println!(
                    "Remote '{}' cadastrado ({}).",
                    done.remote.name, done.remote.base
                );
                if done.remote.kind == axp_core::remote::RemoteKind::Drive {
                    println!(
                        "Autorize no navegador: axp remote authorize {}",
                        done.remote.name
                    );
                }
                if let Some(w) = done.warning {
                    eprintln!("aviso: {w}");
                }
            }
        }
        RemoteCmd::Set {
            name,
            set,
            secret_stdin,
            root,
            transfers,
            bwlimit,
            daily_cap,
            oauth_test_mode,
        } => {
            let fields = parse_sets(set, secret_stdin)?;
            let done = ws
                .set_remote(RemoteUpdate {
                    name,
                    fields,
                    root,
                    transfers,
                    bwlimit,
                    daily_cap,
                    oauth_test_mode,
                })
                .await?;
            if json {
                print_json(&done);
            } else {
                println!("Remote '{}' atualizado.", done.remote.name);
                if let Some(w) = done.warning {
                    eprintln!("aviso: {w}");
                }
            }
        }
        RemoteCmd::Remove { name } => {
            let done = ws.remove_remote(&name).await?;
            if json {
                print_json(&done);
            } else {
                println!(
                    "Remote '{}' tirado do rclone.conf. Nada foi apagado no destino.",
                    done.name
                );
            }
        }
        RemoteCmd::Test { name } => {
            let t = ws.test_remote(&name).await?;
            if json {
                print_json(&t);
            } else {
                println!("{}: {} ({} ms)", status_label(t.status), t.message, t.ms);
            }
        }
        RemoteCmd::Status { name } => {
            let st = ws.remote_status(&name).await?;
            if json {
                print_json(&st);
            } else {
                println!("{}  ({})", st.remote.name, st.remote.base);
                match &st.usage {
                    Some(u) => println!(
                        "espaço:     {} usados de {}",
                        u.used.map(human_bytes).unwrap_or_else(|| "?".into()),
                        u.total.map(human_bytes).unwrap_or_else(|| "?".into())
                    ),
                    None => println!(
                        "espaço:     {}",
                        st.usage_note.as_deref().unwrap_or("não informado")
                    ),
                }
                println!(
                    "upload 24h: {}{}",
                    human_bytes(st.uploaded_24h),
                    st.cap
                        .map(|c| format!(" de {}", human_bytes(c)))
                        .unwrap_or_default()
                );
                if let Some(t) = token_label(&st.remote) {
                    println!("token:      {t}");
                }
            }
        }
        RemoteCmd::Authorize { name } => {
            if !json {
                eprintln!("Abrindo o navegador para autorizar '{name}' (até 5 minutos)...");
            }
            let done = ws.authorize_remote(&name).await?;
            if json {
                print_json(&done);
            } else {
                println!("Token gravado. {}", done.remote.token.message);
            }
        }
        RemoteCmd::Copy {
            src,
            name,
            to,
            dry_run,
        } => {
            let done = ws
                .copy_to_remote(&src, &name, to.as_deref(), dry_run)
                .await?;
            if json {
                print_json(&done);
            } else {
                println!(
                    "{}{} arquivos, {} → {}{}",
                    if dry_run { "Simulação: " } else { "" },
                    done.outcome.files,
                    human_bytes(done.outcome.bytes),
                    done.dest,
                    if done.outcome.cap_reached {
                        " (parou no teto de 24 h)"
                    } else {
                        ""
                    }
                );
                println!("{}", done.outcome.rclone);
                if let Some(w) = done.warning {
                    eprintln!("aviso: {w}");
                }
            }
        }
    }
    Ok(())
}
