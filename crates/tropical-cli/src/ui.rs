use super::engine::{Request, open, run, writer};
use anyhow::{Result, bail, ensure};
use std::io::IsTerminal;
use tokio::sync::{mpsc, watch};
use tropical_core::*;
use tropical_providers::locate;
use tropical_tui::{Action, Mood, Screen, Terminal};
use uuid::Uuid;

fn metadata(u: &mut Screen, p: &Project) -> Result<()> {
    u.paths = p.config.files.clone();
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
        Event::AssistantDelta(delta) => {
            u.mood = Mood::Working;
            u.stream(&delta)
        }
        Event::Model(model) => {
            u.active = format!("{} · {model}", u.active);
            u.refresh()
        }
        Event::RateWindow(w) => u.say(w.summary()),
        Event::AssistantMessage(t) => {
            u.preview.clear();
            u.last_answer = clean(&t);
            u.mood = Mood::Working;
            u.say(t)
        }
        Event::ProviderChanged(p) => {
            u.active = p.to_string();
            u.preview.clear();
            u.usage = "Token counts unknown".into();
            u.mood = Mood::Thinking;
            u.say(format!("@ provider · {p}"))
        }
        Event::UsageUpdated { input, output } => {
            u.usage = format!("Tokens {input} in · {output} out");
            u.refresh()
        }
        Event::QuotaExhausted { kind, reset } => {
            u.mood = Mood::Switching;
            let when = reset
                .map(|r| format!("{r} Unix"))
                .unwrap_or("unknown".into());
            u.say(format!(
                "! {kind:?} limit · reset {when} · provider on cooldown"
            ))
        }
        Event::NativeSession(_) | Event::ProposedDiff(_) => (),
        Event::CheckpointCreated(_) => u.say("@ Checkpoint saved"),
        Event::ContextWindow { input, capacity } => {
            u.say(format!("Native input {input} / {capacity} context tokens"))
        }
        Event::ProposalWithdrawn(path) => u.say(format!("- withdrawn {path}")),
        Event::FileModified(path) => u.say(format!("+ staged {path}")),
        Event::PermissionRequested(_) => u.say("! Native request blocked. No escalation."),
        Event::TaskCompleted => u.say("@ Turn complete · /diff to review"),
        Event::UserMessage(t) => u.say(format!("> {t}")),
        e => u.add(true, &format!("{e:?}")),
    }
}

