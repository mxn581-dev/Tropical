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

pub fn select_effort(p: &Project, id: Uuid, level: Effort) -> Result<()> {
    let mut db = open(p)?;
    let _lock = writer(p)?;
    let mut state = db.get(Some(id))?;
    if state.effort != level {
        db.append(&mut state, E::EffortSelected(level))?;
    }
    Ok(())
}

pub struct Request {
    pub effort: Option<Effort>,
    pub permission: Permission,
    pub id: Option<Uuid>,
    pub autonomous: Option<bool>,
    pub model: Option<String>,
    pub message: Option<String>,
    pub provider: Option<Provider>,
    pub reviewed: bool,
    pub read_only_commands: bool,
}
pub fn policy(p: &Project) -> Result<String> {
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
        } else if s.autonomous.is_some()
            && (!c.automation.providers.contains(&candidate)
                || !tropical_providers::supports_unattended(candidate))
        {
            "outside unattended policy"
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
    if let Some(model) = &req.model {
        ensure!(
            req.provider
                .and_then(|v| p.config.providers.get(&v))
                .is_some_and(|a| a.models.contains(model)),
            "model outside provider allowlist"
        );
    }
    let started = std::time::Instant::now();
    let mut db = open(p)?;
    let _guard = writer(p)?;
    let (_, trusted) = db.preference(p)?;
    ensure!(
        req.permission <= Permission::Ask || trusted,
        "workspace trust required · tropical trust"
    );
    ensure!(
        !req.read_only_commands || req.permission != Permission::Plan,
        "Plan forbids command follow-ups"
    );
    db.prune_except(p.config.retention_days, req.id)?;
    let mut state = if let Some(id) = req.id {
        let mut s = db.get(Some(id))?;
        ensure!(
            s.permissions.writing.is_none(),
            "interrupted write · tropical recover first"
        );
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
            s.status != "paused" && s.permissions.pending.is_none(),
            "approval pending · tropical review first"
        );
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
        db.append_batch(
            &mut s,
            std::iter::once(E::SessionStarted).chain(
                req.autonomous
                    .map(|overnight| E::AutomationStarted { overnight }),
            ),
        )?;
        report(s.id, &E::SessionStarted);
        s
    };
    if req.id.is_some()
        && state.autonomous.is_none()
        && let Some(overnight) = req.autonomous
    {
        db.append(&mut state, E::AutomationStarted { overnight })?;
    }
    let effort = req.effort.filter(|level| *level != state.effort);
    db.append_batch(
        &mut state,
        std::iter::once(E::Permissions(req.permission)).chain(effort.map(E::EffortSelected)),
    )?;
    report(state.id, &E::EffortSelected(state.effort));
    report(state.id, &E::Permissions(req.permission));
    if let Some(ref task) = req.message {
        ensure!(
            !task.trim().is_empty() && task.len() <= 8192,
            "invalid message"
        );
        let task = clean(task);
        ensure!(!task.trim().is_empty(), "empty message after filtering");
        db.append(&mut state, E::UserMessage(task))?;
    }
    let mut limits = Limits {
        started,
        retries: 0,
    };
    let initial_runs = state.runs.len();
    let unattended = state.autonomous.is_some();
    let mut verification = None;
    let outcome = drive(
        p,
        req,
        cancel,
        &mut db,
        &mut state,
        &mut |id, event| {
            if let E::Verification(result) = event {
                verification = Some(result.clone());
            }
            report(id, event)
        },
        &mut limits,
    )
    .await;
    if unattended {
        let retries = limits.retries;
        let runs = &state.runs[initial_runs..];
        let switches = runs.windows(2).filter(|w| w[0] != w[1]).count();
        let status = match &outcome {
            Ok(_) => "complete".into(),
            Err(e) => format!("stopped · {}", clean(&e.to_string())),
        };
        let verification = verification
            .as_deref()
            .unwrap_or("no verification this invocation");
        let summary = E::CompletionReport(format!(
            "{} · {status} · {} attempts · {switches} switches · {retries} retries · {}s · {verification} · {} proposals · review with tropical diff {} · resume with tropical resume {}",
            state.id,
            runs.len(),
            started.elapsed().as_secs(),
            state.files.proposed.len(),
            state.id,
            state.id
        ));
        let checkpoint = E::CheckpointCreated(state.files.approval()?);
        db.append_batch(&mut state, [checkpoint, summary.clone()])?;
        report(state.id, &summary);
    }
    outcome
}

