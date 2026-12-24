use super::engine::{Request, open, run, writer};
use anyhow::{Result, bail, ensure};
use std::io::IsTerminal;
use tokio::sync::{mpsc, watch};
use tropical_core::*;
use tropical_providers::locate;
use tropical_tui::{Action, Mood, Screen, Terminal};
use uuid::Uuid;

fn metadata(u: &mut Screen, p: &Project) -> Result<()> {
    u.cwd = clean(&p.root.display().to_string());
    u.route = format!("{:?}", p.config.router.mode);
    u.providers = ALL
        .into_iter()
        .map(|v| {
            format!(
                "{v} {}",
                if locate(v).is_none() {
                    "missing"
                } else if p
                    .config
                    .providers
                    .get(&v)
                    .is_some_and(|a| a.enabled && a.subscription_confirmed)
                {
                    "enabled"
                } else {
                    "off"
                }
            )
        })
        .collect::<Vec<_>>()
        .join("  ");
    let db = open(p)?;
    u.recent = db.list()?;
    u.balance = db.balance(Provider::Codex)?;
    u.refresh();
    Ok(())
}
fn display(u: &mut Screen, event: Event) {
    match event {
        Event::AssistantMessage(t) => {
            u.mood = Mood::Working;
            u.say(t)
        }
        Event::ProviderChanged(p) => {
            u.active = p.to_string();
            u.mood = Mood::Thinking;
            u.say(format!("@ provider · {p}"))
        }
        Event::UsageUpdated { input, output } => {
            u.usage = format!("Tokens {input} in · {output} out   /   balance unknown");
            u.refresh()
        }
        Event::QuotaExhausted { kind, reset } => {
            u.mood = Mood::Switching;
            u.say(format!("! {kind:?} · reset {reset:?}"))
        }
        Event::FileModified(path) => u.say(format!("+ staged {path}")),
        Event::PermissionRequested(_) => u.say("! Native request blocked. No escalation."),
        Event::TaskCompleted => u.say("@ Turn complete · /diff to review"),
        Event::UserMessage(t) => u.say(format!("> {t}")),
        e => u.add(true, &format!("{e:?}")),
    }
}

const HELP: &str = "# Commands
/provider [name]   /route [policy]   /models antigravity
/status   /usage   /sessions   /resume [id]   /new
/checkpoint   /handoff   /context   /compact   /diff
/clear   /settings   /exit
Review changes with tropical diff and approve one path at a time using tropical apply.
Up/down history · Ctrl-J newline · Ctrl-T tools · Esc cancel";
async fn command(
    line: &str,
    u: &mut Screen,
    p: &mut Project,
    id: &mut Option<Uuid>,
    provider: &mut Option<Provider>,
) -> Result<Option<Request>> {
    let (cmd, arg) = line.split_once(' ').unwrap_or((line, ""));
    let arg = arg.trim();
    let mut db = open(p)?;
    match cmd {
        "/help" => u.say(HELP),
        "/new" => {
            *id = None;
            u.clear();
            u.mood = Mood::Idle;
        }
        "/clear" => u.clear(),
        "/provider" if arg.is_empty() => u.say(u.providers.clone()),
        "/provider" => {
            *provider = Some(arg.parse().map_err(anyhow::Error::msg)?);
            u.active = arg.into();
            u.say(format!("@ {arg} selected for initial routing"))
        }
        "/models" if arg == "antigravity" => {
            u.say(tropical_providers::antigravity_report("models").await?)
        }
        "/models" => u.say("Use /models antigravity to query agy. Other CLIs use native defaults."),
        "/route" if arg.is_empty() => u.say(format!("{:?}", p.config.router)),
        "/route" => {
            let _lock = writer(p)?;
            p.config.router.select(arg)?;
            p.save(false)?;
            *provider = None;
            metadata(u, p)?;
            u.say(format!("@ route {}", u.route))
        }
        "/settings" => u.say(format!("{}\n{}", p.path().display(), p.render()?)),
        "/sessions" => u.say(db.list()?.join("\n")),
        "/usage" => {
            for v in ALL {
                u.say(format!(
                    "{v} · {} · cooldown {:?}",
                    db.balance(v)?,
                    db.cooldown(v)?
                ))
            }
            if let Ok(s) = db.get(*id) {
                u.say(format!("Reported tokens (in, out) {:?}", s.usage))
            }
        }
        "/resume" => {
            let s = db.get(if arg.is_empty() {
                None
            } else {
                Some(arg.parse()?)
            })?;
            *id = Some(s.id);
            for r in db
                .history(s.id)?
                .into_iter()
                .rev()
                .take(80)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
            {
                display(u, r.event)
            }
            if s.status != "complete" {
                return Ok(Some(Request {
                    id: *id,
                    message: None,
                    provider: *provider,
                    reviewed: false,
                }));
            }
            u.say("@ Loaded completed session · send a follow-up")
        }
        "/status" | "/checkpoint" | "/diff" | "/handoff" | "/context" | "/compact" => {
            let mut s = db.get(*id)?;
            match cmd {
                "/status" => u.say(format!(
                    "{} · {} · {:?}\n{}",
                    s.id, s.status, s.provider, s.current
                )),
                "/checkpoint" => {
                    let _lock = writer(p)?;
                    s = db.get(*id)?;
                    let hash = s.files.approval()?;
                    db.append(&mut s, Event::CheckpointCreated(hash))?;
                    u.say("@ Checkpoint saved")
                }
                "/diff" => u.say(format!(
                    "{}\nReview with tropical diff {}",
                    s.files.diff(),
                    s.id
                )),
                "/handoff" => u.say(s.handoff()?),
                "/context" => u.say(format!(
                    "{}\n{:?}\n{:?}\n{} bytes",
                    s.objective,
                    s.notes,
                    s.files.base.keys(),
                    s.handoff()?.len()
                )),
                _ => {
                    let _lock = writer(p)?;
                    s = db.get(*id)?;
                    s.recent = s.recent.split_off(s.recent.len().saturating_sub(4));
                    db.append(&mut s, Event::CheckpointCreated("compact".into()))?;
                    u.say("@ Recent context trimmed to four messages · history retained")
                }
            }
        }
        _ if cmd.starts_with('/') => bail!("Unknown command · /help"),
        _ => {
            u.say(format!("> {line}"));
            return Ok(Some(Request {
                id: *id,
                message: Some(line.into()),
                provider: *provider,
                reviewed: false,
            }));
        }
    }
    Ok(None)
}

