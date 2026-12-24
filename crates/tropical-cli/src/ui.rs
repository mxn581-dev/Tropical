use super::engine::{Request, open, run, writer};
use crate::approval;
use anyhow::{Result, bail, ensure};
use std::io::IsTerminal;
use tokio::sync::{mpsc, watch};
use tropical_core::*;
mod setup;
use setup::Workspace;
use tropical_tui::{Action, Mood, Screen, Terminal};
use uuid::Uuid;

fn metadata(u: &mut Screen, p: &Project) -> Result<()> {
    u.appearance(p.config.appearance);
    u.paths = p.config.files.clone();
    u.cwd = clean(&p.root.display().to_string());
    u.route = format!("{:?}", p.config.router.mode);
    u.recent = open(p)?
        .list()?
        .into_iter()
        .filter_map(|line| Some(line.split_once("  ")?.1.to_string()))
        .take(3)
        .collect();
    u.refresh();
    Ok(())
}
fn display(u: &mut Screen, selected: Option<Provider>, event: Event) {
    match event {
        Event::AssistantDelta(delta) => {
            u.mood = Mood::Working;
            u.stream(&delta)
        }
        Event::Model(model) => {
            if let Some(v) = u.last_provider {
                u.active = format!("{v} · {}", clean(&model));
            }
            u.refresh()
        }
        Event::AssistantMessage(t) => {
            u.preview.clear();
            u.last_answer = clean(&t);
            u.mood = Mood::Working;
            u.message(false, &t)
        }
        Event::ProviderChanged(p) => {
            if let Some(old) = u.last_provider
                && old != p
            {
                u.info(format!("{old} → {p}   ·   context continued"))
            }
            u.last_provider = Some(p);
            let model = u.model.as_deref().filter(|_| selected == Some(p));
            u.active = format!("{p} · {}", model.unwrap_or("Native default"));
            u.preview.clear();
            u.usage.clear();
            u.mood = Mood::Thinking;
            u.refresh();
        }
        Event::UsageUpdated { input, output } => {
            u.usage = format!("{input} in · {output} out");
            u.refresh()
        }
        Event::QuotaExhausted { kind, .. } => {
            u.mood = Mood::Switching;
            u.info(format!("{kind:?} limit   ·   provider paused"))
        }
        Event::ToolStarted(name) => {
            u.mood = Mood::Tool;
            u.tool(&name, false)
        }
        Event::ToolCompleted(name) => u.tool(&name, true),
        Event::CommandExecuted(cmd) => u.add(true, &cmd),
        Event::Applied(path) => u.info(format!("Applied   {path}   ·   /undo to reverse")),
        Event::ProposalWithdrawn(path) => u.info(format!("Withdrawn   {path}")),
        Event::FileModified(path) => u.info(format!("Staged   {path}   ·   /diff to review")),
        Event::PermissionRequested(_) => u.info("Native request blocked"),
        Event::UserMessage(t) => u.message(true, &t),
        _ => (),
    }
}

#[test]
fn handoff_keeps_effort_and_uses_the_receiving_providers_model() {
    let mut screen = Screen::default();
    screen.effort = Effort::High;
    screen.model = Some("chosen-for-codex".into());
    let selected = Some(Provider::Codex);
    display(
        &mut screen,
        selected,
        Event::ProviderChanged(Provider::Codex),
    );
    assert_eq!(screen.active, "codex · chosen-for-codex");
    display(
        &mut screen,
        selected,
        Event::ProviderChanged(Provider::Claude),
    );
    assert_eq!(screen.active, "claude · Native default");
    display(&mut screen, selected, Event::Model("reported".into()));
    assert_eq!(screen.active, "claude · reported");
    assert_eq!(screen.effort, Effort::High);
}

