use anyhow::{Context, Result, bail, ensure};
use std::{collections::BTreeSet, fs::File, time::Duration};
use tokio::sync::watch;
use tropical_core::{Event as E, *};
use tropical_providers::{Job, Native, execute, locate};
use uuid::Uuid;

pub fn writer(p: &Project) -> Result<File> {
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(p.dir.join("writer"))?;
    file.try_lock()
        .context("another Tropical writer owns this project")?;
    Ok(file)
}
pub fn open(p: &Project) -> Result<Store> {
    p.prepare()?;
    Store::open(&p.dir.join("sessions.sqlite"))
}

pub struct Request {
    pub id: Option<Uuid>,
    pub message: Option<String>,
    pub provider: Option<Provider>,
    pub reviewed: bool,
    pub read_only_commands: bool,
}
fn policy(p: &Project) -> Result<String> {
    let c = &p.config;
    Ok(serde_json::to_string(&(
        &c.files,
        &c.exclude,
        &c.constraints,
    ))?)
}
pub fn verify(p: &Project, s: &State) -> Result<()> {
    ensure!(
        policy(p)? == s.policy,
        "file sharing policy changed, start a fresh session"
    );
    let current = Files::capture(&p.root, &p.config)?;
    ensure!(
        current.base == s.files.base,
        "selected files changed, reconcile before proceeding"
    );
    Ok(())
}
pub fn may_share(c: &Config, s: &State, next: Provider) -> bool {
    let consent = |v| {
        c.providers
            .get(v)
            .is_some_and(|a| a.enabled && a.subscription_confirmed && a.share_handoff)
    };
    s.runs
        .iter()
        .all(|v| *v == next || (consent(&next) && consent(v)))
}
fn choose(
    p: &Project,
    db: &mut Store,
    s: &mut State,
    seen: &BTreeSet<Provider>,
    explicit: Option<Provider>,
    retry: bool,
) -> Result<Option<Provider>> {
    let c = &p.config;
    let mut headroom = std::collections::BTreeMap::new();
    for p in ALL {
        if db.cooldown(p)?.is_some() {
            headroom.insert(p, 0);
        } else if let Some(percent) = db.headroom(p)? {
            headroom.insert(p, percent);
        }
    }
    let mut order = c.router.order(&s.current, db.previous()?, &headroom);
    if let Some(one) = explicit {
        order = vec![one]
    }
    db.append(
        s,
        E::Route(format!(
            "order {order:?}, policy {:?}, explicit {explicit:?}, reported headroom and cooldowns {headroom:?}",
            c.router.mode
        )),
    )?;
    for candidate in order {
        let access = c.providers.get(&candidate);
        let reason = if seen.contains(&candidate) {
            "already tried"
        } else if !access.is_some_and(|a| a.enabled && a.subscription_confirmed) {
            "authorization or subscription unconfirmed"
        } else if !may_share(c, s, candidate) {
            "cross-provider sharing disabled"
        } else if db
            .cooldown(candidate)?
            .is_some_and(|until| until.is_some() || !retry)
            || db.headroom(candidate)? == Some(0)
        {
            "cooldown"
        } else if locate(candidate).is_none() {
            db.append(s, E::ProviderUnavailable(candidate))?;
            "not installed"
        } else {
            db.append(
                s,
                E::Route(format!("selected {candidate} via {:?}", c.router.mode)),
            )?;
            return Ok(Some(candidate));
        };
        db.append(s, E::Route(format!("skipped {candidate}: {reason}")))?;
    }
    Ok(None)
}
pub async fn run(
    p: &Project,
    req: Request,
    cancel: watch::Receiver<bool>,
    mut report: impl FnMut(Uuid, &E),
) -> Result<Uuid> {
    ensure!(
        !req.read_only_commands
            || (req.id.is_some() && req.provider == Some(Provider::Codex) && req.message.is_some()),
        "read-only commands require an explicit codex selection and message"
    );
    let mut db = open(p)?;
    let _guard = writer(p)?;
    db.prune_except(p.config.retention_days, req.id)?;
    let mut state = if let Some(id) = req.id {
        let mut s = db.get(Some(id))?;
        verify(p, &s)?;
        ensure!(
            !req.read_only_commands || (s.status == "complete" && s.files.proposed.is_empty()),
            "native command follow-up requires a completed session with no unapproved proposals"
        );
        if matches!(s.status.as_str(), "running" | "interrupted") || !s.active.is_empty() {
            if s.status == "running" {
                db.append(&mut s, E::SessionInterrupted)?;
            }
            ensure!(
                req.reviewed,
                "interrupted run. Inspect history and verify external effects before --reviewed"
            );
            s.active.clear();
            db.append(
                &mut s,
                E::Note {
                    category: "reconciliation".into(),
                    text: "User reviewed prior run. No operation replay authorized.".into(),
                },
            )?;
        }
        ensure!(
            s.status != "complete" || req.message.is_some(),
            "already complete. Use --message for a new turn"
        );
        if req.message.is_some() {
            s.task = Uuid::new_v4();
            s.run = Uuid::new_v4()
        }
        s
    } else {
        let objective = clean(req.message.as_deref().context("missing task")?);
        ensure!(
            !objective.trim().is_empty() && objective.len() <= 8192,
            "task must contain 1–8192 bytes"
        );
        let mut s = State::new(
            objective,
            p.config.constraints.clone(),
            Files::capture(&p.root, &p.config)?,
            policy(p)?,
        );
        db.append(&mut s, E::SessionStarted)?;
        report(s.id, &E::SessionStarted);
        s
    };
    if let Some(ref task) = req.message {
        ensure!(
            !task.trim().is_empty() && task.len() <= 8192,
            "invalid message"
        );
        let task = clean(task);
        ensure!(!task.trim().is_empty(), "empty message after filtering");
        db.append(&mut state, E::UserMessage(task))?;
    }
    let mut seen = BTreeSet::new();
    let config = &p.config;
    let mut first = true;
    loop {
        ensure!(!*cancel.borrow(), "cancelled");
        ensure!(
            Project::open()?.render()? == p.render()?,
            "project policy changed, stopping"
        );
        verify(p, &state)?;
        if !first || (req.id.is_some() && req.message.is_none()) {
            state.run = Uuid::new_v4();
        }
        let explicit = if first { req.provider } else { None };
        let Some(next) = choose(
            p,
            &mut db,
            &mut state,
            &seen,
            explicit,
            first && req.id.is_some() && explicit.is_some() && req.message.is_none(),
        )?
        else {
            bail!(
                "session {} saved, no eligible provider. See config and export",
                state.id
            )
        };
        seen.insert(next);
        first = false;
        let exe = locate(next).context("executable disappeared")?;
        if state.provider.is_some_and(|old| old != next) && explicit.is_some() {
            let checkpoint = E::CheckpointCreated(state.files.approval()?);
            db.append(&mut state, checkpoint.clone())?;
            report(state.id, &checkpoint);
        }
        let mut cancel_login = cancel.clone();
        let login = tokio::select! {
            _=cancel_login.wait_for(|c|*c)=>bail!("cancelled"),
            login=tropical_providers::check_login(next,&exe)=>login,
        };
        if let Err(e) = login {
            db.append(
                &mut state,
                E::Route(format!("blocked {next}: native login or API override")),
            )?;
            bail!("{next} subscription check failed: {e}");
        }
        ensure!(!*cancel.borrow(), "cancelled");
        ensure!(
            Project::open()?.render()? == p.render()?,
            "project policy changed, stopping"
        );
        verify(p, &state)?;
        let prompt = state.prompt(req.read_only_commands)?;
        let prior = state.files.proposed.clone();
        let scratch = state.files.stage()?;
        let job = Job {
            exe: &exe,
            cwd: scratch.path(),
            prompt: &prompt,
            timeout: Duration::from_secs(config.timeout_seconds),
            cancel: cancel.clone(),
        };
        let change = E::ProviderChanged(next);
        db.append_batch(
            &mut state,
            std::iter::once(change.clone())
                .chain(req.read_only_commands.then_some(E::ReadOnlyCommandsAllowed)),
        )?;
        report(state.id, &change);
        let mut response = String::new();
        let result = execute(&Native(next), job, |event| {
            if matches!(event, E::AssistantDelta(_)) {
                report(state.id, &event);
                return Ok(());
            }
            if let E::AssistantMessage(text) = &event {
                response.clear();
                response.push_str(text)
            }
            if matches!(event, E::ToolCompleted(_)) {
                // Snapshot finished writes in the same transaction as the tool result.
                state.files.collect(scratch.path(), config, "")?;
            }
            db.append(&mut state, event.clone())?;
            report(state.id, &event);
            Ok(())
        })
        .await;
        let stream = match result {
            Ok(s) => s,
            Err(e) => {
                db.append(&mut state, E::SessionInterrupted)?;
                return Err(e);
            }
        };
        let uncertain = !state.active.is_empty()
            || matches!(
                stream.failure,
                Some(
                    Failure::Timeout
                        | Failure::Cancelled
                        | Failure::Crash
                        | Failure::Unknown
                        | Failure::Malformed
                        | Failure::Network
                )
            );
        let collect = state.files.collect(
            scratch.path(),
            config,
            if stream.completed && stream.failure.is_none() && !uncertain {
                &response
            } else {
                ""
            },
        );
        let verified = verify(p, &state);
        // There must be no crash window in which an uncertain failure looks
        // retryable or a quota checkpoint lacks its cooldown.
        let interrupted = uncertain || collect.is_err() || verified.is_err();
        let mut events = Vec::new();
        for path in prior.keys() {
            if !state.files.proposed.contains_key(path) {
                events.push(E::ProposalWithdrawn(path.clone()));
            }
        }
        for (path, text) in &state.files.proposed {
            if prior.get(path) != Some(text) {
                events.push(E::FileModified(path.clone()));
            }
        }
        if state.files.proposed != prior {
            events.push(E::ProposedDiff(state.files.diff()));
        }
        if let Some(kind) = stream.failure {
            if kind.exhausted() {
                events.push(E::QuotaExhausted {
                    kind,
                    reset: stream.reset,
                });
            }
            events.push(E::TaskFailed(kind));
        }
        events.push(if interrupted {
            E::SessionInterrupted
        } else if stream.failure.is_some() {
            E::CheckpointCreated(state.files.approval()?)
        } else {
            E::TaskCompleted
        });
        db.append_batch(&mut state, events.iter().cloned())?;
        for event in &events {
            if !matches!(event, E::ProposedDiff(_)) {
                report(state.id, event);
            }
        }
        if interrupted {
            collect?;
            verified?;
            bail!(
                "session {} interrupted ({:?}), inspect before resuming",
                state.id,
                stream.failure
            )
        }
        if let Some(kind) = stream.failure {
            let router = &config.router;
            if kind.exhausted()
                && !req.read_only_commands
                && router.automatic_failover
                && router.mode != Mode::Manual
                && seen.len() <= router.max_switches as usize
            {
                continue;
            }
            bail!("session {} saved after {kind:?}", state.id)
        }
        return Ok(state.id);
    }
}
