use crate::engine::{may_share, open, verify, writer};
use anyhow::{Result, ensure};
use std::collections::BTreeMap;
use tropical_core::*;
use tropical_tui::{Choice, Screen};
use uuid::Uuid;

type Accounts = BTreeMap<Provider, Result<String, &'static str>>;

pub async fn scan() -> Accounts {
    let mut jobs = tokio::task::JoinSet::new();
    for v in ALL {
        jobs.spawn(async move {
            let status = tokio::time::timeout(
                std::time::Duration::from_secs(4),
                tropical_providers::discover(v),
            )
            .await
            .unwrap_or(Err("Sign-in check timed out · F5 to retry"));
            (v, status)
        });
    }
    let mut accounts = Accounts::new();
    while let Some(Ok((v, result))) = jobs.join_next().await {
        accounts.insert(v, result);
    }
    accounts
}

#[derive(Default)]
pub struct Workspace {
    pub accounts: Accounts,
    pub id: Option<Uuid>,
    pub provider: Option<Provider>,
    pub pending: Option<Grant>,
    pub selection: Option<Permission>,
    pub review: Option<(Uuid, Operation, String)>,
}

pub struct Grant {
    project: Project,
    before: String,
    provider: Provider,
    model: Option<String>,
    runs: Vec<Provider>,
}

struct OptionInfo {
    auth: String,
    blocked: Option<String>,
    enable: bool,
    share: bool,
}

impl OptionInfo {
    fn ready(&self) -> bool {
        self.blocked.is_none() && !self.enable && !self.share
    }

    fn status(&self) -> String {
        if let Some(reason) = &self.blocked {
            reason.clone()
        } else if self.enable {
            "Needs consent".into()
        } else if self.share {
            "Sharing off".into()
        } else {
            "Ready".into()
        }
    }
}

fn authorized(c: &Config, v: Provider) -> bool {
    c.providers
        .get(&v)
        .is_some_and(|a| a.enabled && a.subscription_confirmed)
}

impl Workspace {
    pub fn account_report(&mut self, summary: &str) {
        if let Some(plan) = summary
            .lines()
            .next()
            .and_then(|s| s.strip_prefix("codex · auth chatgpt · plan "))
        {
            self.accounts
                .insert(Provider::Codex, Ok(format!("ChatGPT · {plan}")));
        } else {
            self.accounts.insert(
                Provider::Codex,
                Err("ChatGPT account not confirmed · check codex login status"),
            );
        }
    }
    fn info(
        &self,
        v: Provider,
        c: &Config,
        db: &Store,
        state: Option<&State>,
    ) -> Result<OptionInfo> {
        let mut auth = String::new();
        let mut blocked = match self.accounts.get(&v) {
            Some(Ok(label)) => {
                auth.clone_from(label);
                None
            }
            Some(Err(reason)) => Some(reason.to_string()),
            None => Some("Check unavailable · F5 to retry".into()),
        };
        let headroom = db.headroom(v)?;
        if blocked.is_none() {
            if let Some(reset) = db.cooldown(v)? {
                blocked = Some(reset.map_or_else(
                    || "Limit · reset unknown".into(),
                    |t| format!("Limit · {}m left", t.saturating_sub(now()).div_ceil(60)),
                ));
            } else if headroom == Some(0) {
                blocked = Some("No quota remaining".into());
            } else if let Some(s) = state {
                if s.autonomous.is_some()
                    && (!c.automation.providers.contains(&v)
                        || !tropical_providers::supports_unattended(v))
                {
                    blocked = Some("Outside automation policy".into());
                } else if s.runs.iter().any(|&old| old != v && !authorized(c, old)) {
                    blocked = Some("Previous provider disabled".into());
                }
            }
            let remaining = headroom.map(u64::from).or_else(|| {
                state?
                    .windows
                    .get(&v)?
                    .iter()
                    .filter(|w| w.reset.is_none_or(|r| r > now()))
                    .map(|w| 100u64.saturating_sub(w.used))
                    .min()
            });
            if let Some(n) = remaining {
                auth.push_str(&format!(" · {n}% left"));
            }
        }
        Ok(OptionInfo {
            auth,
            blocked,
            enable: !authorized(c, v),
            share: state.is_some_and(|s| !may_share(c, s, v)),
        })
    }

    fn session(&self, db: &Store) -> Result<Option<State>> {
        self.id.map(|id| db.get(Some(id))).transpose()
    }

    pub fn candidate(&self, p: &Project, task: &str) -> Result<Option<Provider>> {
        let db = open(p)?;
        let state = self.session(&db)?;
        let mut capacity = BTreeMap::new();
        for v in ALL {
            if let Some(n) = db.headroom(v)? {
                capacity.insert(v, n);
            }
        }
        let route = if let Some(v) = self.provider {
            vec![v]
        } else {
            p.config.router.order(task, db.previous()?, &capacity)
        };
        for v in route {
            if self.info(v, &p.config, &db, state.as_ref())?.ready() {
                return Ok(Some(v));
            }
        }
        Ok(None)
    }

