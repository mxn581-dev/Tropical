use crate::engine::{open, verify, writer};
use anyhow::{Context, Result, bail, ensure};
use std::time::Duration;
use tokio::sync::watch;
use tropical_core::{Event as E, *};
use uuid::Uuid;

pub fn effective(p: &Project, db: &Store, state: Option<&State>) -> Result<Permission> {
    let (default, _) = db.preference(p)?;
    Ok(state.map_or(default, |s| default.min(s.permissions.mode.ordinary())))
}

pub fn select(
    p: &Project,
    id: Option<Uuid>,
    mode: Permission,
    trust: bool,
    reset: bool,
) -> Result<()> {
    let mut db = open(p)?;
    let _lock = writer(p)?;
    ensure!(Project::open()?.render()? == p.render()?, "policy changed");
    let (prior, trusted) = db.preference(p)?;
    db.prefer(
        p,
        if mode == Permission::Full {
            prior
        } else {
            mode
        },
        trust || trusted,
        reset,
    )?;
    if let Some(id) = id {
        let mut s = db.get(Some(id))?;
        db.append(&mut s, E::Permissions(mode))?;
    }
    Ok(())
}

fn eligible(p: &Project, db: &Store, s: &State, op: &Operation) -> Result<()> {
    ensure!(
        matches!(s.status.as_str(), "complete" | "ready" | "paused")
            && s.active.is_empty()
            && s.permissions.writing.is_none(),
        "incomplete or interrupted task · review before approving"
    );
    ensure!(s.permissions.mode != Permission::Plan, "Plan is read-only");
    ensure!(
        Project::open()?.render()? == p.render()?,
        "project policy changed"
    );
    verify(p, s)?;
    let author = s.author(op).context("unknown provider")?;
    ensure!(
        p.config
            .providers
            .get(&author)
            .is_some_and(|a| a.enabled && a.subscription_confirmed)
            && crate::engine::may_share(&p.config, s, author),
        "provider access revoked"
    );
    if !matches!(op, Operation::Edit(_)) {
        ensure!(
            db.cooldown(author)?.is_none() && db.headroom(author)? != Some(0),
            "provider cooldown"
        );
    }
    if s.permissions.mode == Permission::Auto {
        ensure!(
            p.config
                .files
                .iter()
                .all(|path| p.config.automation.allows(path))
                && p.config.automation.verify(&s.files).0,
            "outside Auto directory or verification policy"
        );
    }
    if s.autonomous.is_some() {
        let a = &p.config.automation;
        ensure!(
            a.providers.contains(&author)
                && tropical_providers::supports_unattended(author)
                && p.config.files.iter().all(|path| a.allows(path))
                && a.verify(&s.files).0,
            "automation policy or verification failed"
        );
    }
    Ok(())
}

fn protected(p: &Project, s: &State, path: &str) -> bool {
    let old = &s.files.base[path];
    let new = &s.files.proposed[path];
    let destructive = old.as_ref().is_some_and(|text| {
        !text.is_empty() && (new.trim().is_empty() || new.len() < text.len() / 2)
    });
    destructive
        || !(s
            .permissions
            .revisions
            .iter()
            .any(|r| r.path == path && &r.after == old)
            || s.files.pristine(&p.root, path))
}

fn permitted(p: &Project, db: &Store, s: &State, op: &Operation) -> Result<bool> {
    let mode = s.permissions.mode;
    if mode == Permission::Plan || op.destructive() {
        return Ok(false);
    }
    let (_, trusted) = db.preference(p)?;
    let rule = trusted && db.approved(s.id, &s.rule(p, op)?)?;
    Ok(match op {
        Operation::Edit(path) => {
            !protected(p, s, path) && (rule || (trusted && mode >= Permission::AutoEdit))
        }
        Operation::Command(args) => {
            rule || (trusted
                && (mode == Permission::Full
                    || (mode == Permission::Auto
                        && p.config.automation.tasks.iter().any(|t| t.argv == *args))))
        }
        Operation::Get(_) => rule,
    })
}

fn write(p: &Project, db: &mut Store, s: &mut State, rev: Revision) -> Result<()> {
    let done = if rev.undo {
        E::Reverted(rev.path.clone())
    } else {
        E::Applied(rev.path.clone())
    };
    db.append_batch(
        s,
        [
            E::CheckpointCreated(s.files.approval()?),
            E::WritePrepared(rev.clone()),
        ],
    )?;
    Files::replace(&p.root, &p.config, &rev)?;
    db.append(s, done)
}

fn apply(p: &Project, db: &mut Store, s: &mut State, path: &str) -> Result<()> {
    eligible(p, db, s, &Operation::Edit(path.into()))?;
    ensure!(
        s.permissions.pending.is_none(),
        "decide the pending operation first"
    );
    let rev = Revision {
        path: path.into(),
        before: s.files.base[path].clone(),
        after: Some(s.files.proposed.get(path).context("no proposal")?.clone()),
        undo: false,
    };
    write(p, db, s, rev)
}

