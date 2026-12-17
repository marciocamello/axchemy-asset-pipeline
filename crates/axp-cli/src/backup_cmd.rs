//! `axp backup ...` (spec 005). Mesmas ações da tela Backups.

use std::io::BufRead;
use std::path::PathBuf;
use std::sync::Arc;

use axp_core::Workspace;
use axp_core::backup::{JobFormat, JobSource, NewJob, NewRepo};
use axp_core::restic::{Progress, ProgressFn, Retention};
use axp_core::service_backup::{RepoUpdate, RepoView, SnapshotFilter};
use clap::Subcommand;

use crate::{human_bytes, print_json};

#[derive(Debug, Subcommand)]
pub enum BackupCmd {
    /// Versão do restic, onde ficam as senhas e o cache padrão
    Info,
    /// Repositórios Restic
    #[command(subcommand)]
    Repo(RepoCmd),
    /// Trabalhos de backup (camada 2: store LFS; camada 3: pasta do projeto)
    #[command(subcommand)]
    Job(JobCmd),
    /// Roda um trabalho agora
    Run {
        job: String,
        /// Só simula (nada é enviado)
        #[arg(long)]
        dry_run: bool,
    },
    /// Lista snapshots de um repositório
    Snapshots {
        repo: String,
        #[arg(long)]
        project: Option<String>,
        /// 2 ou 3
        #[arg(long)]
        layer: Option<u8>,
        #[arg(long)]
        job: Option<String>,
    },
    /// restic check com amostra dos dados
    Check {
        repo: String,
        /// Ex.: 5% ou 1/10 (padrão: o do repositório)
        #[arg(long)]
        subset: Option<String>,
    },
    /// Restaura um snapshot para uma pasta NOVA (nunca sobrescreve)
    Restore {
        repo: String,
        /// Id do snapshot ou `latest`
        snapshot: String,
        /// Pasta de destino (nova ou vazia, fora dos projetos)
        #[arg(long)]
        to: PathBuf,
        /// Restaura só este caminho do snapshot
        #[arg(long)]
        include: Option<String>,
    },
    /// Restaura numa pasta temporária, confere e apaga a pasta temporária
    RestoreTest {
        repo: String,
        snapshot: Option<String>,
    },
    /// Retenção: simula; com --apply e --confirm <repo>, aplica forget --prune
    Forget {
        repo: String,
        #[arg(long)]
        apply: bool,
        #[arg(long)]
        confirm: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum RepoCmd {
    /// Cadastra um repositório num remote (cria com --init ou abre um existente)
    Add {
        id: String,
        #[arg(long)]
        remote: String,
        /// Pasta dentro da pasta raiz do remote
        #[arg(long)]
        path: String,
        #[arg(long)]
        init: bool,
        /// Lê a senha da primeira linha da entrada padrão
        #[arg(long, conflicts_with = "password_file")]
        password_stdin: bool,
        /// Importa a senha da primeira linha de um arquivo
        #[arg(long)]
        password_file: Option<PathBuf>,
        #[arg(long)]
        cache_dir: Option<String>,
    },
    List,
    Show {
        id: String,
    },
    /// Retenção, limpeza, amostra do check e cache
    Set {
        id: String,
        #[arg(long)]
        keep_last: Option<u32>,
        #[arg(long)]
        keep_daily: Option<u32>,
        #[arg(long)]
        keep_weekly: Option<u32>,
        #[arg(long)]
        keep_monthly: Option<u32>,
        /// Permite `forget --apply` (desligado por padrão)
        #[arg(long)]
        allow_prune: Option<bool>,
        #[arg(long)]
        check_subset: Option<String>,
        /// Pasta de cache ("" volta ao padrão)
        #[arg(long)]
        cache_dir: Option<String>,
    },
    /// Tira do cadastro e do cofre; nada é apagado no destino
    Remove {
        id: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum JobCmd {
    /// Cria um trabalho: --store <backend> (camada 2) ou --project <id> (camada 3)
    Add {
        #[arg(long, conflicts_with = "project")]
        store: Option<String>,
        #[arg(long)]
        project: Option<String>,
        #[arg(long)]
        id: Option<String>,
        /// Repositório Restic
        #[arg(long, conflicts_with = "zip_remote")]
        repo: Option<String>,
        /// Zip por dia neste remote (só camada 3)
        #[arg(long)]
        zip_remote: Option<String>,
        #[arg(long)]
        zip_path: Option<String>,
        /// Exclusão, repetível (substitui as padrão)
        #[arg(long = "exclude")]
        excludes: Vec<String>,
    },
    List,
    /// Tira o trabalho; snapshots e zips continuam no destino
    Remove {
        id: String,
    },
}

pub(crate) fn read_password(stdin: bool, file: Option<PathBuf>) -> axp_core::Result<String> {
    let line = if let Some(f) = file {
        let text = std::fs::read_to_string(&f).map_err(|source| axp_core::Error::Io {
            path: f.clone(),
            source,
        })?;
        text.lines().next().unwrap_or_default().to_string()
    } else if stdin {
        let mut s = String::new();
        std::io::stdin()
            .lock()
            .read_line(&mut s)
            .map_err(|source| axp_core::Error::Io {
                path: "entrada padrão".into(),
                source,
            })?;
        s
    } else {
        return Err(axp_core::Error::InvalidBackupRepo(
            "informe a senha com --password-stdin ou --password-file".into(),
        ));
    };
    Ok(line.trim_end_matches(['\r', '\n']).to_string())
}

fn print_repo(r: &RepoView) {
    let s = &r.settings;
    println!("{}  {}", s.id, r.location);
    println!(
        "senha:      {}",
        if r.password_saved {
            "guardada"
        } else {
            "não guardada"
        }
    );
    println!(
        "cache:      {}",
        r.cache
            .as_ref()
            .map(|c| c.display().to_string())
            .unwrap_or_else(|| "padrão do restic".into())
    );
    println!(
        "retenção:   {}{}",
        s.retention.describe(),
        if s.allow_prune {
            " · limpeza permitida"
        } else {
            " · limpeza desligada"
        }
    );
    println!("check:      amostra {}", s.check_subset);
    if let Some(c) = &s.last_check {
        println!(
            "último check: {} · {} · {}",
            if c.ok { "ok" } else { "erro" },
            c.message,
            c.at
        );
    }
    if !r.jobs.is_empty() {
        println!("trabalhos:  {}", r.jobs.join(", "));
    }
}

pub async fn run(ws: &Workspace, cmd: BackupCmd, json: bool) -> axp_core::Result<()> {
    match cmd {
        BackupCmd::Info => {
            let info = ws.backup_info().await;
            if json {
                print_json(&info);
            } else {
                match (&info.restic, &info.error) {
                    (Some(v), _) => println!("{v}"),
                    (None, Some(e)) => println!("restic indisponível: {}", e.message),
                    _ => {}
                }
                println!("senhas: {}", info.secrets.label);
                println!(
                    "cache:  {}",
                    info.cache_dir
                        .map(|c| c.display().to_string())
                        .unwrap_or_else(|| "padrão do restic".into())
                );
            }
        }
        BackupCmd::Repo(c) => repo(ws, c, json).await?,
        BackupCmd::Job(c) => job(ws, c, json).await?,
        BackupCmd::Run { job, dry_run } => {
            let progress: Option<ProgressFn> = (!json).then(|| {
                Arc::new(|p: Progress| {
                    eprint!(
                        "\r{:>5.1}%  {} de {} arquivos  {}   ",
                        p.percent_done * 100.0,
                        p.files_done,
                        p.total_files,
                        human_bytes(p.bytes_done)
                    );
                }) as ProgressFn
            });
            let done = ws.run_job(&job, dry_run, progress).await?;
            if json {
                print_json(&done);
            } else {
                eprintln!();
                println!("{}", done.message);
                println!("destino: {}", done.dest);
                if let Some(w) = done.warning {
                    eprintln!("aviso: {w}");
                }
            }
        }
        BackupCmd::Snapshots {
            repo,
            project,
            layer,
            job,
        } => {
            let list = ws
                .snapshots(
                    &repo,
                    SnapshotFilter {
                        project,
                        layer,
                        job,
                    },
                )
                .await?;
            if json {
                print_json(&list);
            } else if list.is_empty() {
                println!("Nenhum snapshot com esse filtro.");
            } else {
                for s in list {
                    let tags: Vec<&str> = s
                        .tags
                        .iter()
                        .map(String::as_str)
                        .filter(|t| *t != "axp")
                        .collect();
                    println!(
                        "{}  {}  {}  {}",
                        if s.short_id.is_empty() {
                            &s.id[..8.min(s.id.len())]
                        } else {
                            &s.short_id
                        },
                        s.time.get(..19).unwrap_or(&s.time),
                        tags.join(" "),
                        s.summary
                            .map(|x| human_bytes(x.total_bytes_processed))
                            .unwrap_or_default()
                    );
                }
            }
        }
        BackupCmd::Check { repo, subset } => {
            let done = ws.check_repo(&repo, subset).await?;
            if json {
                print_json(&done);
            } else {
                println!(
                    "{}: {} ({} s)",
                    if done.ok { "ok" } else { "erro" },
                    done.message,
                    done.seconds
                );
            }
        }
        BackupCmd::Restore {
            repo,
            snapshot,
            to,
            include,
        } => {
            let done = ws.restore(&repo, &snapshot, &to, include).await?;
            if json {
                print_json(&done);
            } else {
                println!(
                    "Restaurado em {}: {} itens, {}",
                    done.target.display(),
                    done.files,
                    human_bytes(done.bytes)
                );
            }
        }
        BackupCmd::RestoreTest { repo, snapshot } => {
            let done = ws.restore_test(&repo, snapshot).await?;
            if json {
                print_json(&done);
            } else {
                println!(
                    "{}: {} ({} s)",
                    if done.ok { "ok" } else { "falhou" },
                    done.message,
                    done.seconds
                );
            }
        }
        BackupCmd::Forget {
            repo,
            apply,
            confirm,
        } => {
            let done = ws.forget(&repo, apply, confirm).await?;
            if json {
                print_json(&done);
            } else {
                println!(
                    "{}: {} · {} mantidos, {} {}",
                    if done.applied {
                        "Aplicado"
                    } else {
                        "Simulação"
                    },
                    done.retention,
                    done.keep,
                    done.remove,
                    if done.applied {
                        "removidos"
                    } else {
                        "seriam removidos"
                    }
                );
            }
        }
    }
    Ok(())
}

async fn repo(ws: &Workspace, cmd: RepoCmd, json: bool) -> axp_core::Result<()> {
    match cmd {
        RepoCmd::Add {
            id,
            remote,
            path,
            init,
            password_stdin,
            password_file,
            cache_dir,
        } => {
            let password = read_password(password_stdin, password_file)?;
            let done = ws
                .add_repo(NewRepo {
                    id,
                    remote,
                    path,
                    password,
                    init,
                    cache_dir,
                })
                .await?;
            if json {
                print_json(&done);
            } else {
                println!(
                    "Repositório '{}' {} em {}. Senha guardada.",
                    done.repo.settings.id,
                    if done.initialized { "criado" } else { "aberto" },
                    done.repo.location
                );
            }
        }
        RepoCmd::List => {
            let list = ws.list_repos().await?;
            if json {
                print_json(&list);
            } else if list.is_empty() {
                println!("Nenhum repositório. Cadastre com `axp backup repo add`.");
            } else {
                for r in list {
                    println!(
                        "{:<16} {:<44} {}",
                        r.settings.id,
                        r.location,
                        r.settings.retention.describe()
                    );
                }
            }
        }
        RepoCmd::Show { id } => {
            let r = ws.get_repo(&id).await?;
            if json {
                print_json(&r);
            } else {
                print_repo(&r);
            }
        }
        RepoCmd::Set {
            id,
            keep_last,
            keep_daily,
            keep_weekly,
            keep_monthly,
            allow_prune,
            check_subset,
            cache_dir,
        } => {
            let retention = if keep_last
                .or(keep_daily)
                .or(keep_weekly)
                .or(keep_monthly)
                .is_some()
            {
                let cur = ws.get_repo(&id).await?.settings.retention;
                Some(Retention {
                    keep_last: keep_last.unwrap_or(cur.keep_last),
                    keep_daily: keep_daily.unwrap_or(cur.keep_daily),
                    keep_weekly: keep_weekly.unwrap_or(cur.keep_weekly),
                    keep_monthly: keep_monthly.unwrap_or(cur.keep_monthly),
                })
            } else {
                None
            };
            let done = ws
                .set_repo(RepoUpdate {
                    id,
                    retention,
                    allow_prune,
                    check_subset,
                    cache_dir,
                })
                .await?;
            if json {
                print_json(&done);
            } else {
                print_repo(&done.repo);
            }
        }
        RepoCmd::Remove { id } => {
            let cli = ws.remove_repo(&id).await?;
            if json {
                print_json(&serde_json::json!({ "id": id, "cli": cli }));
            } else {
                println!(
                    "Repositório '{id}' tirado do cadastro e do cofre. Nada foi apagado no destino."
                );
            }
        }
    }
    Ok(())
}

async fn job(ws: &Workspace, cmd: JobCmd, json: bool) -> axp_core::Result<()> {
    match cmd {
        JobCmd::Add {
            store,
            project,
            id,
            repo,
            zip_remote,
            zip_path,
            excludes,
        } => {
            let source = match (store, project) {
                (Some(backend), None) => JobSource::Store { backend },
                (None, Some(project)) => JobSource::Project { project },
                _ => {
                    return Err(axp_core::Error::InvalidJob(
                        "informe --store <backend> ou --project <id>".into(),
                    ));
                }
            };
            let format = if zip_remote.is_some() {
                JobFormat::Zip
            } else {
                JobFormat::Restic
            };
            let done = ws
                .add_job(NewJob {
                    id,
                    source,
                    format,
                    repo,
                    zip_remote,
                    zip_path,
                    excludes: (!excludes.is_empty()).then_some(excludes),
                })
                .await?;
            if json {
                print_json(&done);
            } else {
                println!(
                    "Trabalho '{}' (camada {}): {} → {}",
                    done.job.job.id, done.job.layer, done.job.source_label, done.job.dest_label
                );
                if !done.job.job.excludes.is_empty() {
                    println!("exclui: {}", done.job.job.excludes.join(", "));
                }
            }
        }
        JobCmd::List => {
            let list = ws.list_jobs()?;
            if json {
                print_json(&list);
            } else if list.is_empty() {
                println!("Nenhum trabalho. Crie com `axp backup job add`.");
            } else {
                for j in list {
                    let last = j
                        .job
                        .last_run
                        .as_ref()
                        .map(|r| format!("{} {}", if r.ok { "ok" } else { "erro" }, r.at))
                        .unwrap_or_else(|| "nunca rodou".into());
                    println!(
                        "{:<16} camada {}  {} → {}  ({last})",
                        j.job.id, j.layer, j.source_label, j.dest_label
                    );
                }
            }
        }
        JobCmd::Remove { id } => {
            let cli = ws.remove_job(&id).await?;
            if json {
                print_json(&serde_json::json!({ "id": id, "cli": cli }));
            } else {
                println!("Trabalho '{id}' removido. Snapshots e zips continuam no destino.");
            }
        }
    }
    Ok(())
}