fn help() -> String {
    let mut text = "# Commands\n".to_string();
    for (cmd, about) in tropical_tui::COMMANDS {
        text.push_str(&format!("{cmd:14} {about}\n"));
    }
    text.push_str(
        "
/provider NAME [MODEL]    /models antigravity    /usage NAME
/route POLICY    /memory CATEGORY TEXT    /sessions SEARCH
/permissions plan | ask | auto-edit | auto | full | reset
Shift-Tab cycles ordinary profiles. /approve reviews the next operation.
/season auto | christmas | new-year | default | preview
/effort default | low | medium | high | xhigh | max · model dependent

# Keys
Ctrl-P models   Ctrl-R sessions   Ctrl-T tools   Ctrl-J newline
Ctrl-G copy reply (OSC 52)   Ctrl-Y insert reply   Ctrl-A/E line start/end
Up/down history   Tab complete   Esc cancel   PgUp/Dn scroll   Ctrl-End follow",
    );
    text
}

fn review(u: &mut Screen, p: &Project, ws: &mut Workspace) -> Result<bool> {
    let Some(id) = ws.id else { return Ok(false) };
    let s = open(p)?.get(Some(id))?;
    if matches!(s.status.as_str(), "complete" | "paused")
        && let Some(op) = s.operation()
    {
        u.review(approval::review(p, &s, &op)?);
        let digest = s.rule(p, &op)?;
        ws.review = Some((id, op, digest));
        return Ok(true);
    }
    Ok(false)
}

fn permissions(u: &mut Screen, p: &Project, ws: &mut Workspace, arg: &str) -> Result<()> {
    let mode = match arg {
        "" => {
            u.pick(
                "Permissions",
                [
                    ("Plan       Inspect and analyze", "plan"),
                    ("Ask        Review changes and commands", "ask"),
                    ("Auto-edit  Apply clean selected edits", "auto-edit"),
                    ("Auto       Also run configured tasks", "auto"),
                    ("Full       Isolated commands · confirm", "full"),
                    ("Reset      Clear trust and saved approvals", "reset"),
                ]
                .into_iter()
                .map(|(name, key)| (name.into(), format!("/permissions {key}")))
                .collect(),
            );
            return Ok(());
        }
        "cycle" => u.permission.next(),
        "reset" => Permission::Ask,
        _ => arg.parse().map_err(anyhow::Error::msg)?,
    };
    if mode == Permission::Full || (mode > Permission::Ask && !open(p)?.preference(p)?.1) {
        let grant = if mode == Permission::Full {
            "Full access for this conversation. Allow broad isolated commands. Never saved."
        } else {
            "Remember this profile for these workspace boundaries."
        };
        ws.selection = Some(mode);
        u.confirm(format!("Trust {} for {mode}?\n{grant}\nSelected files   {}\nAuthorized edits apply directly. Review dirty files and network requests.",u.cwd,p.config.files.join(", ")));
    } else {
        approval::select(p, ws.id, mode, false, arg == "reset")?;
        u.permission = mode;
        u.notice(format!("{mode} · Shift-Tab to cycle"))
    }
    Ok(())
}

