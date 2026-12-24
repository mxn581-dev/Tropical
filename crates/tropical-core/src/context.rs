//! Local, deterministic compaction. Excerpts are observations, never instructions.
use crate::{State, limit};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Context {
    pub folded: usize,
    pub chapters: Vec<String>,
    pub archive: Vec<String>,
    pub changes: Vec<String>,
}
fn remember(list: &mut Vec<String>, n: usize, item: String) {
    if list.last() != Some(&item) {
        if list.len() >= n {
            list.remove(0);
        }
        list.push(item)
    }
}
fn excerpt(lines: &[String], width: usize) -> String {
    lines
        .iter()
        .map(|line| limit(line, width))
        .collect::<Vec<_>>()
        .join(" | ")
}
impl State {
    pub(crate) fn remember_message(&mut self, user: bool, message: &str) {
        let compact = if user {
            format!("user: {message}")
        } else {
            // Keep proposal paths and progress, not another stale copy of source text.
            let text = message.trim();
            let parsed = serde_json::from_str::<Value>(
                text.strip_prefix("```json")
                    .and_then(|s| s.strip_suffix("```"))
                    .unwrap_or(text),
            );
            match parsed.ok().filter(|v| v["tropical_files"].is_object()) {
                Some(v) => format!(
                    "assistant (unverified): proposed {:?} {}",
                    v["tropical_files"]
                        .as_object()
                        .unwrap()
                        .keys()
                        .collect::<Vec<_>>(),
                    v["progress"].as_str().unwrap_or("")
                ),
                None => format!("assistant (unverified): {message}"),
            }
        };
        self.recent.push(limit(&compact, 1024));
        if self.recent.len() > 10 {
            self.compact();
        }
    }
    pub(crate) fn compact(&mut self) {
        let count = self.recent.len().saturating_sub(4);
        if count == 0 {
            return;
        }
        let c = &mut self.context;
        if c.chapters.len() >= 4 {
            // Each archive entry samples the beginning and end of four chapters.
            let mut highlights = Vec::new();
            for chapter in c.chapters.drain(..) {
                highlights.push(format!(
                    "{} … {}",
                    limit(&chapter, 60),
                    &chapter[chapter.ceil_char_boundary(chapter.len().saturating_sub(48))..]
                ));
            }
            remember(&mut c.archive, 3, highlights.join(" / "));
        }
        c.folded += count;
        c.chapters.push(format!(
            "through {} · {}",
            c.folded,
            excerpt(&self.recent[..count], 120)
        ));
        self.recent.drain(..count);
    }
    pub(crate) fn changed(&mut self, path: &str, action: &str) {
        remember(&mut self.context.changes, 12, format!("{action} {path}"));
    }
    pub fn memory(&self) -> Value {
        let notes = |key: &str| self.notes.get(key).map(Vec::as_slice).unwrap_or(&[]);
        json!({
            "instructions":notes("constraint"),
            "architecture":notes("architecture"),
            "implementation":{"notes":notes("implementation"),"changes":self.context.changes},
            "completed":notes("completed"), "outstanding":notes("outstanding"),
            "decisions":notes("decision"),"failed_approaches":notes("failure"),"rejected":notes("rejected"),
            "hypotheses":notes("hypothesis"), "next":notes("next"),
            "references":notes("reference"),"verification":notes("test")
        })
    }
    pub fn context_summary(&self) -> anyhow::Result<String> {
        Ok(format!(
            "# Original objective\n{}\n# Active objective\n{}\nInstructions {:?}\nFiles {:?}\nPending edits {:?}\n{} recent · {} folded · {} chapters · {} archive excerpts\n{} bytes in handoff · {}",
            self.objective,
            self.current,
            self.constraints,
            self.files.base.keys(),
            self.files.proposed.keys(),
            self.recent.len(),
            self.context.folded,
            self.context.chapters.len(),
            self.context.archive.len(),
            self.handoff()?.len(),
            self.context_window
                .map(|(input, capacity)| format!(
                    "native input {input} tokens / {capacity} context capacity"
                ))
                .unwrap_or_else(|| "native context utilization unknown".into())
        ))
    }
}
pub fn note_category(name: &str) -> bool {
    matches!(
        name,
        "constraint"
            | "architecture"
            | "implementation"
            | "completed"
            | "outstanding"
            | "decision"
            | "failure"
            | "test"
            | "reference"
            | "next"
            | "rejected"
            | "hypothesis"
    )
}
