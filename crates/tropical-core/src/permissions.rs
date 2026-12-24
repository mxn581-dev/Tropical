use crate::{Files, Project, Provider, clean};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Permission {
    Plan,
    #[default]
    Ask,
    AutoEdit,
    Auto,
    Full,
}

impl Permission {
    pub fn next(self) -> Self {
        match self {
            Self::Plan => Self::Ask,
            Self::Ask => Self::AutoEdit,
            Self::AutoEdit => Self::Auto,
            Self::Auto | Self::Full => Self::Plan,
        }
    }
    pub fn ordinary(self) -> Self {
        if self == Self::Full { Self::Ask } else { self }
    }
}
impl fmt::Display for Permission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Plan => "Plan",
            Self::Ask => "Ask",
            Self::AutoEdit => "Auto-edit",
            Self::Auto => "Auto",
            Self::Full => "Full access",
        })
    }
}
impl FromStr for Permission {
    type Err = String;
    fn from_str(value: &str) -> Result<Self, String> {
        match value {
            "plan" => Ok(Self::Plan),
            "ask" => Ok(Self::Ask),
            "auto-edit" => Ok(Self::AutoEdit),
            "auto" => Ok(Self::Auto),
            "full" => Ok(Self::Full),
            _ => Err("expected plan, ask, auto-edit, auto or full".into()),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Operation {
    Edit(String),
    Command(Vec<String>),
    Get(String),
}
pub fn validate_command(args: &[String]) -> Result<()> {
    ensure!(
        !args.is_empty()
            && args.len() <= 64
            && args[0]
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_+.".contains(&b))
            && !args[0].starts_with(['-', '.'])
            && args.iter().all(|arg| !arg.is_empty()
                && arg.len() <= 512
                && clean(arg) == *arg
                && arg
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_+.=/,:@".contains(&b))
                && !arg.starts_with('/')
                && !arg.split('/').any(|s| s == "..")),
        "expected literal arguments, no shell syntax, expansion, redirection or traversal"
    );
    Ok(())
}
impl Operation {
    pub fn destructive(&self) -> bool {
        // Even in a disposable tree these explicit operations always ask.
        matches!(self,Self::Command(argv) if matches!(argv[0].as_str(), "rm"|"rmdir"|"shred"|"unlink"|"truncate"|"dd"|"mkfs"|"wipefs"|"shutdown"|"reboot"|"kill"|"pkill"|"killall"|"poweroff")
            || argv.iter().any(|arg|matches!(arg.as_str(),"--delete"|"-delete"|"--force"|"--hard"|"push"|"reset"|"clean"|"publish")))
    }
    pub fn request(text: &str) -> Result<Option<Self>> {
        let t = text.trim();
        let raw = t
            .strip_prefix("```json")
            .and_then(|s| s.strip_suffix("```"))
            .unwrap_or(t);
        let Ok(value) = serde_json::from_str::<serde_json::Value>(raw) else {
            ensure!(
                !raw.trim_start().starts_with('{')
                    || !(raw.contains("\"tropical_command\"") || raw.contains("\"tropical_get\"")),
                "malformed operation"
            );
            return Ok(None);
        };
        if let Some(v) = value.get("tropical_command") {
            ensure!(
                value.get("tropical_get").is_none(),
                "one operation per response"
            );
            let args: Vec<String> = serde_json::from_value(v.clone())?;
            validate_command(&args)?;
            Ok(Some(Self::Command(args)))
        } else if let Some(v) = value.get("tropical_get") {
            let url = v.as_str().unwrap_or_default();
            ensure!(
                url.len() <= 1024
                    && url.strip_prefix("https://").is_some_and(|s| s
                        .as_bytes()
                        .first()
                        .is_some_and(u8::is_ascii_alphanumeric)
                        && s.bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"._-/".contains(&b)))
                    && clean(url) == url,
                "only literal HTTPS URLs without credentials, query or redirects"
            );
            Ok(Some(Self::Get(url.into())))
        } else {
            Ok(None)
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Revision {
    pub path: String,
    pub before: Option<String>,
    pub after: Option<String>,
    pub undo: bool,
}
impl Revision {
    pub fn diff(&self) -> String {
        similar::TextDiff::from_lines(
            self.before.as_deref().unwrap_or_default(),
            self.after.as_deref().unwrap_or_default(),
        )
        .unified_diff()
        .header(&format!("a/{}", self.path), &format!("b/{}", self.path))
        .to_string()
    }
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Permissions {
    pub mode: Permission,
    pub revisions: Vec<Revision>,
    pub writing: Option<Revision>,
    pub pending: Option<Operation>,
    pub authors: std::collections::BTreeMap<String, Provider>,
}

pub fn digest(value: &impl Serialize) -> Result<String> {
    Ok(blake3::hash(&serde_json::to_vec(value)?)
        .to_hex()
        .to_string())
}
impl Project {
    pub fn boundary(&self) -> Result<String> {
        #[cfg(unix)]
        let identity = {
            use std::os::unix::fs::MetadataExt;
            let m = self.root.metadata()?;
            (m.dev(), m.ino())
        };
        #[cfg(not(unix))]
        let identity = self.root.metadata()?.created()?;
        digest(&(
            &self.root,
            identity,
            &self.config.files,
            &self.config.exclude,
            &self.config.constraints,
            &self.config.automation,
        ))
    }
}

impl crate::State {
    pub fn changes(&self, diff: bool) -> String {
        let mut out = String::new();
        for change in &self.permissions.revisions {
            out.push_str(&format!("Applied   {}\n", change.path));
            if diff {
                out.push_str(&change.diff());
            }
        }
        for path in self.files.proposed.keys() {
            out.push_str(&format!("Staged    {path}\n"));
        }
        if diff {
            out.push_str(&self.files.diff());
        }
        if let Some(op) = &self.permissions.pending {
            out.push_str(&format!("Pending   {op:?}\n"));
        }
        if let Some(write) = &self.permissions.writing {
            out.push_str(&format!(
                "Interrupted write   {} · recover before continuing\n",
                write.path
            ));
        }
        if out.is_empty() {
            out.push_str("No changes\n");
        }
        out
    }

    pub fn operation(&self) -> Option<Operation> {
        self.permissions.pending.clone().or_else(|| {
            self.files
                .proposed
                .keys()
                .next()
                .cloned()
                .map(Operation::Edit)
        })
    }
    pub fn author(&self, op: &Operation) -> Option<Provider> {
        if let Operation::Edit(path) = op
            && let Some(p) = self.permissions.authors.get(path)
        {
            return Some(*p);
        }
        self.provider
    }
    pub fn rule(&self, p: &Project, op: &Operation) -> Result<String> {
        let Files { base, proposed, .. } = &self.files;
        digest(&(
            "approval-v1",
            p.boundary()?,
            &p.config.providers,
            self.author(op),
            &self.model,
            self.autonomous,
            self.permissions.mode,
            op,
            base,
            proposed,
        ))
    }
}

#[test]
fn ordinary_cycle_and_restart() {
    use Permission::*;
    let mut profile = Plan;
    for expected in [Ask, AutoEdit, Auto, Plan] {
        profile = profile.next();
        assert_eq!(profile, expected);
    }
    assert_eq!(Full.next(), Plan);
    assert_eq!(Full.ordinary(), Ask);
}

#[test]
fn operation_grammar() {
    for bad in [
        r#"{"tropical_command":"make"}"#,
        r#"{"tropical_command":["make","&&","true"]}"#,
        r#"{"tropical_command":["echo",">out"]}"#,
        r#"{"tropical_get":"file:///etc/hosts"}"#,
        r#"{"tropical_get":"https:///path"}"#,
    ] {
        assert!(Operation::request(bad).is_err());
    }
    assert_eq!(Operation::request("run make test").unwrap(), None);
}