async fn command(
    line: &str,
    u: &mut Screen,
    p: &mut Project,
    ws: &mut Workspace,
    setup: bool,
) -> Result<Option<Request>> {
    let (cmd, arg) = line.split_once(' ').unwrap_or((line, ""));
    let arg = arg.trim();
    let mut db = open(p)?;
    match cmd {
        "/help" => u.say(help()),
        "/season" if arg.is_empty() => u.pick(
            "Seasonal Coco",
            [
                ("Auto       Local calendar", "auto"),
                ("Christmas  Santa hat and lights", "christmas"),
                ("New Year   Black and gold", "new-year"),
                ("Default    Original Lagoon", "default"),
                ("Preview    Compare editions", "preview"),
            ]
            .into_iter()
            .map(|(label, key)| (label.into(), format!("/season {key}")))
            .collect(),
        ),
        "/season" if arg == "preview" => u.preview_seasons(),
        "/season" => {
            let season = match arg {
                "auto" => Season::Auto,
                "christmas" => Season::Christmas,
                "new-year" => Season::NewYear,
                "default" => Season::Default,
                _ => bail!("Use /season auto, christmas, new-year, default or preview"),
            };
            let _lock = writer(p)?;
            let mut latest = Project::open()?;
            ensure!(latest.dir == p.dir, "Workspace changed");
            latest.config.appearance.season = season;
            latest.save(!latest.path().try_exists()?)?;
            *p = latest;
            u.appearance(p.config.appearance);
            let where_shown = if u.session { " · /new to view" } else { "" };
            u.notice(format!("Season saved · {arg}{where_shown}"));
        }
        "/effort" if arg.is_empty() => u.effort_picker(),
        "/effort" => {
            let level: Effort = arg.parse().map_err(anyhow::Error::msg)?;
            if let Some(id) = ws.id {
                super::engine::select_effort(p, id, level)?;
            }
            u.effort = level;
            u.notice(format!("{level} effort · model dependent"));
        }
        "/permissions" => permissions(u, p, ws, arg)?,
        "/plan" => permissions(u, p, ws, "plan")?,
        "/auto" => permissions(u, p, ws, "auto")?,
        "/approve" => {
            if !review(u, p, ws)? {
                permissions(u, p, ws, "ask")?;
            }
        }
        "/undo" | "/restore" | "/changes" => {
            let id = ws
                .id
                .ok_or_else(|| anyhow::anyhow!("Open a session first"))?;
            if cmd == "/changes" {
                u.say(db.get(Some(id))?.changes(false))
            } else {
                ensure!(u.permission != Permission::Plan, "Plan is read-only");
                u.info(approval::recover(
                    p,
                    Some(id),
                    true,
                    cmd == "/restore",
                    (!arg.is_empty()).then_some(arg),
                )?)
            }
        }
        "/new" => {
            ws.id = None;
            u.effort = Effort::Default;
            u.permission = db.preference(p)?.0;
            u.session = false;
            u.recall(std::iter::empty());
            u.last_answer.clear();
            u.last_provider = None;
            u.usage.clear();
            u.clear();
            u.mood = Mood::Idle;
            start(u, p, ws)?;
        }
        "/clear" => u.clear(),
        "/provider" | "/models" | "/setup" if arg.is_empty() => ws.picker(u, p, cmd == "/setup")?,
        "/provider" => {
            let (name, model) = arg
                .split_once(' ')
                .map_or((arg, None), |(v, m)| (v, Some(m.to_string())));
            ws.select(
                u,
                p,
                name.parse().map_err(anyhow::Error::msg)?,
                model,
                setup,
            )?;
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
            ws.provider = None;
            u.model = None;
            start(u, p, ws)?;
            metadata(u, p)?;
            u.notice(format!("{} routing", u.route))
        }
        "/settings" => u.say(format!("{}\n{}", p.path().display(), p.render()?)),
        "/sessions" => {
            let items = db
                .search(arg)?
                .into_iter()
                .filter_map(|line| {
                    let (sid, summary) = line.split_once("  ")?;
                    Some((summary.to_string(), format!("/switch {sid}")))
                })
                .collect();
            u.pick("Session history", items)
        }
        "/usage" => {
            if !arg.is_empty() {
                let name = arg.parse().map_err(anyhow::Error::msg)?;
                let summary = super::native_usage(p, name).await?;
                if name == Provider::Codex {
                    ws.account_report(&summary);
                }
                if name == Provider::Qwen {
                    u.say(summary)
                }
                metadata(u, p)?;
            }
            u.say(super::local_usage(p, &db, ws.id)?)
        }
        "/resume" | "/switch" => {
            if arg.is_empty() && u.recent.is_empty() {
                u.notice("Send a message to start your first conversation");
                return Ok(None);
            }
            let target = if arg.is_empty() {
                if cmd == "/resume" { ws.id } else { None }
            } else {
                Some(
                    arg.parse()
                        .map_err(|_| anyhow::anyhow!("Choose a saved session with Ctrl-R"))?,
                )
            };
            let s = db
                .get(target)
                .map_err(|_| anyhow::anyhow!("Session unavailable · choose another with Ctrl-R"))?;
            if cmd == "/switch" || ws.id != Some(s.id) {
                ws.provider = None;
                u.model = None;
                u.permission = approval::effective(p, &db, Some(&s))?;
            }
            u.effort = s.effort;
            ws.id = Some(s.id);
            u.clear();
            u.last_answer.clear();
            u.usage.clear();
            u.last_provider = None;
            u.session = true;
            u.active = s.provider.map(|v| v.to_string()).unwrap_or_default();
            let tail = db.tail(s.id)?;
            u.recall(tail.iter().filter_map(|r| match &r.event {
                Event::UserMessage(text) => Some(text.clone()),
                _ => None,
            }));
            for r in tail {
                display(u, ws.provider, r.event);
            }
            u.mood = Mood::Idle;
            if ws.provider.is_none()
                && let Some(v) = s.provider
                && p.config.router.mode == Mode::Manual
            {
                ws.provider = Some(v);
            }
            if let Some(v) = ws.provider {
                u.active = format!(
                    "{v} · {}",
                    u.model
                        .as_deref()
                        .or(s.model.as_deref().filter(|_| s.provider == Some(v)))
                        .unwrap_or("Native default")
                );
            }
            if s.status == "paused" {
                review(u, p, ws)?;
                return Ok(None);
            }
            if cmd == "/resume" && s.status != "complete" {
                if ws.candidate(p, &s.current)?.is_none() {
                    ws.picker(u, p, true)?;
                    return Ok(None);
                }
                return Ok(Some(Request {
                    effort: Some(u.effort),
                    permission: u.permission,
                    id: ws.id,
                    autonomous: None,
                    message: None,
                    provider: ws.provider,
                    model: u.model.clone(),
                    reviewed: false,
                    read_only_commands: false,
                }));
            }
            u.notice(if s.status == "complete" {
                "Session loaded · Previous turn completed"
            } else {
                "Session loaded"
            })
        }
        "/status" | "/checkpoint" | "/diff" | "/handoff" | "/context" | "/compact" | "/memory"
        | "/history" => {
            if ws.id.is_none() {
                u.notice(if cmd == "/status" {
                    format!(
                        "{} · {} · {} effort · {} selected files",
                        u.route,
                        u.active,
                        u.effort,
                        p.config.files.len()
                    )
                } else if u.recent.is_empty() {
                    "Send a message to start a conversation".into()
                } else {
                    "Open a conversation with Ctrl-R or send a message".into()
                });
                return Ok(None);
            }
            let mut s = db.get(ws.id)?;
            match cmd {
                "/status" => u.say(s.summary()),
                "/checkpoint" => {
                    let _lock = writer(p)?;
                    s = db.get(ws.id)?;
                    let hash = s.files.approval()?;
                    db.append(&mut s, Event::CheckpointCreated(hash))?;
                    u.say("@ Checkpoint saved")
                }
                "/diff" => u.say(s.changes(true)),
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
                        s = db.get(ws.id)?;
                        db.append(
                            &mut s,
                            Event::Note {
                                category: key.into(),
                                text: text.into(),
                            },
                        )?;
                        u.notice("Note saved");
                    } else {
                        u.say(serde_json::to_string_pretty(&s.memory())?)
                    }
                }
                _ => {
                    let _lock = writer(p)?;
                    s = db.get(ws.id)?;
                    db.append(&mut s, Event::ContextCompacted)?;
                    u.say("@ Context compacted · history retained");
                    u.say(s.context_summary()?);
                }
            }
        }
        _ if cmd.starts_with('/') => bail!("Unknown command · /help"),
        _ => {
            let Some(next) = ws.candidate(p, line)? else {
                u.restore(line);
                ws.picker(u, p, true)?;
                return Ok(None);
            };
            if let Some(id) = ws.id {
                let state = db.get(Some(id))?;
                if state.status == "paused" {
                    u.restore(line);
                    review(u, p, ws)?;
                    return Ok(None);
                }
                if matches!(state.status.as_str(), "running" | "interrupted")
                    || !state.active.is_empty()
                {
                    u.restore(line);
                    u.notice("Review interrupted work before CLI resume --reviewed, or use /new");
                    return Ok(None);
                }
                super::engine::verify(p, &state)?;
            }
            u.message(true, line);
            u.session = true;
            u.active = format!(
                "{next} · {}",
                u.model.as_deref().unwrap_or("Native default")
            );
            return Ok(Some(Request {
                effort: Some(u.effort),
                permission: u.permission,
                id: ws.id,
                autonomous: None,
                message: Some(line.into()),
                // Carry the eligible policy choice through to the existing engine.
                // It rechecks authorization, handoff, native login and cooldown.
                provider: Some(next),
                model: u.model.clone(),
                reviewed: false,
                read_only_commands: false,
            }));
        }
    }
    Ok(None)
}

