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
    /// rclone version and which rclone.conf is in use
    Info,
    /// Lists the remotes in rclone.conf (without secrets)
    List,
    /// Shows a remote (without secrets)
    Show { name: String },
    /// Adds a remote: drive, sftp, s3 (AWS, R2, B2...) or local (folder)
    Add {
        name: String,
        /// drive, sftp, s3 or local
        #[arg(long)]
        kind: String,
        /// rclone field, repeatable: --set host=sftp.example.com --set user=backup
        #[arg(long = "set", value_name = "FIELD=VALUE")]
        set: Vec<String>,
        /// Reads the value of a secret field from standard input (out of the shell history)
        #[arg(long = "secret-stdin", value_name = "FIELD")]
        secret_stdin: Vec<String>,
        /// Folder inside the remote where the app writes (e.g. AxChemyBackups)
        #[arg(long)]
        root: Option<String>,
        /// Drive OAuth client in Testing mode (token lasts 7 days)
        #[arg(long)]
        oauth_test_mode: bool,
    },
    /// Changes fields and limits; a blank secret field keeps the current one
    Set {
        name: String,
        #[arg(long = "set", value_name = "FIELD=VALUE")]
        set: Vec<String>,
        #[arg(long = "secret-stdin", value_name = "FIELD")]
        secret_stdin: Vec<String>,
        /// Root folder ("" removes it)
        #[arg(long)]
        root: Option<String>,
        /// Parallel transfers (1–32)
        #[arg(long)]
        transfers: Option<u32>,
        /// Bandwidth limit in rclone format: off, 5M, "08:00,5M 23:00,off"
        #[arg(long)]
        bwlimit: Option<String>,
        /// Upload cap in 24 h: 700G, off
        #[arg(long)]
        daily_cap: Option<String>,
        /// true/false
        #[arg(long)]
        oauth_test_mode: Option<bool>,
    },
    /// Removes it from rclone.conf; nothing is deleted at the destination
    Remove { name: String },
    /// Tests the connection by listing the root folder
    Test { name: String },
    /// Space, uploads in the last 24 h and token state
    Status { name: String },
    /// Opens the browser to authorize a Google Drive and saves the token
    Authorize { name: String },
    /// Copies a local folder to the remote (rclone copy; never deletes at the destination)
    Copy {
        /// Source folder
        src: PathBuf,
        /// Destination remote
        name: String,
        /// Subfolder inside the remote's root folder
        #[arg(long)]
        to: Option<String>,
        /// Only simulates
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
            axp_core::Error::InvalidRemote(format!("'{kv}' is not in the FIELD=VALUE format"))
        })?;
        fields.insert(k.trim().to_string(), v.to_string());
    }
    let stdin = std::io::stdin();
    let mut lines = stdin.lock().lines();
    for key in secret_stdin {
        let value = lines
            .next()
            .transpose()
            .map_err(|e| axp_core::Error::InvalidRemote(format!("standard input: {e}")))?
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
        println!("{k:<11} {}", if *set { "definido" } else { "not set" });
    }
    let s = &v.settings;
    println!(
        "limits:     {} transfers · bandwidth {} · 24 h cap {}",
        s.transfers, s.bwlimit, s.daily_cap
    );
    if let Some(t) = token_label(v) {
        println!("token:      {t}");
    }
    if let Some(t) = &s.last_test {
        println!(
            "last test:  {} · {} ms · {}",
            status_label(t.status),
            t.ms,
            t.at
        );
    }
}

fn status_label(s: TestStatus) -> &'static str {
    match s {
        TestStatus::Ok => "ok",
        TestStatus::OkEmpty => "ok (root folder does not exist yet)",
        TestStatus::Auth => "credencial",
        TestStatus::Unreachable => "unreachable",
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
                    (None, Some(e)) => println!("rclone unavailable: {}", e.message),
                    _ => {}
                }
                match &info.config {
                    Some(p) => println!("rclone.conf: {}", p.display()),
                    None => println!("rclone.conf: rclone's default (`rclone config file`)"),
                }
            }
        }
        RemoteCmd::List => {
            let list = ws.list_remotes().await?;
            if json {
                print_json(&list);
            } else if list.is_empty() {
                println!("No remotes in rclone.conf. Add one with `axp remote add`.");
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
                    "Remote '{}' added ({}).",
                    done.remote.name, done.remote.base
                );
                if done.remote.kind == axp_core::remote::RemoteKind::Drive {
                    println!(
                        "Authorize it in the browser: axp remote authorize {}",
                        done.remote.name
                    );
                }
                if let Some(w) = done.warning {
                    eprintln!("warning: {w}");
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
                    eprintln!("warning: {w}");
                }
            }
        }
        RemoteCmd::Remove { name } => {
            let done = ws.remove_remote(&name).await?;
            if json {
                print_json(&done);
            } else {
                println!(
                    "Remote '{}' removed from rclone.conf. Nothing was deleted at the destination.",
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
                        "space:      {} used of {}",
                        u.used.map(human_bytes).unwrap_or_else(|| "?".into()),
                        u.total.map(human_bytes).unwrap_or_else(|| "?".into())
                    ),
                    None => println!(
                        "space:      {}",
                        st.usage_note.as_deref().unwrap_or("not reported")
                    ),
                }
                println!(
                    "upload 24h: {}{}",
                    human_bytes(st.uploaded_24h),
                    st.cap
                        .map(|c| format!(" of {}", human_bytes(c)))
                        .unwrap_or_default()
                );
                if let Some(t) = token_label(&st.remote) {
                    println!("token:      {t}");
                }
            }
        }
        RemoteCmd::Authorize { name } => {
            if !json {
                eprintln!("Opening the browser to authorize '{name}' (up to 5 minutes)...");
            }
            let done = ws.authorize_remote(&name).await?;
            if json {
                print_json(&done);
            } else {
                println!("Token saved. {}", done.remote.token.message);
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
                    "{}{} files, {} → {}{}",
                    if dry_run { "Dry run: " } else { "" },
                    done.outcome.files,
                    human_bytes(done.outcome.bytes),
                    done.dest,
                    if done.outcome.cap_reached {
                        " (stopped at the 24 h cap)"
                    } else {
                        ""
                    }
                );
                println!("{}", done.outcome.rclone);
                if let Some(w) = done.warning {
                    eprintln!("warning: {w}");
                }
            }
        }
    }
    Ok(())
}
