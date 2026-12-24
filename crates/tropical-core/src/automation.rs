use crate::{ALL, Files, Provider};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Inspect,
    Propose,
    Verify,
}
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Stop {
    Proposal,
    Quota,
    Outage,
}
#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum Check {
    Changed,
    Nonempty,
    Json,
    NoTrailingSpace,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TaskKind {
    Build,
    Test,
    Lint,
    Format,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Task {
    pub category: TaskKind,
    pub argv: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(default, deny_unknown_fields)]
pub struct Automation {
    pub max_seconds: u64,
    pub overnight_seconds: u64,
    pub max_turns: u8,
    pub max_switches: u8,
    pub max_retries: u8,
    pub checkpoint_every: u8,
    pub directories: Vec<String>,
    pub providers: Vec<Provider>,
    pub commands: Vec<Category>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tasks: Vec<Task>,
    pub stop_on: Vec<Stop>,
    pub require: Vec<Check>,
}
impl Default for Automation {
    fn default() -> Self {
        Self {
            max_seconds: 900,
            overnight_seconds: 28800,
            max_turns: 8,
            max_switches: 2,
            max_retries: 1,
            checkpoint_every: 1,
            directories: vec![".".into()],
            providers: ALL.to_vec(),
            tasks: vec![],
            commands: vec![Category::Inspect, Category::Propose, Category::Verify],
            stop_on: vec![],
            require: vec![Check::Nonempty],
        }
    }
}
impl Automation {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            (1..=86400).contains(&self.max_seconds)
                && (1..=86400).contains(&self.overnight_seconds)
                && self.max_turns > 0
                && self.checkpoint_every > 0
                && self.max_retries <= 10,
            "invalid automation bounds"
        );
        ensure!(
            self.commands.contains(&Category::Inspect)
                && (self.require.is_empty() || self.commands.contains(&Category::Verify)),
            "automation requires inspect and permission for required checks"
        );
        ensure!(
            self.directories.iter().all(|d| d == "."
                || d.split('/')
                    .all(|s| !s.is_empty() && !s.starts_with('.') && !s.contains(['\\', ':']))),
            "invalid automation directory"
        );
        for task in &self.tasks {
            crate::validate_command(&task.argv)?;
        }
        Ok(())
    }
    pub fn allows(&self, file: &str) -> bool {
        self.directories.iter().any(|d| {
            d == "."
                || file
                    .strip_prefix(d)
                    .is_some_and(|tail| tail.starts_with('/'))
        })
    }
    pub fn verify(&self, files: &Files) -> (bool, String) {
        let mut passed = true;
        let mut reports = vec![];
        for check in &self.require {
            let ok = match check {
                Check::Changed => !files.proposed.is_empty(),
                Check::Nonempty => files.proposed.values().all(|s| !s.trim().is_empty()),
                Check::Json => files.proposed.iter().all(|(path, text)| {
                    !path.ends_with(".json")
                        || serde_json::from_str::<serde_json::Value>(text).is_ok()
                }),
                Check::NoTrailingSpace => files
                    .proposed
                    .values()
                    .all(|s| s.lines().all(|l| l == l.trim_end())),
            };
            passed &= ok;
            reports.push(format!(
                "{check:?} {}",
                if ok { "passed" } else { "failed" }
            ))
        }
        if reports.is_empty() {
            reports.push("no checks requested".into());
        }
        (
            passed,
            format!(
                "{} proposed files · {}",
                files.proposed.len(),
                reports.join(", ")
            ),
        )
    }
}
