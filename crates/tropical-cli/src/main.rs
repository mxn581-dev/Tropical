mod engine;
mod ui;
use anyhow::{Result, ensure};
use clap::{Parser, Subcommand};
use engine::{Request, open, run, writer};
use tokio::sync::watch;
use tropical_core::*;
use uuid::Uuid;
#[derive(Parser)]
#[command(
    name = "tropical",
    version,
    about = "Local coding sessions across agent CLIs"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Action>,
}
#[derive(Subcommand)]
enum Action {
    Init,
    Doctor,
    Providers,
    Config,
    Version,
    Status,
    Usage {
        #[arg(long)]
        antigravity: bool,
    },
    Route {
        value: String,
    },
    Sessions,
    Run {
        #[arg(long)]
        provider: Option<Provider>,
        task: String,
    },
    Resume {
        id: Option<Uuid>,
        #[arg(long)]
        provider: Option<Provider>,
        #[arg(long)]
        reviewed: bool,
        #[arg(long)]
        message: Option<String>,
    },
    Export {
        id: Option<Uuid>,
    },
    Handoff {
        id: Option<Uuid>,
    },
    Diff {
        id: Option<Uuid>,
    },
    Apply {
        id: Uuid,
        path: String,
        #[arg(long)]
        approve: String,
    },
    Note {
        id: Uuid,
        #[arg(value_parser=["completed","outstanding","decision","test","failure","rejected","hypothesis","next","constraint"])]
        category: String,
        text: String,
    },
}
fn show(event: &Event) {
    match event {
        Event::AssistantMessage(s) => println!("{}", clean(s)),
        Event::CheckpointCreated(_) => println!("Checkpoint saved"),
        other => println!("{}", clean(&format!("{other:?}"))),
    }
}
async fn submit(p: &Project, request: Request) -> Result<()> {
    let (tx, rx) = watch::channel(false);
    let task = tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            let _ = tx.send(true);
        }
    });
    let id = run(p, request, rx, show).await?;
    task.abort();
    println!("Session {id} · review with tropical diff {id}");
    Ok(())
}
#[tokio::main(worker_threads = 2)]
async fn main() -> Result<()> {
    let args = Cli::parse();
    let mut p = Project::open()?;
    match args.command {
        Some(Action::Version) => println!("Tropical {}", env!("CARGO_PKG_VERSION")),
        Some(Action::Init) => {
            p.save(true)?;
            println!("Created {} · all providers disabled", p.path().display());
        }
        Some(Action::Doctor | Action::Providers) => tropical_providers::doctor().await,
        None => ui::launch(p).await?,
        Some(Action::Config) => println!("{}\n{}", p.path().display(), clean(&p.render()?)),
        Some(Action::Run { provider, task }) => {
            submit(
                &p,
                Request {
                    id: None,
                    provider,
                    message: Some(task),
                    reviewed: false,
                },
            )
            .await?
        }
        Some(Action::Resume {
            id,
            provider,
            reviewed,
            message,
        }) => {
            let id = open(&p)?.get(id)?.id;
            submit(
                &p,
                Request {
                    id: Some(id),
                    provider,
                    message,
                    reviewed,
                },
            )
            .await?
        }
        Some(Action::Sessions) => {
            for line in open(&p)?.list()? {
                println!("{line}")
            }
        }
        Some(Action::Status) => {
            let s = open(&p)?.get(None)?;
            println!(
                "{} {} {:?} · {}\n{} proposed changes",
                s.id,
                s.status,
                s.provider,
                s.current,
                s.files.proposed.len()
            )
        }
        Some(Action::Route { value }) => {
            p.prepare()?;
            let _guard = writer(&p)?;
            p.config.router.select(&value)?;
            p.save(false)?;
            println!(
                "Routing {:?} · {:?}",
                p.config.router.mode, p.config.router.priority
            )
        }
        Some(Action::Usage { antigravity }) => {
            if antigravity {
                println!("{}", tropical_providers::antigravity_report("usage").await?);
            }
            let db = open(&p)?;
            for provider in ALL {
                println!(
                    "{provider}: remaining unknown, cooldown {:?}",
                    db.cooldown(provider)?
                )
            }
            if let Ok(s) = db.get(None) {
                println!(
                    "Latest session reported tokens (input, output) {:?}",
                    s.usage
                )
            }
        }
        Some(Action::Export { id }) => {
            let db = open(&p)?;
            let s = db.get(id)?;
            println!(
                "{}",
                serde_json::to_string_pretty(
                    &serde_json::json!({"state":s,"history":db.history(s.id)?})
                )?
            )
        }
        Some(Action::Handoff { id }) => println!("{}", open(&p)?.get(id)?.handoff()?),
        Some(Action::Diff { id }) => {
            let s = open(&p)?.get(id)?;
            println!(
                "{}\nSession {}\nApproval {}",
                s.files.diff(),
                s.id,
                s.files.approval()?
            )
        }
        Some(Action::Apply { id, path, approve }) => {
            let mut db = open(&p)?;
            let _guard = writer(&p)?;
            let mut s = db.get(Some(id))?;
            ensure!(
                s.status == "complete",
                "only completed tasks can be applied"
            );
            s.files.apply(&p.root, &p.config, &path, &approve)?;
            db.append(&mut s, Event::Applied(path))?;
        }
        Some(Action::Note { id, category, text }) => {
            let mut db = open(&p)?;
            let _guard = writer(&p)?;
            let mut s = db.get(Some(id))?;
            db.append(&mut s, Event::Note { category, text })?;
        }
    }
    Ok(())
}