    pub fn picker(&self, u: &mut Screen, p: &Project, setup: bool) -> Result<()> {
        let db = open(p)?;
        let state = self.session(&db)?;
        let selected = self.candidate(p, "")?;
        let mut choices = vec![];
        for v in ALL {
            let info = self.info(v, &p.config, &db, state.as_ref())?;
            let models = p
                .config
                .providers
                .get(&v)
                .into_iter()
                .flat_map(|a| &a.models);
            for model in std::iter::once(None).chain(models.map(Some)) {
                let suffix = model.map_or(String::new(), |m| format!(" {m}"));
                choices.push(Choice {
                    group: v.to_string(),
                    label: model.cloned().unwrap_or_else(|| "Native default".into()),
                    detail: info.auth.clone(),
                    status: info.status(),
                    current: Some(v) == selected && model == u.model.as_ref(),
                    blocked: info.blocked.is_some(),
                    command: format!("/provider {v}{suffix}"),
                })
            }
        }
        u.providers(choices, setup);
        Ok(())
    }

    pub fn select(
        &mut self,
        u: &mut Screen,
        p: &Project,
        v: Provider,
        model: Option<String>,
        setup: bool,
    ) -> Result<()> {
        let db = open(p)?;
        let state = self.session(&db)?;
        if let Some(m) = &model {
            ensure!(
                p.config
                    .providers
                    .get(&v)
                    .is_some_and(|a| a.models.contains(m)),
                "Choose a listed model with Ctrl-P"
            );
        }
        let info = self.info(v, &p.config, &db, state.as_ref())?;
        ensure!(info.blocked.is_none(), "{}", info.status());
        if let Some(s) = &state {
            verify(p, s)?;
        }
        let default = self.id.is_none()
            && p.config.router.mode == Mode::Manual
            && (setup || info.enable)
            && p.config.router.priority.first() != Some(&v);
        if !default && info.ready() {
            self.activate(u, v, model);
            return Ok(());
        }
        let mut project = p.clone();
        let c = &mut project.config;
        let mut lines = vec![format!("{v}   {}", info.auth), String::new()];
        if info.enable {
            let access = c.providers.entry(v).or_insert_with(|| Access {
                enabled: false,
                subscription_confirmed: false,
                share_handoff: false,
                models: vec![],
            });
            access.enabled = true;
            access.subscription_confirmed = true;
            lines.push(format!("Enable {v} for this project. Confirm your signed-in subscription, permissions and overage settings. No API keys."));
        }
        if default {
            c.router.priority.retain(|&p| p != v);
            c.router.priority.insert(0, v);
            lines.push(format!("Make {v} the manual default."));
        }
        let runs = state.map(|s| s.runs).unwrap_or_default();
        if info.share {
            for provider in runs.iter().chain([&v]) {
                c.providers
                    .get_mut(provider)
                    .expect("access checked")
                    .share_handoff = true;
            }
        }
        if info.share || (info.enable && c.providers[&v].share_handoff) {
            let names = c
                .providers
                .iter()
                .filter(|(_, a)| a.share_handoff && a.enabled)
                .map(|(p, _)| p.to_string())
                .collect::<Vec<_>>()
                .join(", ");
            lines.push(format!("Allow handoffs across this project between {names}, including future sessions and any automatic failover."));
        }
        lines.push(format!("Requests include conversation, notes, Git metadata and {} selected files. Review /settings before allowing.",c.files.len()));
        self.pending = Some(Grant {
            project,
            before: p.render()?,
            provider: v,
            model,
            runs,
        });
        u.confirm(lines.join("\n"));
        Ok(())
    }

    pub fn approve(&mut self, u: &mut Screen, p: &mut Project) -> Result<()> {
        let grant = self
            .pending
            .take()
            .ok_or_else(|| anyhow::anyhow!("Select a provider first"))?;
        let _lock = writer(p)?;
        let latest = Project::open()?;
        ensure!(
            latest.dir == grant.project.dir && latest.render()? == grant.before,
            "Settings changed · reopen Ctrl-P"
        );
        let db = open(&latest)?;
        let s = self.session(&db)?;
        if let Some(s) = &s {
            ensure!(s.runs == grant.runs, "Session changed · reopen Ctrl-P");
            verify(&latest, s)?;
        }
        ensure!(
            self.info(grant.provider, &grant.project.config, &db, s.as_ref())?
                .ready(),
            "Provider unavailable · reopen Ctrl-P"
        );
        grant.project.save(!latest.path().try_exists()?)?;
        *p = grant.project;
        self.activate(u, grant.provider, grant.model);
        Ok(())
    }

    fn activate(&mut self, u: &mut Screen, v: Provider, model: Option<String>) {
        self.provider = Some(v);
        u.model = model;
        u.active = format!("{v} · {}", u.model.as_deref().unwrap_or("Native default"));
        u.notice(format!("{v} selected"));
    }
}