pub fn recover(
    p: &Project,
    id: Option<Uuid>,
    undo: bool,
    all: bool,
    path: Option<&str>,
) -> Result<String> {
    let mut db = open(p)?;
    let _guard = writer(p)?;
    let mut s = db.get(id)?;
    ensure!(
        s.policy == crate::engine::policy(p)?,
        "selected file policy changed"
    );
    if let Some(rev) = s.permissions.writing.clone() {
        let current = Files::selected(&p.root, &p.config, &rev.path)?;
        let event = if current == rev.before {
            E::WriteAborted
        } else if current == rev.after {
            if rev.undo {
                E::Reverted(rev.path)
            } else {
                E::Applied(rev.path)
            }
        } else {
            bail!("conflicting edit · keep local work and reconcile manually")
        };
        db.append(&mut s, event)?;
    }
    if !undo {
        return Ok("Write journal reconciled".into());
    }
    ensure!(
        effective(p, &db, Some(&s))? != Permission::Plan,
        "Plan is read-only"
    );
    ensure!(
        s.active.is_empty()
            && !matches!(s.status.as_str(), "running" | "interrupted")
            && s.permissions.pending.is_none(),
        "review interrupted work or pending operation first"
    );
    let mut count = 0;
    while let Some(rev) = s
        .permissions
        .revisions
        .iter()
        .rev()
        .find(|r| path.is_none_or(|name| name == r.path))
        .cloned()
    {
        ensure!(
            !s.files.proposed.contains_key(&rev.path)
                && Files::selected(&p.root, &p.config, &rev.path)? == rev.after,
            "conflicting changes to {} · refusing overwrite",
            rev.path
        );
        write(
            p,
            &mut db,
            &mut s,
            Revision {
                path: rev.path,
                before: rev.after,
                after: rev.before,
                undo: true,
            },
        )?;
        count += 1;
        if !all {
            break;
        }
    }
    Ok(format!("Restored {count} Tropical edit(s)"))
}

pub fn review(p: &Project, s: &State, op: &Operation) -> Result<String> {
    let reason = match op {
        _ if op.destructive() => "Destructive operation · isolated snapshot · allow once only",
        Operation::Edit(path) if protected(p, s, path) => {
            "Dirty, unverified or destructive replacement · allow once only"
        }
        Operation::Edit(_) => "Workspace write needs your approval",
        Operation::Get(_) => "Network access · HTTPS GET without redirects",
        Operation::Command(_) => {
            "Command requires approval · may execute arbitrary code in isolation"
        }
    };
    let cwd = match op {
        Operation::Edit(_) => "workspace",
        Operation::Command(_) => "/work (isolated snapshot)",
        Operation::Get(_) => "empty temporary directory",
    };
    let targets = match op {
        Operation::Edit(path) => path.to_owned(),
        Operation::Get(_) => "none".to_owned(),
        _ => p.config.files.join(", "),
    };
    let action = match op {
        Operation::Command(args) => format!("Execute   {}", serde_json::to_string(args)?),
        Operation::Get(url) => format!("GET   {url}"),
        Operation::Edit(path) if s.files.base[path].is_none() => format!("Create   {path}"),
        Operation::Edit(path) => format!("Replace   {path}"),
    };
    let diff = if let Operation::Edit(path) = op {
        Revision {
            path: path.clone(),
            before: s.files.base[path].clone(),
            after: Some(s.files.proposed[path].clone()),
            undo: false,
        }
        .diff()
    } else {
        s.files.diff()
    };
    Ok(format!(
        "{} · {}\n{}\nProject   {}\nDirectory   {cwd}\nTargets   {targets}\n{action}\n{}",
        s.author(op).context("missing provider")?,
        s.permissions.mode,
        reason,
        p.root.display(),
        diff
    ))
}

async fn execute(
    p: &Project,
    db: &mut Store,
    s: &mut State,
    op: &Operation,
    timeout: Duration,
    cancel: watch::Receiver<bool>,
) -> Result<()> {
    eligible(p, db, s, op)?;
    let label = match op {
        Operation::Command(args) => args.join(" "),
        Operation::Get(_) => "HTTPS GET".into(),
        _ => bail!("not executable"),
    };
    db.append_batch(
        s,
        [
            E::CheckpointCreated(s.files.approval()?),
            E::OperationStarted,
        ],
    )?;
    let result = crate::runner::execute(p, s, op, timeout, cancel).await;
    let mut events = vec![E::ToolCompleted("local operation".into())];
    let mut files = match result {
        Err(err) => {
            events.push(E::OperationFinished(format!("{label} failed")));
            events.push(E::SessionInterrupted);
            db.append_batch(s, events)?;
            return Err(err);
        }
        Ok(files) => files,
    };
    events.push(E::OperationFinished(format!("{label} passed")));
    events.push(E::CommandExecuted(format!("{label} [exit 0]")));
    if files.proposed != s.files.proposed {
        for (name, text) in &files.proposed {
            if s.files.proposed.get(name) != Some(text) {
                events.push(E::FileModified(name.clone()));
            }
        }
        for name in s.files.proposed.keys() {
            if !files.proposed.contains_key(name) {
                events.push(E::ProposalWithdrawn(name.clone()));
            }
        }
        events.push(E::ProposedDiff(files.diff()));
        std::mem::swap(&mut s.files, &mut files);
    }
    db.append_batch(s, events)?;
    verify(p, s)?;
    Ok(())
}