const HELP: &str = "# Commands
/provider [name]   /route [policy]   /models antigravity
/status   /usage [name]   /sessions   /switch [id]   /resume [id]   /new
/checkpoint   /handoff   /context   /compact   /diff   /history
/memory [category text]
/clear   /settings   /exit
Review changes with tropical diff and approve one path at a time using tropical apply.
Up/down history · Ctrl-J newline · Ctrl-T tools · Esc cancel
Tab complete · Ctrl-P providers · Ctrl-R sessions · Ctrl-G copy reply (OSC 52)
Ctrl-Y insert last reply · Ctrl-A/E line start/end · PgUp/Dn scroll";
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
            u.recall(std::iter::empty());
            *provider = None;
            u.model = None;
            u.active = "no active provider".into();
            u.last_answer.clear();
            u.usage = "New session".into();
            u.clear();
            u.mood = Mood::Idle;
        }
        "/clear" => u.clear(),
        "/provider" | "/models" if arg.is_empty() => {
            let mut items = vec![];
            for v in ALL {
                let access = p.config.providers.get(&v);
                let status = if locate(v).is_none() {
                    "missing"
                } else if !access.is_some_and(|a| a.enabled && a.subscription_confirmed) {
                    "off"
                } else if db.cooldown(v)?.is_some() || db.headroom(v)? == Some(0) {
                    "cooldown"
                } else {
                    "enabled"
                };
                items.push((
                    format!("{v:12}  ·  {status:9}  ·  native default"),
                    format!("/provider {v}"),
                ));
                for model in access.into_iter().flat_map(|a| &a.models) {
                    items.push((
                        format!("{v:12}  ·  {status:9}  ·  {model}"),
                        format!("/provider {v} {model}"),
                    ));
                }
            }
            u.pick("Provider and model", items)
        }
        "/provider" => {
            let (name, model) = arg
                .split_once(' ')
                .map_or((arg, None), |(name, m)| (name, Some(m)));
            let next: Provider = name.parse().map_err(anyhow::Error::msg)?;
            if let Some(m) = model {
                ensure!(
                    p.config
                        .providers
                        .get(&next)
                        .is_some_and(|a| a.models.iter().any(|s| s == m)),
                    "model outside allowlist"
                );
            }
            ensure!(
                p.config
                    .providers
                    .get(&next)
                    .is_some_and(|a| a.enabled && a.subscription_confirmed),
                "provider disabled or subscription unconfirmed"
            );
            ensure!(locate(next).is_some(), "provider missing");
            if let Some(session) = *id {
                let state = db.get(Some(session))?;
                super::engine::verify(p, &state)?;
                ensure!(
                    super::engine::may_share(&p.config, &state, next),
                    "cross-provider sharing disabled"
                );
            }
            ensure!(
                db.cooldown(next)?.is_none() && db.headroom(next)? != Some(0),
                "provider on cooldown"
            );
            *provider = Some(next);
            u.model = model.map(String::from);
            u.active = format!("{arg} next");
            u.say(format!(
                "@ {arg} selected · send a follow-up to continue with the same context"
            ))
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
            u.model = None;
            u.active = "policy selection".into();
            metadata(u, p)?;
            u.say(format!("@ route {}", u.route))
        }
        "/settings" => u.say(format!("{}\n{}", p.path().display(), p.render()?)),
        "/sessions" => {
            let items = db
                .search(arg)?
                .into_iter()
                .filter_map(|line| {
                    let (sid, summary) = line.split_once("  ")?;
                    Some((
                        format!("{}   {summary}", &sid[..8]),
                        format!("/switch {sid}"),
                    ))
                })
                .collect();
            u.pick("Session history", items)
        }
        "/usage" => {
            if !arg.is_empty() {
                let name = arg.parse().map_err(anyhow::Error::msg)?;
                let summary = super::native_usage(p, name).await?;
                if name == Provider::Qwen {
                    u.say(summary)
                }
                metadata(u, p)?;
            }
            u.say(super::local_usage(p, &db, *id)?)
        }
        "/resume" | "/switch" => {
            let s = db.get(if arg.is_empty() {
                None
            } else {
                Some(arg.parse()?)
            })?;
            if cmd == "/switch" || *id != Some(s.id) {
                *provider = None;
                u.model = None;
            }
            *id = Some(s.id);
            u.clear();
            u.last_answer.clear();
            u.usage = "Session usage unknown".into();
            u.active = "no active provider".into();
            let tail = db.tail(s.id)?;
            u.recall(tail.iter().filter_map(|r| match &r.event {
                Event::UserMessage(text) => Some(text.clone()),
                _ => None,
            }));
            for r in tail {
                if matches!(r.event, Event::TaskCompleted) {
                    u.say("@ Previous turn completed")
                } else {
                    display(u, r.event)
                }
            }
            u.mood = Mood::Idle;
            u.say(s.summary());
            if cmd == "/resume" && s.status != "complete" {
                return Ok(Some(Request {
                    id: *id,
                    autonomous: None,
                    message: None,
                    provider: *provider,
                    model: u.model.clone(),
                    reviewed: false,
                    read_only_commands: false,
                }));
            }
            u.say("@ Session loaded · /context to inspect")
        }
        "/status" | "/checkpoint" | "/diff" | "/handoff" | "/context" | "/compact" | "/memory"
        | "/history" => {
            ensure!(id.is_some(), "No active session · /switch to load one");
            let mut s = db.get(*id)?;
            match cmd {
                "/status" => u.say(s.summary()),
                "/checkpoint" => {
                    let _lock = writer(p)?;
                    s = db.get(*id)?;
                    let hash = s.files.approval()?;
                    db.append(&mut s, Event::CheckpointCreated(hash))?;
                    u.say("@ Checkpoint saved")
                }
                "/diff" => {
                    if s.files.proposed.is_empty() {
                        u.say("No proposed changes")
                    } else {
                        let approval = s.files.approval()?;
                        let diff = s.files.diff();
                        u.say(format!(
                            "{diff}\nReview with tropical diff {}\nApproval {approval}",
                            s.id
                        ))
                    }
                }
                "/handoff" => u.say(s.handoff()?),
                "/context" => u.say(s.context_summary()?),
                "/history" => {
                    for record in db.tail(s.id)? {
                        let text = match record.event {
                            Event::NativeSession(_) | Event::ProposedDiff(_) => continue,
                            event => limit(&format!("{event:?}"), 240),
                        };
                        u.say(format!("{} · {text}", record.at));
                    }
                    u.say("@ Last 80 events · tropical export for full history")
                }
                "/memory" => {
                    if !arg.is_empty() {
                        let (key, text) = arg
                            .split_once(' ')
                            .ok_or_else(|| anyhow::anyhow!("Use /memory category text"))?;
                        ensure!(
                            note_category(key) && !text.trim().is_empty(),
                            "Invalid note category or text"
                        );
                        let _lock = writer(p)?;
                        s = db.get(*id)?;
                        db.append(
                            &mut s,
                            Event::Note {
                                category: key.into(),
                                text: text.into(),
                            },
                        )?;
                    }
                    u.say(serde_json::to_string_pretty(&s.memory())?)
                }
                _ => {
                    let _lock = writer(p)?;
                    s = db.get(*id)?;
                    db.append(&mut s, Event::ContextCompacted)?;
                    u.say("@ Context compacted · history retained");
                    u.say(s.context_summary()?);
                }
            }
        }
        _ if cmd.starts_with('/') => bail!("Unknown command · /help"),
        _ => {
            u.say(format!("> {line}"));
            return Ok(Some(Request {
                id: *id,
                autonomous: None,
                message: Some(line.into()),
                provider: *provider,
                model: u.model.clone(),
                reviewed: false,
                read_only_commands: false,
            }));
        }
    }
    Ok(None)
}

