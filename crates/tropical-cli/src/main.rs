mod approval;
mod engine;
mod runner;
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
    /// Session reasoning effort (default, low, medium, high, xhigh, max)
    #[arg(long, global = true)]
    effort: Option<Effort>,
    /// Read-only analysis
    #[arg(long,global=true,conflicts_with_all=["permissions","auto","auto_edit"])]
    plan: bool,
    /// Apply authorized edits in a trusted workspace
    #[arg(long,global=true,conflicts_with_all=["permissions","auto"])]
    auto_edit: bool,
    /// Auto profile. With run, also use bounded unattended execution
    #[arg(long, global = true, conflicts_with = "permissions")]
    auto: bool,
    /// plan, ask, auto-edit, auto or full (interactive confirmation)
    #[arg(long, global = true)]
    permissions: Option<Permission>,
    #[command(subcommand)]
    command: Option<Action>,
}
#[derive(Subcommand)]
enum Action {
    /// Trust the current workspace and its configured boundaries
    Trust,
    /// Forget trust, approval rules and the workspace default
    Reset,
    /// Inspect an operation or decide using the displayed digest
    Review {
        id: Option<Uuid>,
        #[arg(long,value_parser=["once","session","workspace","reject"],requires="digest")]
        decision: Option<String>,
        #[arg(long)]
        digest: Option<String>,
        #[arg(long)]
        instructions: Option<String>,
    },
    /// List applied and staged changes
    Changes { id: Option<Uuid> },
    /// Reconcile an interrupted write against its checkpoint
    Recover { id: Option<Uuid> },
    /// Undo the latest Tropical write
    Undo { id: Option<Uuid> },
    /// Restore Tropical writes for a path or the entire session
    Restore {
        id: Option<Uuid>,
        #[arg(long)]
        path: Option<String>,
    },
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
    /// Show the latest session, resources and eligibility
    Status {
        /// Explicitly query supported native account reports
        #[arg(long)]
        refresh: bool,
    },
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
    Sessions { query: Option<String> },
    /// Submit a task to an authorized CLI
    Run {
        #[arg(long)]
        provider: Option<Provider>,
        /// Model ID in this provider's configured models list
        #[arg(long, requires = "provider")]
        model: Option<String>,
        /// Use the overnight wall-time bound
        #[arg(long)]
        overnight: bool,
        task: String,
    },
    /// Continue a saved session, optionally with a new message
    Resume {
        id: Option<Uuid>,
        #[arg(long)]
        provider: Option<Provider>,
        /// Model ID in this provider's configured models list
        #[arg(long, requires = "provider")]
        model: Option<String>,
        /// Confirm you reconciled an interrupted operation and its effects
        #[arg(long)]
        reviewed: bool,
        #[arg(long)]
        message: Option<String>,
        /// Request read-only Codex analysis. Native command execution stays disabled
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
        Event::EffortSelected(level) => println!("Requested effort · {level}"),
        Event::RateWindow(w) => println!("{}", w.summary()),
        Event::AssistantMessage(s) => println!("{}", clean(s)),
        Event::CompletionReport(s) => println!("CompletionReport · {}", clean(s)),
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
    ensure!(
        args.effort.is_none()
            || matches!(
                args.command,
                None | Some(Action::Run { .. } | Action::Resume { .. })
            ),
        "use --effort with run, resume or the interactive terminal"
    );
    let mut p = Project::open()?;
    let mut selection = if args.plan {
        Some(Permission::Plan)
    } else if args.auto_edit {
        Some(Permission::AutoEdit)
    } else if args.auto {
        Some(Permission::Auto)
    } else {
        args.permissions
    };
    if let Some(mode) = selection {
        ensure!(
            matches!(
                args.command,
                None | Some(Action::Run { .. } | Action::Resume { .. })
            ),
            "permission flags are for run, resume or interactive use"
        );
        let (_, trusted) = open(&p)?.preference(&p)?;
        if mode == Permission::Full {
            ensure!(
                trusted,
                "review the project and run tropical trust before enabling Full access"
            );
            ensure!(
                std::io::stdin().is_terminal() && std::io::stdout().is_terminal(),
                "Full access requires an interactive confirmation"
            );
            println!(
                "Full access in {} · selected writes and arbitrary isolated commands. Type FULL to confirm.",
                clean(&p.root.display().to_string())
            );
            let mut answer = String::new();
            std::io::stdin().read_line(&mut answer)?;
            ensure!(answer.trim() == "FULL", "Full access cancelled");
        } else if mode == Permission::Auto
            && !trusted
            && args.auto
            && matches!(args.command, Some(Action::Run { .. }))
        {
            eprintln!(
                "Untrusted workspace · bounded proposals only · tropical trust to enable automatic writes"
            );
            selection = None;
        } else if trusted || mode <= Permission::Ask {
            approval::select(&p, None, mode, false, false)?;
        } else {
            ensure!(
                args.command.is_none(),
                "workspace trust required · tropical trust"
            );
        }
    }
    match args.command {
        Some(Action::Trust | Action::Reset) => {
            let reset = matches!(args.command, Some(Action::Reset));
            let mode = if reset {
                Permission::Ask
            } else {
                open(&p)?.preference(&p)?.0
            };
            approval::select(&p, None, mode, true, reset)?;
            println!("{} · {mode} · trusted {}", p.root.display(), !reset);
        }
        Some(Action::Review {
            id,
            decision,
            digest,
            instructions,
        }) => {
            let s = open(&p)?.get(id)?;
            let op = s
                .operation()
                .ok_or_else(|| anyhow::anyhow!("nothing pending"))?;
            if let Some(choice) = decision {
                approval::decide(
                    &p,
                    s.id,
                    op,
                    digest.as_deref().unwrap_or_default(),
                    &choice,
                    instructions.as_deref().unwrap_or_default(),
                )
                .await?;
            } else {
                println!(
                    "{}\nUse tropical review {} --decision once|session|workspace|reject [--instructions TEXT] --digest {}",
                    clean(&approval::review(&p, &s, &op)?),
                    s.id,
                    s.rule(&p, &op)?
                );
            }
        }
        Some(Action::Changes { id }) => print!("{}", open(&p)?.get(id)?.changes(false)),
        Some(Action::Undo { id }) => println!("{}", approval::recover(&p, id, true, false, None)?),
        Some(Action::Restore { id, path }) => println!(
            "{}",
            approval::recover(&p, id, true, true, path.as_deref())?
        ),
        Some(Action::Recover { id }) => {
            println!("{}", approval::recover(&p, id, false, false, None)?)
        }
        Some(Action::Version) => println!("Tropical {}", env!("CARGO_PKG_VERSION")),
        Some(Action::Init) => {
            p.save(true)?;
            println!("Created {} · all providers disabled", p.path().display());
        }
        Some(Action::Doctor | Action::Providers) => tropical_providers::doctor(&p.config).await,
        None => ui::launch(p, None, selection, args.effort).await?,
        Some(Action::Config) => println!("{}\n{}", p.path().display(), clean(&p.render()?)),
        Some(Action::Run {
            provider,
            model,
            task,
            overnight,
        }) => {
            submit(
                &p,
                Request {
                    effort: args.effort,
                    id: None,
                    permission: selection.unwrap_or(open(&p)?.preference(&p)?.0),
                    autonomous: (args.auto || overnight).then_some(overnight),
                    provider,
                    model,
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
            model,
            reviewed,
            read_only_commands,
            message,
        }) => {
            let db = open(&p)?;
            if id.is_none()
                && provider.is_none()
                && message.is_none()
                && !reviewed
                && db.list()?.is_empty()
            {
                if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
                    return ui::launch(p, None, selection, args.effort).await;
                }
                println!("No saved conversations yet. Launch tropical to start one.");
                return Ok(());
            }
            let state = db.get(id)?;
            let id = state.id;
            if state.status == "complete" && message.is_none() && provider.is_none() {
                if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
                    return ui::launch(p, Some(id), selection, args.effort).await;
                }
                if let Some(level) = args.effort {
                    engine::select_effort(&p, id, level)?;
                }
                println!(
                    "{}\nUse --message for a follow-up",
                    db.get(Some(id))?.summary()
                );
                return Ok(());
            }
            submit(
                &p,
                Request {
                    effort: args.effort,
                    id: Some(id),
                    permission: selection.unwrap_or(approval::effective(&p, &db, Some(&state))?),
                    autonomous: args.auto.then_some(false),
                    provider,
                    model,
                    message,
                    reviewed,
                    read_only_commands,
                },
            )
            .await?
        }
        Some(Action::Sessions { query }) => {
            for line in open(&p)?.search(query.as_deref().unwrap_or(""))? {
                println!("{line}")
            }
        }
        Some(Action::Status { refresh }) => {
            if refresh {
                for v in ALL {
                    if native_usage(&p, v).await.is_err() {
                        eprintln!("{v} · native report unavailable");
                    }
                }
            }
            let db = open(&p)?;
            if db.list()?.is_empty() {
                println!("No sessions yet · tropical init or tropical run");
            } else {
                println!("{}", db.get(None)?.summary())
            }
            let (mode, trusted) = db.preference(&p)?;
            println!("Permissions · {mode} · trusted {trusted}");
            println!("{}", local_usage(&p, &db, None)?);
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
                if request && native_usage(&p, provider).await.is_err() {
                    failed = true;
                    eprintln!("{provider} · native report unavailable");
                }
            }
            let db = open(&p)?;
            println!("{}", local_usage(&p, &db, None)?);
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
                s.changes(true),
                s.id,
                s.files.approval()?
            )
        }
        Some(Action::Apply { id, path, approve }) => {
            let s = open(&p)?.get(Some(id))?;
            ensure!(
                approve == s.files.approval()?,
                "review the current diff before approval"
            );
            let op = Operation::Edit(path);
            let key = s.rule(&p, &op)?;
            approval::decide(&p, id, op, &key, "once", "").await?;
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
    if provider == Provider::Qwen {
        return Ok("qwen · subscription mode requested · auth and plan unknown · use native /usage for statistics".into());
    }
    ensure!(
        !has_api_override(provider),
        "authentication override blocked"
    );
    let path = locate(provider).ok_or_else(|| anyhow::anyhow!("provider missing"))?;
    let (summary, windows, authorized) = match provider {
        Provider::Codex => codex_usage().await?,
        Provider::Claude => {
            let (mode, plan) = claude_status(&path).await?;
            (
                format!("claude · auth {mode} · plan {plan} · see native /usage for limits"),
                vec![],
                claude_subscription(&mode, &plan),
            )
        }
        Provider::Antigravity => {
            let (report, authorized) = agy_account(&path).await?;
            (report, vec![], authorized)
        }
        Provider::Qwen => unreachable!(),
    };
    let db = open(p)?;
    let _guard = writer(p)?;
    let mut report = summary;
    if !windows.is_empty() {
        db.report(provider, &windows)?;
        for w in windows {
            report.push_str(&format!("\n{}", w.summary()));
        }
    }
    db.account(provider, &report, authorized)?;
    Ok(report)
}
fn local_usage(p: &Project, db: &Store, id: Option<Uuid>) -> Result<String> {
    let mut health = db.health()?;
    let state = db.get(id).ok();
    let mut lines =
        vec!["# Resources · local history (Unix seconds) · native reports cached 5 min".into()];
    let c = &p.config;
    if let Some(s) = &state {
        lines.push(format!(
            "Routing for session {} · {:?}",
            s.id, c.router.mode
        ));
    }
    for v in ALL {
        let h = health.remove(&v).unwrap_or_default();
        let installed = tropical_providers::locate(v).is_some();
        let cooldown = db.cooldown(v)?;
        let access = c.providers.get(&v);
        let eligibility = if !installed {
            "missing"
        } else if !access.is_some_and(|a| a.enabled && a.subscription_confirmed) {
            "off"
        } else if tropical_providers::has_api_override(v) {
            "auth override blocked"
        } else if cooldown.is_some() || db.headroom(v)? == Some(0) {
            "cooldown"
        } else if h.account.as_ref().is_some_and(|a| !a.2) {
            "subscription unconfirmed"
        } else if state.as_ref().is_some_and(|s| s.autonomous.is_some())
            && (!c.automation.providers.contains(&v) || !tropical_providers::supports_unattended(v))
        {
            "outside unattended policy"
        } else if state.as_ref().is_some_and(|s| !engine::may_share(c, s, v)) {
            "sharing blocked"
        } else if !c.router.priority.contains(&v)
            || (c.router.mode == Mode::Manual && c.router.priority.first() != Some(&v))
        {
            "outside route"
        } else {
            "candidate · preflight required"
        };
        let reset = match cooldown {
            Some(Some(t)) => format!(" · reset {t}"),
            Some(None) => " · reset unknown".into(),
            None => String::new(),
        };
        let available = if !installed {
            "missing"
        } else if cooldown.is_some() || db.headroom(v)? == Some(0) {
            "unavailable"
        } else {
            "installed · service unknown"
        };
        lines.push(format!("# {v} · {available} · route {eligibility}"));
        lines.push(format!(
            "Local · {}{reset} · last reported model {} · success {} · recent failures {}",
            db.balance(v)?,
            h.model.as_deref().unwrap_or("unknown"),
            h.success.map(|t| t.to_string()).unwrap_or("unknown".into()),
            if h.failures.is_empty() {
                "none recorded".into()
            } else {
                h.failures.join(", ")
            }
        ));
        if let Some((stamp, report, _)) = h.account {
            lines.push(format!("Native at {stamp} · {report}"));
        } else {
            lines.push("Native · auth and plan unknown".into());
        }
        if let Some(windows) = state.as_ref().and_then(|s| s.windows.get(&v)) {
            for w in windows {
                if w.reset.is_none_or(|t| t > now()) {
                    lines.push(format!("Session report · {}", w.summary()));
                }
            }
        }
        if let Some((input, output)) = state.as_ref().and_then(|s| s.usage.get(&v)) {
            lines.push(format!("Session tokens {input} in · {output} out"))
        }
    }
    lines.push("Unreported windows, weekly use, remaining quota and resets are unknown. /usage NAME or tropical status --refresh queries native reports.".into());
    Ok(lines.join("\n"))
}