struct Limits {
    started: std::time::Instant,
    retries: u8,
}
async fn drive(
    p: &Project,
    req: Request,
    cancel: watch::Receiver<bool>,
    db: &mut Store,
    state: &mut State,
    report: &mut impl FnMut(Uuid, &E),
    limits: &mut Limits,
) -> Result<Uuid> {
    let auto = state.autonomous.map(|_| &p.config.automation);
    let budget = state.autonomous.map(|overnight| {
        Duration::from_secs(if overnight {
            p.config.automation.overnight_seconds
        } else {
            p.config.automation.max_seconds
        })
    });
    let remaining = || -> Result<Duration> {
        let left = budget
            .unwrap_or(Duration::MAX)
            .saturating_sub(limits.started.elapsed());
        ensure!(!left.is_zero(), "runtime budget exhausted");
        Ok(left)
    };
    let retries = &mut limits.retries;
    let mut turns = 0u8;
    if let Some(a) = auto {
        ensure!(
            !req.read_only_commands && p.config.files.iter().all(|path| a.allows(path)),
            "outside automation directory or command policy"
        );
    }
    let mut again = None;
    let mut seen = BTreeSet::new();
    let config = &p.config;
    let mut first = true;
    loop {
        ensure!(!*cancel.borrow(), "cancelled");
        ensure!(
            Project::open()?.render()? == p.render()?,
            "project policy changed, stopping"
        );
        verify(p, state)?;
        if !first || (req.id.is_some() && req.message.is_none()) {
            state.run = Uuid::new_v4();
        }
        remaining()?;
        let explicit = if first { req.provider } else { again.take() };
        if let Some(repeat) = explicit
            && !first
        {
            seen.remove(&repeat);
        }
        let Some(next) = choose(
            p,
            db,
            state,
            &seen,
            explicit,
            auto.is_none()
                && first
                && req.id.is_some()
                && explicit.is_some()
                && req.message.is_none(),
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
            db.append(state, checkpoint.clone())?;
            report(state.id, &checkpoint);
        }
        let mut cancel_login = cancel.clone();
        let login = tokio::select! {
            _=cancel_login.wait_for(|c|*c)=>bail!("cancelled"),
            _=tokio::time::sleep(remaining()?.min(Duration::from_secs(86400)))=>bail!("runtime budget exhausted"),
            login=tropical_providers::check_login(next,&exe)=>login,
        };
        if let Err(e) = login {
            db.append(
                state,
                E::Route(format!("blocked {next}: native login or API override")),
            )?;
            bail!("{next} subscription check failed: {e}");
        }
        ensure!(!*cancel.borrow(), "cancelled");
        ensure!(
            Project::open()?.render()? == p.render()?,
            "project policy changed, stopping"
        );
        verify(p, state)?;
        let mut prompt = state.prompt(req.read_only_commands)?;
        if let Some(a) = auto
            && req.permission != Permission::Plan
        {
            let instruction = if a.commands.contains(&Category::Propose) {
                " For incremental work include tropical_more:true in the JSON only when further edits are needed. Otherwise finish now."
            } else {
                " Inspection only. No changes or proposals. Reply in prose."
            };
            prompt.insert_str(prompt.find('\n').unwrap_or(0), instruction);
        }
        if req.permission != Permission::Plan && !req.read_only_commands {
            let tasks = serde_json::to_string(&config.automation.tasks)?;
            prompt.insert_str(prompt.find('\n').unwrap_or(0),&format!(" Never use native tools. To request one isolated operation, include tropical_command (literal argv array, no shell syntax) or tropical_get (HTTPS URL) in the JSON. Commands see only selected files in /work. Workspace tasks: {tasks}. Approval may be required."));
        }
        let prior = state.files.proposed.clone();
        let scratch = state.files.stage()?;
        let job = Job {
            exe: &exe,
            effort: state.effort,
            cwd: scratch.path(),
            prompt: &prompt,
            unattended: auto.is_some(),
            allow_reported_commands: req.read_only_commands,
            review_scratch: req.permission == Permission::Ask && auto.is_none(),
            model: req.model.as_deref().filter(|_| req.provider == Some(next)),
            timeout: Duration::from_secs(config.timeout_seconds).min(remaining()?),
            cancel: cancel.clone(),
        };
        let change = E::ProviderChanged(next);
        db.append_batch(
            state,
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
            db.append(state, event.clone())?;
            report(state.id, &event);
            Ok(())
        })
        .await;
        let stream = match result {
            Ok(s) => s,
            Err(e) => {
                db.append(state, E::SessionInterrupted)?;
                return Err(e);
            }
        };
        let uncertain = !state.active.is_empty()
            || (auto.is_some() && stream.failure == Some(Failure::Denied))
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
        let mut native_files = state.files.clone();
        let mut collect = state.files.collect(
            scratch.path(),
            config,
            if stream.completed && stream.failure.is_none() && !uncertain {
                &response
            } else {
                ""
            },
        );
        let mut operation = None;
        if stream.completed && stream.failure.is_none() && !uncertain {
            match Operation::request(&response) {
                Ok(op) => operation = op,
                Err(err) => collect = Err(err),
            }
        }
        let changed = state.files.proposed != prior;
        if (req.permission != Permission::Ask || auto.is_some() || req.read_only_commands)
            && (native_files.collect(scratch.path(), config, "").is_err()
                || native_files.proposed != prior)
        {
            collect = Err(anyhow::anyhow!(
                "unexpected native scratch edit · reconciliation required"
            ));
        }
        if (changed || operation.is_some() || response.contains("\"tropical_files\""))
            && (req.permission == Permission::Plan || req.read_only_commands)
        {
            collect = Err(anyhow::anyhow!("read-only turn · operation denied"));
        }
        if collect.is_err() {
            state.files.proposed.clone_from(&prior);
        }
        if let (Some(op), Some(a)) = (&operation, auto) {
            let formats = matches!(op,Operation::Command(argv) if a.tasks.iter().any(|t|t.argv==*argv && t.category==TaskKind::Format));
            if !a.commands.contains(&Category::Verify)
                || (formats && !a.commands.contains(&Category::Propose))
            {
                collect = Err(anyhow::anyhow!("operation outside automation policy"));
            }
        }
        if changed && auto.is_some_and(|a| !a.commands.contains(&Category::Propose)) {
            state.files.proposed.clone_from(&prior);
            collect = Err(anyhow::anyhow!("proposal outside automation policy"));
        }
        let verified = verify(p, state).and_then(|_| {
            ensure!(
                Project::open()?.render()? == p.render()?,
                "project policy changed, stopping"
            );
            Ok(())
        });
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
        let mut more = false;
        let mut failed_check = false;
        let expired = remaining().is_err() || *cancel.borrow();
        if let Some(a) = auto
            && !interrupted
            && stream.failure.is_none()
        {
            turns += 1;
            let trimmed = response.trim();
            let payload = trimmed
                .strip_prefix("```json")
                .and_then(|t| t.strip_suffix("```"))
                .unwrap_or(trimmed);
            more = serde_json::from_str::<serde_json::Value>(payload)
                .is_ok_and(|v| v["tropical_more"] == true);
            let (passed, summary) = a.verify(&state.files);
            failed_check = !passed;
            events.push(E::Verification(summary));
            if turns.is_multiple_of(a.checkpoint_every) {
                events.push(E::CheckpointCreated(state.files.approval()?));
            }
        }
        let process = !interrupted
            && stream.failure.is_none()
            && !failed_check
            && !expired
            && (operation.is_some() || changed)
            && !auto.is_some_and(|a| changed && a.stop_on.contains(&Stop::Proposal));
        let requested = process && operation.is_some();
        if requested && let Some(op) = operation {
            events.push(E::ApprovalPending(op));
        }
        events.push(if interrupted {
            E::SessionInterrupted
        } else if stream.failure.is_some() {
            E::CheckpointCreated(state.files.approval()?)
        } else if requested {
            E::Paused
        } else if more || failed_check || expired || process {
            E::Progress
        } else {
            E::TaskCompleted
        });
        db.append_batch(state, events.iter().cloned())?;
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
        ensure!(!expired, "runtime exhausted or cancelled");
        ensure!(!failed_check, "required verification failed");
        if process {
            crate::approval::finish(
                p,
                db,
                state,
                &prior,
                remaining()?.min(Duration::from_secs(config.timeout_seconds)),
                cancel.clone(),
                report,
            )
            .await?;
            ensure!(!*cancel.borrow(), "cancelled");
            remaining()?;
            if more && requested {
                db.append(state, E::Progress)?;
            }
            if !more {
                db.append(state, E::TaskCompleted)?;
                report(state.id, &E::TaskCompleted);
            }
        }
        if let Some(a) = auto {
            if changed && a.stop_on.contains(&Stop::Proposal) && (more || stream.failure.is_some())
            {
                bail!("proposal stop condition");
            }
            if more {
                ensure!(changed, "no progress");
                ensure!(turns < a.max_turns, "turn budget exhausted");
                again = Some(next);
                continue;
            }
            if stream.failure == Some(Failure::Outage)
                && response.is_empty()
                && !changed
                && *retries < a.max_retries
                && !a.stop_on.contains(&Stop::Outage)
            {
                *retries += 1;
                again = Some(next);
                let mut waiting = cancel.clone();
                tokio::select! {
                    _=waiting.wait_for(|v|*v)=>bail!("cancelled"),
                    _=tokio::time::sleep(remaining()?.min(Duration::from_millis(250 * *retries as u64)))=>()
                }
                continue;
            }
        }
        if let Some(kind) = stream.failure {
            let router = &config.router;
            if kind.exhausted()
                && auto.is_none_or(|a| {
                    !a.stop_on.contains(&Stop::Quota) && seen.len() <= a.max_switches as usize
                })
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