pub async fn launch(mut p: Project, load: Option<Uuid>) -> Result<()> {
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
    if let Some(session) = load {
        command(
            &format!("/switch {session}"),
            &mut u,
            &mut p,
            &mut id,
            &mut provider,
        )
        .await?;
    }
    let (tx, mut events) = mpsc::unbounded_channel();
    let mut busy = None::<(watch::Sender<bool>, tokio::task::JoinHandle<Result<Uuid>>)>;
    loop {
        while let Ok((session, event)) = events.try_recv() {
            id = Some(session);
            display(&mut u, event)
        }
        if busy
            .as_ref()
            .is_some_and(|(_, handle)| handle.is_finished())
        {
            let (_, handle) = busy.take().unwrap();
            let outcome = handle.await?;
            while let Ok((session, event)) = events.try_recv() {
                id = Some(session);
                display(&mut u, event)
            }
            u.preview.clear();
            match outcome {
                Ok(value) => {
                    id = Some(value);
                    if provider.is_some() && open(&p)?.get(id)?.provider != provider {
                        // The original explicit choice exhausted during this turn.
                        provider = None;
                        u.model = None;
                    }
                    u.mood = Mood::Success;
                    u.say(format!("@ session {value}"))
                }
                Err(e) => {
                    u.mood = if open(&p)?.get(id).is_ok_and(|s| s.status == "waiting") {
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
                p = match Project::open() {
                    Ok(project) => project,
                    Err(e) => {
                        u.say(format!("! {e}"));
                        continue;
                    }
                };
                metadata(&mut u, &p)?;
                match command(&line, &mut u, &mut p, &mut id, &mut provider).await {
                    Ok(Some(req)) => {
                        let project = p.clone();
                        let (cancel, rx) = watch::channel(false);
                        let sender = tx.clone();
                        u.mood = Mood::Thinking;
                        let handle = tokio::spawn(async move {
                            use std::time::{Duration, Instant};
                            let mut pending = String::new();
                            let frame = Duration::from_millis(20);
                            let mut last = Instant::now() - frame;
                            run(&project, req, rx, |session, e| {
                                if let Event::AssistantDelta(text) = e {
                                    pending.push_str(text);
                                    if last.elapsed() < frame && pending.len() < 8192 {
                                        return;
                                    }
                                }
                                if !pending.is_empty() {
                                    let _ = sender.send((
                                        session,
                                        Event::AssistantDelta(std::mem::take(&mut pending)),
                                    ));
                                    last = Instant::now();
                                }
                                if !matches!(e, Event::AssistantDelta(_)) {
                                    let _ = sender.send((session, e.clone()));
                                }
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