// Called only after successful transport, terminal validation and local checks.
// Never auto-apply proposals carried in from a previous turn or provider.
pub async fn finish(
    p: &Project,
    db: &mut Store,
    s: &mut State,
    prior: &std::collections::BTreeMap<String, String>,
    timeout: Duration,
    cancel: watch::Receiver<bool>,
    report: &mut impl FnMut(Uuid, &E),
) -> Result<()> {
    let started = std::time::Instant::now();
    if let Some(op) = s.permissions.pending.clone() {
        if !permitted(p, db, s, &op)? {
            return pause(db, s);
        }
        execute(p, db, s, &op, timeout, cancel.clone()).await?;
        report(
            s.id,
            &E::CommandExecuted(s.commands.last().unwrap().clone()),
        );
    }
    if s.autonomous.is_some() || s.permissions.mode == Permission::Auto {
        ensure!(
            p.config.automation.verify(&s.files).0,
            "required verification failed after operation"
        );
    }
    for path in s.files.proposed.clone().keys() {
        if prior.contains_key(path) {
            continue;
        }
        let op = Operation::Edit(path.clone());
        if permitted(p, db, s, &op)? {
            ensure!(
                !*cancel.borrow() && started.elapsed() < timeout,
                "cancelled or runtime exhausted"
            );
            apply(p, db, s, path)?;
            report(s.id, &E::Applied(path.clone()));
        }
    }
    if !s.files.proposed.is_empty() && s.permissions.mode >= Permission::AutoEdit {
        return pause(db, s);
    }
    Ok(())
}
fn pause(db: &mut Store, s: &mut State) -> Result<()> {
    db.append_batch(s, [E::CheckpointCreated(s.files.approval()?), E::Paused])?;
    bail!(
        "Approval required · checkpoint saved · /approve or tropical review {}",
        s.id
    )
}

pub async fn decide(
    p: &Project,
    id: Uuid,
    op: Operation,
    key: &str,
    decision: &str,
    instructions: &str,
) -> Result<()> {
    let mut db = open(p)?;
    let _guard = writer(p)?;
    let mut s = db.get(Some(id))?;
    ensure!(
        s.operation().as_ref() == Some(&op)
            || matches!(&op,Operation::Edit(path) if s.files.proposed.contains_key(path) && s.permissions.pending.is_none()),
        "request changed"
    );
    ensure!(key == s.rule(p, &op)?, "review changed · inspect again");
    ensure!(
        matches!(s.status.as_str(), "paused" | "complete")
            && s.active.is_empty()
            && s.permissions.writing.is_none(),
        "review interrupted or incomplete work first"
    );
    let record = E::Decision {
        digest: key.into(),
        scope: decision.into(),
    };
    if decision == "reject" {
        let mut events = vec![record];
        match op {
            Operation::Edit(path) => {
                s.files.proposed.remove(&path);
                events.push(E::ProposalWithdrawn(path));
            }
            _ => events.push(E::OperationFinished(
                "Rejected by user · do not retry".into(),
            )),
        }
        if !instructions.is_empty() {
            events.push(E::Note {
                category: "rejected".into(),
                text: clean(instructions),
            });
        }
        db.append_batch(&mut s, events)?;
    } else {
        ensure!(
            matches!(decision, "once" | "session" | "workspace"),
            "invalid decision"
        );
        eligible(p, &db, &s, &op)?;
        ensure!(db.preference(p)?.0 != Permission::Plan, "Plan is read-only");
        if decision != "once" {
            ensure!(!op.destructive(), "destructive action · allow once only");
            ensure!(db.preference(p)?.1, "trust this workspace first");
            if let Operation::Edit(path) = &op {
                ensure!(!protected(p, &s, path), "protected edit · allow once only");
            }
        }
        db.append(&mut s, record)?;
        match op {
            Operation::Edit(path) => apply(p, &mut db, &mut s, &path)?,
            _ => {
                let (_tx, cancel) = watch::channel(false);
                execute(
                    p,
                    &mut db,
                    &mut s,
                    &op,
                    Duration::from_secs(p.config.timeout_seconds),
                    cancel,
                )
                .await?;
            }
        }
    }
    if s.operation().is_none() && s.status == "paused" {
        db.append(&mut s, E::Resolved)?;
    }
    Ok(())
}