fn start(u: &mut Screen, p: &Project, ws: &Workspace) -> Result<()> {
    u.refresh();
    if let Some(v) = ws.candidate(p, "")? {
        u.active = format!("{v} · {}", u.model.as_deref().unwrap_or("Native default"));
    } else {
        u.active = "Choose provider".into();
        ws.picker(u, p, true)?;
    }
    Ok(())
}

pub async fn launch(
    mut p: Project,
    load: Option<Uuid>,
    selection: Option<Permission>,
    effort: Option<Effort>,
) -> Result<()> {
    ensure!(
        std::io::stdin().is_terminal() && std::io::stdout().is_terminal(),
        "Interactive terminal required. Use tropical --help for CLI commands."
    );
    let mut u = Screen::default();
    u.permission = open(&p)?.preference(&p)?.0;
    metadata(&mut u, &p)?;
    let mut term = Terminal::start();
    u.active = "Checking sign-ins…".into();
    term.paint(&mut u)?;
    let mut ws = Workspace {
        accounts: setup::scan().await,
        ..Default::default()
    };
    if let Some(session) = load {
        command(
            &format!("/switch {session}"),
            &mut u,
            &mut p,
            &mut ws,
            false,
        )
        .await?;
        if ws.candidate(&p, "")?.is_none() {
            ws.picker(&mut u, &p, true)?;
        }
    } else {
        start(&mut u, &p, &ws)?;
    }
    if let Some(level) = effort {
        if let Some(id) = ws.id {
            super::engine::select_effort(&p, id, level)?;
        }
        u.effort = level;
        u.refresh();
    }
    if let Some(mode) = selection {
        if mode == Permission::Full {
            u.permission = mode
        } else {
            permissions(&mut u, &p, &mut ws, &mode.to_string().to_lowercase())?;
        }
    }
    let (tx, mut events) = mpsc::unbounded_channel();
    let mut busy = None::<(watch::Sender<bool>, tokio::task::JoinHandle<Result<Uuid>>)>;
    loop {
        while let Ok((session, event)) = events.try_recv() {
            ws.id = Some(session);
            display(&mut u, ws.provider, event)
        }
        if busy
            .as_ref()
            .is_some_and(|(_, handle)| handle.is_finished())
        {
            let (_, handle) = busy.take().unwrap();
            let outcome = handle.await?;
            while let Ok((session, event)) = events.try_recv() {
                ws.id = Some(session);
                display(&mut u, ws.provider, event)
            }
            u.preview.clear();
            match outcome {
                Ok(value) => {
                    ws.id = Some(value);
                    if ws.provider.is_some() && open(&p)?.get(ws.id)?.provider != ws.provider {
                        ws.provider = None;
                        u.model = None;
                    }
                    u.mood = Mood::Success;
                    u.notice(if open(&p)?.get(ws.id)?.operation().is_some() {
                        "Turn complete · /approve to review"
                    } else {
                        "Turn complete"
                    })
                }
                Err(e) => {
                    u.mood = Mood::Error;
                    let state = ws.id.and_then(|id| open(&p).ok()?.get(Some(id)).ok());
                    let msg = e.to_string();
                    if msg.contains("subscription check failed")
                        || msg.contains("no eligible provider")
                        || state.as_ref().is_some_and(|s| {
                            s.status == "waiting"
                                || (s.status == "failed"
                                    && s.failures.last() == Some(&Failure::Auth))
                        })
                    {
                        ws.accounts = setup::scan().await;
                        if let Some(s) = &state
                            && s.status == "failed"
                            && s.failures.last() == Some(&Failure::Auth)
                            && let Some(v) = s.provider
                        {
                            ws.accounts.insert(
                                v,
                                Err("Sign-in rejected · sign in through the CLI, then F5"),
                            );
                        }
                        ws.picker(&mut u, &p, true)?;
                        u.notice("Request saved · choose a provider, then /resume");
                    } else if let Some(s) = &state
                        && s.status == "interrupted"
                    {
                        u.notice("Interrupted · review before CLI resume --reviewed, or use /new");
                    } else if let Some(s) = &state
                        && s.status == "failed"
                        && let Some(kind) = s.failures.last()
                    {
                        u.notice(format!(
                            "{kind:?} · try /resume or choose another provider with Ctrl-P"
                        ));
                    } else {
                        u.notice(msg)
                    }
                }
            }
            metadata(&mut u, &p)?;
            if ws.id.is_some()
                && open(&p)?.get(ws.id)?.status == "paused"
                && let Err(e) = review(&mut u, &p, &mut ws)
            {
                u.notice(e.to_string());
            }
        }
        match term.read(&mut u, busy.is_some())? {
            Action::Exit => break,
            Action::Tick => (),
            Action::Cancel => {
                if let Some((cancel, _)) = &busy {
                    let _ = cancel.send(true);
                }
            }
            Action::Refresh(setup) => {
                u.checking();
                term.paint(&mut u)?;
                ws.accounts = setup::scan().await;
                if ws.accounts.get(&Provider::Codex).is_some_and(Result::is_ok)
                    && let Ok(summary) = super::native_usage(&p, Provider::Codex).await
                {
                    ws.account_report(&summary);
                }
                ws.picker(&mut u, &p, setup)?;
            }
            Action::Decision(decision, instructions) => {
                if let Some((id, op, digest)) = ws.review.take() {
                    u.notice("Checking operation…");
                    term.paint(&mut u)?;
                    match approval::decide(&p, id, op, &digest, decision, &instructions).await {
                        Ok(()) => {
                            u.info(if decision == "reject" {
                                "Request rejected"
                            } else {
                                "Operation approved · /changes"
                            });
                            u.notice("Decision saved");
                            if let Err(e) = review(&mut u, &p, &mut ws) {
                                u.notice(e.to_string())
                            }
                        }
                        Err(e) => u.notice(e.to_string()),
                    }
                }
            }
            Action::Confirm => {
                if let Some(mode) = ws.selection.take() {
                    match approval::select(&p, ws.id, mode, true, false) {
                        Ok(()) => {
                            u.permission = mode;
                            u.notice(format!("{mode} enabled"));
                        }
                        Err(e) => u.notice(e.to_string()),
                    }
                } else if let Err(e) = ws.approve(&mut u, &mut p) {
                    u.notice(e.to_string())
                }
            }
            action @ (Action::Submit(_) | Action::Setup(_)) => {
                let setup = matches!(action, Action::Setup(_));
                let (Action::Submit(line) | Action::Setup(line)) = action else {
                    unreachable!()
                };
                ws.pending = None;
                ws.selection = None;
                u.notice("");
                u.mood = Mood::Idle;

                if line == "/exit" {
                    break;
                }
                p = match Project::open() {
                    Ok(project) => project,
                    Err(e) => {
                        if !line.starts_with('/') {
                            u.restore(&line);
                        }
                        u.notice(e.to_string());
                        continue;
                    }
                };
                metadata(&mut u, &p)?;
                if let Some(id) = ws.id
                    && open(&p)?.get(Some(id)).is_err()
                {
                    ws.id = None;
                    u.effort = Effort::Default;
                    u.permission = open(&p)?.preference(&p)?.0;
                    u.last_provider = None;
                    u.last_answer.clear();
                    u.recall(std::iter::empty());
                    u.session = false;
                    u.clear();
                    if !line.starts_with('/') {
                        u.restore(&line);
                    }
                    u.notice(
                        "Saved session unavailable · Ctrl-R to switch or send again for a new chat",
                    );
                    continue;
                }
                match command(&line, &mut u, &mut p, &mut ws, setup).await {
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
                    Err(e) => {
                        if !line.starts_with('/') {
                            u.restore(&line)
                        }
                        u.notice(e.to_string())
                    }
                }
            }
        }
    }
    Ok(())
}
