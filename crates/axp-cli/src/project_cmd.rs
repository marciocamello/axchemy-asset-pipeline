//! `axp project open|check|sync|history|restore|agents` (spec 009).

use axp_core::service::Workspace;

use crate::{ProjectCmd, human_bytes, print_json};

pub async fn run(ws: &Workspace, cmd: ProjectCmd, json: bool) -> axp_core::Result<()> {
    match cmd {
        ProjectCmd::Open { id } => {
            let dir = ws.project_folder(&id)?;
            if json {
                print_json(&serde_json::json!({ "path": dir }));
            } else {
                println!("{}", dir.display());
            }
            // AXP_NO_OPEN: testes e scripts só querem o caminho.
            if std::env::var_os("AXP_NO_OPEN").is_none() {
                let _ = std::process::Command::new("explorer").arg(&dir).spawn();
            }
        }
        ProjectCmd::Check { id, quick } => {
            let r = ws.project_check(&id, !quick).await?;
            if json {
                print_json(&r);
            } else {
                println!(
                    "{} {}",
                    if r.result.ok { "ok   " } else { "ATENÇÃO" },
                    r.result.summary
                );
                for p in &r.result.problems {
                    println!("  - {p}");
                }
                for n in &r.result.notes {
                    println!("  · {n}");
                }
                if r.result.not_checked_out > 0 {
                    println!(
                        "  · {} arquivos da versão atual estão só como ponteiro (git lfs pull)",
                        r.result.not_checked_out
                    );
                }
            }
        }
        ProjectCmd::Sync { id, dry_run: true } => {
            let p = ws.project_sync_plan(&id).await?;
            if json {
                print_json(&p);
            } else {
                match (p.to_push, p.to_push_bytes) {
                    (Some(n), Some(b)) => println!(
                        "{n} objetos ({}) faltam no backend {}",
                        human_bytes(b),
                        p.lfs_url
                    ),
                    _ => println!(
                        "{} objetos locais serão oferecidos a {}",
                        p.local_objects, p.lfs_url
                    ),
                }
                println!("código: {}", p.code.message);
                for s in &p.steps {
                    println!("  - {s}");
                }
            }
        }
        ProjectCmd::Sync { id, dry_run: false } => {
            let r = ws.project_sync(&id).await?;
            if json {
                print_json(&r);
            } else {
                println!("{}", r.result.message);
                println!("código: {}", r.result.plan.code.message);
            }
        }
        ProjectCmd::History { id, limit } => {
            let h = ws.project_history(&id, limit).await?;
            if json {
                print_json(&h);
            } else {
                if !h.git_repo {
                    println!("a pasta não é um repositório Git");
                }
                for c in &h.commits {
                    println!(
                        "{} {} {} · {}",
                        c.short,
                        &c.date[..10.min(c.date.len())],
                        c.subject,
                        c.author
                    );
                }
                if !h.activity.is_empty() {
                    println!();
                    for a in &h.activity {
                        println!("{} {:<16} {}", a.at, a.action, a.detail);
                    }
                }
            }
        }
        ProjectCmd::Restore { id, rev, to } => {
            let r = ws.project_restore(&id, &rev, &to).await?;
            if json {
                print_json(&r);
            } else {
                for s in &r.result.steps {
                    println!("  - {s}");
                }
                println!(
                    "Versão {} restaurada em {} ({} objetos LFS, {}).",
                    &r.result.commit[..12.min(r.result.commit.len())],
                    r.result.dest.display(),
                    r.result.objects,
                    human_bytes(r.result.bytes)
                );
            }
        }
        ProjectCmd::Agents { id } => {
            let t = ws.project_agents(&id)?;
            if json {
                print_json(&serde_json::json!({ "text": t }));
            } else {
                print!("{t}");
            }
        }
        _ => unreachable!("tratado em main"),
    }
    Ok(())
}
