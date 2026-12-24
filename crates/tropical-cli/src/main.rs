mod engine;
mod ui;
use anyhow::{Result, ensure};
use clap::{Parser, Subcommand};
use engine::{Request, open, run, writer};
use std::io::IsTerminal;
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
    /// Create a project policy with all providers disabled
    Init,
    /// Probe installed CLI versions without submitting a task
    Doctor,
    /// Show provider locations and installed versions
    Providers,
    /// Print the local policy path and current settings
    Config,
    /// Print Tropical version
    Version,
    /// Show the latest session and number of proposed changes
    Status,
    /// Show reported token counts and quota cooldowns
    Usage {
        /// Also ask agy for a native account quota report
        #[arg(long)]
        antigravity: bool,
        /// Query Codex rate windows via the native app server
        #[arg(long)]
        codex: bool,
        /// Query first-party Claude login and plan
        #[arg(long)]
        claude: bool,
    },
    /// Persist a provider name or routing mode
    Route { value: String },
    /// List up to 50 recent sessions
    Sessions,
    /// Submit a task to an authorized CLI
    Run {
        #[arg(long)]
        provider: Option<Provider>,
        task: String,
    },
    /// Continue a saved session, optionally with a new message
    Resume {
        id: Option<Uuid>,
        #[arg(long)]
        provider: Option<Provider>,
        /// Confirm you reconciled an interrupted operation and its effects
        #[arg(long)]
        reviewed: bool,
        #[arg(long)]
        message: Option<String>,
        /// Permit Codex native read-only commands for this one explicit follow-up
        #[arg(long,requires_all=["provider","message"])]
        read_only_commands: bool,
    },
    /// Write local session state and event history as JSON to stdout
    Export { id: Option<Uuid> },
    /// Inspect objectives, compaction and handoff size
    Context { id: Option<Uuid> },
    /// Fold older conversation into bounded excerpts
    Compact { id: Option<Uuid> },
    /// Inspect structured session notes
    Memory { id: Option<Uuid> },
    /// Preview the continuation prompt and selected files
    Handoff { id: Option<Uuid> },
    /// Review staged proposals and their approval digest
    Diff { id: Option<Uuid> },
    /// Approve one path using the digest from diff
    Apply {
        id: Uuid,
        path: String,
        #[arg(long)]
        approve: String,
    },
    /// Add a structured user observation to a session
    Note {
        id: Uuid,
        #[arg(value_parser=["completed","outstanding","decision","test","failure","rejected","hypothesis","next","constraint","architecture","implementation","reference"])]
        category: String,
        text: String,
    },
}
fn show(event: &Event) {
    match event {
        Event::SessionStarted | Event::AssistantDelta(_) => (),
        Event::RateWindow(w) => println!("{}", w.summary()),
        Event::AssistantMessage(s) => println!("{}", clean(s)),
        Event::CheckpointCreated(_) => println!("Checkpoint saved"),
        other => println!("{}", clean(&format!("{other:?}"))),
    }
}
async fn submit(p: &Project, request: Request) -> Result<()> {
    let (tx, rx) = watch::channel(false);
    // Some restricted environments block the socket wakeup used by Tokio's
    // signal driver. Register before spawn and poll an atomic flag on Unix.
    #[cfg(unix)]
    let interrupt = {
        use signal_hook::{
            consts::{SIGINT, SIGTERM},
            flag,
        };
        use std::sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        };
        let stop = Arc::new(AtomicBool::new(false));
        for sig in [SIGINT, SIGTERM] {
            flag::register(sig, stop.clone())?;
        }
        async move {
            while !stop.load(Ordering::Relaxed) {
                tokio::time::sleep(std::time::Duration::from_millis(25)).await;
            }
        }
    };
    #[cfg(not(unix))]
    let interrupt = tokio::signal::ctrl_c();
    let work = run(p, request, rx, |_, e| show(e));
    tokio::pin!(work);
    let id = tokio::select! {
        outcome=&mut work=>outcome?,
        _=interrupt=>{
            let _=tx.send(true);
            work.await?
        }
    };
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
        Some(Action::Doctor | Action::Providers) => tropical_providers::doctor(&p.config).await,
        None => ui::launch(p, None).await?,
        Some(Action::Config) => println!("{}\n{}", p.path().display(), clean(&p.render()?)),
        Some(Action::Run { provider, task }) => {
            submit(
                &p,
                Request {
                    id: None,
                    provider,
                    message: Some(task),
                    reviewed: false,
                    read_only_commands: false,
                },
            )
            .await?
        }
        Some(Action::Resume {
            id,
            provider,
            reviewed,
            read_only_commands,
            message,
        }) => {
            let state = open(&p)?.get(id)?;
            let id = state.id;
            if state.status == "complete" && message.is_none() && provider.is_none() {
                if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
                    return ui::launch(p, Some(id)).await;
                }
                println!("{}\nUse --message for a follow-up", state.summary());
                return Ok(());
            }
            submit(
                &p,
                Request {
                    id: Some(id),
                    provider,
                    message,
                    reviewed,
                    read_only_commands,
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
            let db = open(&p)?;
            if db.list()?.is_empty() {
                println!("No sessions yet · tropical init or tropical run");
            } else {
                println!("{}", db.get(None)?.summary())
            }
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
        Some(Action::Usage {
            antigravity,
            codex,
            claude,
        }) => {
            let mut failed = false;
            for (request, provider) in [
                (codex, Provider::Codex),
                (claude, Provider::Claude),
                (antigravity, Provider::Antigravity),
            ] {
                if request {
                    match native_usage(&p, provider).await {
                        Ok(summary) => println!("{summary}"),
                        Err(_) => {
                            failed = true;
                            eprintln!("{provider} · native report unavailable");
                        }
                    }
                }
            }
            let db = open(&p)?;
            println!("{}", local_usage(&db, None)?);
            ensure!(!failed, "one or more reports unavailable");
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
        Some(Action::Context { id }) => println!("{}", open(&p)?.get(id)?.context_summary()?),
        Some(Action::Memory { id }) => println!(
            "{}",
            serde_json::to_string_pretty(&open(&p)?.get(id)?.memory())?
        ),
        Some(Action::Compact { id }) => {
            let mut db = open(&p)?;
            let _guard = writer(&p)?;
            let mut state = db.get(id)?;
            db.append(&mut state, Event::ContextCompacted)?;
            println!("{}", state.context_summary()?);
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
            engine::verify(&p, &s)?;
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

async fn native_usage(p: &Project, provider: Provider) -> Result<String> {
    use tropical_providers::*;
    match provider {
        Provider::Codex => {
            let (mut summary, windows) = codex_usage().await?;
            if windows.is_empty() {
                summary.push_str(" · windows unknown")
            } else {
                let db = open(p)?;
                let _guard = writer(p)?;
                db.report(provider, &windows)?;
                for w in windows {
                    summary.push_str(&format!("\n{}", w.summary()));
                }
            }
            Ok(summary)
        }
        Provider::Claude => {
            let path = locate(provider).ok_or_else(|| anyhow::anyhow!("claude missing"))?;
            let (mode, plan) = claude_status(&path).await?;
            Ok(format!(
                "claude · auth {mode} · plan {plan} · see native /usage for limits"
            ))
        }
        Provider::Antigravity => antigravity_report("usage").await,
        Provider::Qwen => {
            Ok("qwen · auth and plan unknown · use native /usage for statistics".into())
        }
    }
}
fn local_usage(db: &Store, id: Option<Uuid>) -> Result<String> {
    let mut lines = vec![];
    for v in ALL {
        let cooldown = match db.cooldown(v)? {
            Some(Some(t)) => format!(" · cooldown until {t} Unix"),
            Some(None) => " · reset unknown".into(),
            None => String::new(),
        };
        lines.push(format!("{v} · {}{cooldown}", db.balance(v)?));
    }
    if let Ok(s) = db.get(id) {
        for (v, windows) in s.windows {
            for w in windows {
                if w.reset.is_none_or(|t| t > now()) {
                    lines.push(format!("{v} · session report · {}", w.summary()))
                }
            }
        }
        if s.usage.is_empty() {
            lines.push("Session tokens unknown".into());
        }
        for (v, (input, output)) in s.usage {
            lines.push(format!("{v} · session tokens {input} in · {output} out"))
        }
    }
    Ok(lines.join("\n"))
}