pub async fn launch(mut p: Project) -> Result<()> {
    ensure!(
        std::io::stdin().is_terminal() && std::io::stdout().is_terminal(),
        "Interactive terminal required. Use tropical --help for CLI commands."
    );
    let mut u = Screen::default();
    u.active = "no active provider".into();
    u.usage = "Local session  /  /help".into();
    metadata(&mut u, &p)?;
    let mut term = Terminal::start();
    let (mut id, mut provider) = (None, None);
    let (tx, mut events) = mpsc::unbounded_channel();
    let mut busy = None::<(watch::Sender<bool>, tokio::task::JoinHandle<Result<Uuid>>)>;
    loop {
        while let Ok(event) = events.try_recv() {
            display(&mut u, event)
        }
        if busy
            .as_ref()
            .is_some_and(|(_, handle)| handle.is_finished())
        {
            let (_, handle) = busy.take().unwrap();
            let outcome = handle.await?;
            while let Ok(event) = events.try_recv() {
                display(&mut u, event)
            }
            match outcome {
                Ok(value) => {
                    id = Some(value);
                    u.mood = Mood::Success;
                    u.say(format!("@ session {value}"))
                }
                Err(e) => {
                    u.mood = if open(&p)?.get(None).is_ok_and(|s| s.status == "waiting") {
                        Mood::Sleeping
                    } else {
                        Mood::Error
                    };
                    u.say(format!("! {e}"))
                }
            }
            metadata(&mut u, &p)?;
        }
        match term.read(&mut u, busy.is_some())? {
            Action::Exit => break,
            Action::Tick => (),
            Action::Cancel => {
                if let Some((cancel, _)) = &busy {
                    let _ = cancel.send(true);
                }
            }
            Action::Submit(line) => {
                if line == "/exit" {
                    break;
                }
                p = Project::open()?;
                match command(&line, &mut u, &mut p, &mut id, &mut provider).await {
                    Ok(Some(req)) => {
                        let project = Project::open()?;
                        let (cancel, rx) = watch::channel(false);
                        let sender = tx.clone();
                        u.mood = Mood::Thinking;
                        let handle = tokio::spawn(async move {
                            run(&project, req, rx, |e| {
                                let _ = sender.send(e.clone());
                            })
                            .await
                        });
                        busy = Some((cancel, handle));
                    }
                    Ok(None) => (),
                    Err(e) => u.say(format!("! {e}")),
                }
            }
        }
    }
    Ok(())
}
