use crate::{Adapter, Stream};
use serde_json::Value;
use tropical_core::{Effort, Event as E, Failure as F, Provider};

pub fn supports_unattended(p: Provider) -> bool {
    p != Provider::Antigravity
}
pub struct Native(pub Provider);
impl Adapter for Native {
    // Compatibility with historical Codex follow-up reports. These do
    // not change launch flags or send a response to a native prompt.
    fn command_report(&self, v: &Value) -> bool {
        self.0 == Provider::Codex && v["item"]["type"] == "command_execution"
    }
    fn scratch_event(&self, v: &Value) -> bool {
        self.0 == Provider::Codex && v["item"]["type"] == "file_change"
    }
    fn args(&self) -> Vec<&'static str> {
        match self.0 {
            Provider::Codex => vec![
                "exec",
                "--json",
                "--disable",
                "shell_tool",
                "-c",
                r#"approval_policy="never""#,
                "--sandbox",
                "read-only",
                "--ephemeral",
                "--ignore-user-config",
                "--skip-git-repo-check",
                "--web-search",
                "disabled",
                "--no-subagents",
                "--no-read-memories",
                "-",
            ],
            Provider::Claude => vec![
                "-p",
                "--restricted",
                "--safe-mode",
                "--permission-prompts",
                "none",
                "--output-format",
                "stream-json",
                "--verbose",
                "--include-partial-messages",
                "--tools",
                "",
                "--permission-mode",
                "dontAsk",
                "--strict-mcp-config",
                "--disable-slash-commands",
                "--no-session-persistence",
            ],
            Provider::Antigravity => vec![
                "--input-format",
                "stream-json",
                "--output-format",
                "stream-json",
                "--mode",
                "plan",
                "--sandbox",
                "--no-server",
                "--settings",
                r#"{"toolPermission":"strict","allowNonWorkspaceAccess":false,"permissions":{"deny":["command(*)","read_file(*)","write_file(*)","read_url(*)","execute_url(*)","download_url(*)","mcp(*)"]}}"#,
                "--disable-slash-commands",
            ],
            Provider::Qwen => vec![
                "--output-format",
                "stream-json",
                "--safe-mode",
                "--auth-type",
                "qwen-subscription",
                "--approval-mode",
                "plan",
                "--max-tool-calls",
                "0",
                "--chat-recording=false",
            ],
        }
    }
    fn configure_effort(
        &self,
        level: Effort,
        cwd: &std::path::Path,
        args: &mut Vec<&str>,
    ) -> anyhow::Result<()> {
        if level == Effort::Default {
            return Ok(());
        }
        match self.0 {
            Provider::Claude | Provider::Antigravity => args.extend(["--effort", level.key()]),
            Provider::Codex => {
                // exec reads the prompt from its final positional stdin marker.
                let end = args.len() - 1;
                args.splice(end..end, ["--effort", level.key()]);
            }
            Provider::Qwen => {
                // The headless CLI has no --effort. Create a single-use project
                // setting in fresh scratch, refusing any preexisting directory.
                use std::io::Write;
                let dir = cwd.join(".qwen");
                std::fs::create_dir(&dir)?;
                let mut settings = std::fs::File::create_new(dir.join("settings.json"))?;
                let value = serde_json::json!({"model":{"reasoningEffort":level}});
                settings.write_all(value.to_string().as_bytes())?;
            }
        }
        Ok(())
    }
    fn unattended_args(&self) -> anyhow::Result<Vec<&'static str>> {
        anyhow::ensure!(
            supports_unattended(self.0),
            "no unattended tool restriction"
        );
        Ok(self.args())
    }
    fn input(&self, prompt: &str) -> String {
        if self.0 == Provider::Antigravity {
            serde_json::json!({"event":"user","message":{"content":prompt}}).to_string() + "\n"
        } else {
            prompt.into()
        }
    }
    fn translate(&self, v: &Value, s: &mut Stream) -> Vec<E> {
        let mut out = vec![];
        if s.completed {
            s.failure = Some(F::Malformed);
            return out;
        }
        if v["type"] == "system"
            && v["subtype"] == "init"
            && matches!(
                string(&v["permissionMode"]),
                "bypassPermissions" | "acceptEdits" | "auto" | "yolo" | "auto-edit"
            )
        {
            s.failure = Some(F::Denied);
            return vec![E::PermissionRequested(
                "unsafe native permission mode".into(),
            )];
        }
        if matches!(string(&v["type"]), "permission_request" | "control_request") {
            s.failure = Some(F::Denied);
            return vec![E::PermissionRequested("native request denied".into())];
        }
        if let Some(model) = (match string(&v["type"]) {
            "system" if v["subtype"] == "init" => v["model"].as_str(),
            "assistant" => v["message"]["model"].as_str(),
            _ if v["event"] == "init" => v["init"]["model"].as_str(),
            _ => None,
        })
        .filter(|m| {
            !m.is_empty()
                && m.len() <= 128
                && m.bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"._-/:".contains(&c))
        }) && s.model.as_deref() != Some(model)
        {
            s.model = Some(model.into());
            out.push(E::Model(model.into()));
        }
        if self.0 == Provider::Antigravity {
            match string(&v["event"]) {
                "init"
                    if v["init"]["permission_mode"]
                        .as_str()
                        .is_some_and(|m| !matches!(m, "strict" | "request-review")) =>
                {
                    s.failure = Some(F::Denied);
                    out.push(E::PermissionRequested(
                        "unsafe native permission mode".into(),
                    ));
                }
                "init" => out.push(E::NativeSession(string(&v["conversation_id"]).into())),
                "step_update" => {
                    let step = &v["step_update"];
                    if step["step_type"] == "tool" {
                        let Some(index) = step["step_index"].as_u64() else {
                            s.failure = Some(F::Malformed);
                            return out;
                        };
                        let id = format!("step-{index}");
                        if step["tool_name"] == "ask_permission"
                            || step["tool_info"]["error"]["type"] == "permission_denied"
                        {
                            s.failure = Some(F::Denied);
                            out.push(E::PermissionRequested("native request denied".into()));
                        } else if step["state"] == "DONE" {
                            out.push(E::ToolCompleted(id));
                            let info = &step["tool_info"];
                            if step["tool_name"] == "run_command"
                                && let Some(cmd) = info["parameters"]["CommandLine"].as_str()
                            {
                                out.push(E::CommandExecuted(format!("{cmd} [exit unknown]")));
                            }
                        } else {
                            out.push(E::ToolStarted(id))
                        }
                    } else if step["step_type"] == "agent_response" {
                        let delta = string(&step["text_delta"]);
                        s.pending.push_str(delta);
                        if !delta.is_empty() {
                            out.push(E::AssistantDelta(delta.into()))
                        }
                    }
                }
                "result" => {
                    let r = &v["result"];
                    if r["status"] == "SUCCESS" {
                        s.completed = true;
                        let text = r["response"].as_str().unwrap_or(&s.pending).to_owned();
                        message(s, &Value::String(text), &mut out);
                    } else {
                        fail(s, &r["error"], r)
                    }
                    usage(&r["usage"], &mut out);
                }
                _ => (),
            }
            return out;
        }
        match string(&v["type"]) {
            "stream_event"
                if self.0 == Provider::Claude
                    && v["event"]["type"] == "content_block_delta"
                    && v["event"]["delta"]["type"] == "text_delta" =>
            {
                out.push(E::AssistantDelta(
                    string(&v["event"]["delta"]["text"]).into(),
                ))
            }
            "thread.started" if self.0 == Provider::Codex => {
                out.push(E::NativeSession(string(&v["thread_id"]).into()))
            }
            "system" if v["subtype"] == "init" => {
                out.push(E::NativeSession(string(&v["session_id"]).into()))
            }
            "error"
                if self.0 == Provider::Codex
                    && string(&v["message"]).starts_with("Reconnecting...")
                    && v["error"].is_null() => {}
            "turn.failed" | "error" => fail(s, &v["error"], v),
            "turn.completed" if self.0 == Provider::Codex => {
                s.completed = true;
                usage(&v["usage"], &mut out)
            }
            "item.started" | "item.completed" if self.0 == Provider::Codex => {
                let item = &v["item"];
                let done = v["type"] == "item.completed";
                let id = string(&item["id"]).to_owned();
                match string(&item["type"]) {
                    "agent_message" if done => message(s, &item["text"], &mut out),
                    "command_execution" | "file_change" | "mcp_tool_call" | "web_search" => {
                        if id.is_empty() {
                            s.failure = Some(F::Malformed);
                            return out;
                        }
                        if done {
                            out.push(E::ToolCompleted(id));
                            if let Some(cmd) = item["command"].as_str()
                                && let Some(exit) = item["exit_code"].as_i64()
                            {
                                out.push(E::CommandExecuted(format!("{cmd} [exit {exit}]")))
                            }
                        } else {
                            out.push(E::ToolStarted(id))
                        }
                    }
                    _ => (),
                }
            }
            "rate_limit_event" if self.0 == Provider::Claude => {
                let r = &v["rate_limit_info"];
                let kind = match string(&r["rateLimitType"]) {
                    "seven_day" => F::Weekly,
                    "five_hour" => F::Quota,
                    _ => F::RateLimit,
                };
                let reset = r["resetsAt"].as_u64();
                if kind.exhausted()
                    && let Some(fraction) = r["utilization"]
                        .as_f64()
                        .filter(|n| (0.0..=1.0).contains(n))
                {
                    out.push(E::RateWindow(tropical_core::Window {
                        used: (fraction * 100.0).round() as u64,
                        minutes: Some(if kind == F::Weekly { 10080 } else { 300 }),
                        reset,
                    }));
                }
                if r["status"] == "rejected" {
                    s.reset = reset;
                    set_error(s, kind);
                }
            }
            "assistant" | "user" if self.0 != Provider::Codex => {
                if !v["error"].is_null() {
                    fail(s, &v["error"], v)
                }
                for block in list(&v["message"]["content"]) {
                    match string(&block["type"]) {
                        "text" if v["type"] == "assistant" && v["error"].is_null() => {
                            let text = string(&block["text"]);
                            if self.0 == Provider::Qwen && text.starts_with("[API Error:") {
                                // The CLI can put request identifiers in this diagnostic. Require
                                // a matching error result with zero usage before classifying it.
                                s.weekly_diagnostic = text
                                    .starts_with("[API Error: You've used up your weekly credits.");
                            } else {
                                message(s, &block["text"], &mut out)
                            }
                        }
                        "tool_use" => out.push(E::ToolStarted(string(&block["id"]).into())),
                        "tool_result" => {
                            out.push(E::ToolCompleted(string(&block["tool_use_id"]).into()))
                        }
                        _ => (),
                    }
                }
            }
            "result" if self.0 != Provider::Codex => {
                if v["is_error"] == true || v["subtype"].as_str().is_some_and(|t| t != "success") {
                    fail(s, &v["error"], &v["result"]);
                    if self.0 == Provider::Qwen
                        && s.weekly_diagnostic
                        && !s.text
                        && v["is_error"] == true
                        && v["usage"]["input_tokens"] == 0
                        && v["usage"]["output_tokens"] == 0
                    {
                        set_error(s, F::Weekly)
                    }
                } else if v["subtype"] == "success" || v["is_error"] == false {
                    s.completed = true;
                    if self.0 == Provider::Qwen
                        && (s.weekly_diagnostic || string(&v["result"]).starts_with("[API Error:"))
                    {
                        set_error(s, F::Unknown);
                    } else if !s.text {
                        message(s, &v["result"], &mut out)
                    }
                }
                if self.0 == Provider::Claude
                    && v["num_turns"] == 1
                    && let Some(models) = v["modelUsage"].as_object()
                    && models.len() == 1
                    && let Some(capacity) = models
                        .values()
                        .next()
                        .and_then(|m| m["contextWindow"].as_u64())
                    && let Some(input) = [
                        "input_tokens",
                        "cache_read_input_tokens",
                        "cache_creation_input_tokens",
                    ]
                    .iter()
                    .try_fold(0u64, |sum, key| sum.checked_add(v["usage"][key].as_u64()?))
                    && capacity > 0
                    && input <= capacity
                {
                    out.push(E::ContextWindow { input, capacity });
                }
                usage(&v["usage"], &mut out)
            }
            _ => (),
        }
        out
    }
}
fn list(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
fn string(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}
fn usage(v: &Value, out: &mut Vec<E>) {
    if let (Some(input), Some(output)) = (v["input_tokens"].as_u64(), v["output_tokens"].as_u64()) {
        out.push(E::UsageUpdated { input, output })
    }
}
fn message(s: &mut Stream, v: &Value, out: &mut Vec<E>) {
    if let Some(text) = v.as_str().filter(|t| !t.is_empty()) {
        s.text = true;
        out.push(E::AssistantMessage(text.into()))
    }
}
fn set_error(s: &mut Stream, f: F) {
    if s.failure.is_none_or(|old| {
        matches!(old, F::Unknown | F::RateLimit)
            || !matches!(f, F::Unknown | F::RateLimit) && !f.exhausted()
    }) {
        s.failure = Some(f)
    }
}
fn fail(s: &mut Stream, err: &Value, outer: &Value) {
    let code = err["code"]
        .as_str()
        .or(err.as_str())
        .or(outer["code"].as_str())
        .unwrap_or("");
    let msg = err["message"]
        .as_str()
        .or(outer["message"].as_str())
        .or(outer.as_str())
        .unwrap_or(code)
        .to_lowercase();
    let kind = match code {
        "usage_limit_reached" | "usageLimitExceeded" | "subscription_quota_exhausted" => F::Quota,
        "weekly_limit_reached" => F::Weekly,
        "rate_limit" | "rate_limit_error" | "rate_limit_exceeded" => F::RateLimit,
        "authentication_failed" | "authentication_error" | "unauthorized" => F::Auth,
        "permission_denied" => F::Denied,
        "network_error" => F::Network,
        "overloaded_error" | "service_unavailable" => F::Outage,
        "context_length_exceeded" => F::Context,
        "invalid_request_error" => F::Invalid,
        _ if msg.contains("rate limit") || msg.contains("429") => F::RateLimit,
        _ if msg.contains("authentication") || msg.contains("401") => F::Auth,
        _ if msg.contains("permission denied") => F::Denied,
        _ if msg.contains("connection refused") || msg.contains("network") => F::Network,
        _ if msg.contains("context window") => F::Context,
        _ if msg.contains("503") || msg.contains("overloaded") => F::Outage,
        _ => F::Unknown,
    };
    if let Some(reset) = err["resets_at"].as_u64() {
        s.reset = Some(reset)
    }
    set_error(s, kind)
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn no_text_trigger() {
        let mut s = Stream::default();
        let a = Native(Provider::Claude);
        let events=a.translate(&json!({"type":"assistant","message":{"content":[{"type":"thinking","thinking":"no"},{"type":"text","text":"usage_limit_reached"}]}}),&mut s);
        assert_eq!(events.len(), 1);
        assert!(s.failure.is_none());
        a.translate(&json!({"type":"rate_limit_event","rate_limit_info":{"status":"rejected","rateLimitType":"seven_day","resetsAt":100}}),&mut s);
        assert_eq!(s.failure, Some(F::Weekly));
        assert_eq!(s.reset, Some(100))
    }
    #[test]
    fn generic_errors_are_not_exhaustion() {
        for (code, kind) in [
            ("rate_limit_exceeded", F::RateLimit),
            ("network_error", F::Network),
            ("unauthorized", F::Auth),
            ("insufficient_quota", F::Unknown),
            ("context_length_exceeded", F::Context),
        ] {
            let mut s = Stream::default();
            Native(Provider::Codex)
                .translate(&json!({"type":"turn.failed","error":{"code":code}}), &mut s);
            assert_eq!(s.failure, Some(kind));
            assert!(!kind.exhausted())
        }
    }
}
#[test]
fn agy_deltas_and_completion() {
    let a = Native(Provider::Antigravity);
    let mut s = Stream::default();
    assert!(a.input("hi").ends_with('\n'));
    let event = serde_json::json!({"event":"step_update","step_update":{"step_type":"agent_response","text_delta":"yes"}});
    assert!(matches!(
        &a.translate(&event, &mut s)[..],
        [E::AssistantDelta(_)]
    ));
    let result =
        serde_json::json!({"event":"result","result":{"status":"SUCCESS","response":"yes"}});
    assert_eq!(a.translate(&result, &mut s).len(), 1);
    assert!(s.completed);
}

#[test]
fn qwen_weekly_needs_failure_and_zero_usage() {
    use serde_json::json;
    let adapter = Native(Provider::Qwen);
    for (error, input, weekly) in [(true, 0, true), (true, 1, false), (false, 0, false)] {
        let mut s = Stream::default();
        let data = json!({"type":"assistant","message":{"content":[{"type":"text","text":"[API Error: You've used up your weekly credits. (request_id: private)]"}]}});
        assert!(adapter.translate(&data, &mut s).is_empty());
        assert_eq!(s.failure, None);
        adapter.translate(&json!({"type":"result","is_error":error,"usage":{"input_tokens":input,"output_tokens":0}}),&mut s);
        assert_eq!(s.failure == Some(F::Weekly), weekly);
    }
}
#[test]
fn agy_tools_do_not_record_output() {
    use serde_json::json;
    let a = Native(Provider::Antigravity);
    let mut s = Stream::default();
    let events=a.translate(&json!({"event":"step_update","step_update":{"step_index":2,"step_type":"tool","tool_name":"run_command","state":"DONE","tool_info":{"parameters":{"CommandLine":"python3 test.py"},"output":"PRIVATE"}}}),&mut s);
    assert!(matches!(
        &events[..],
        [E::ToolCompleted(_), E::CommandExecuted(_)]
    ));
    assert!(!format!("{events:?}").contains("PRIVATE"));
}
#[test]
fn prose_cannot_authorize_switch() {
    let mut s = Stream::default();
    Native(Provider::Codex).translate(&serde_json::json!({"type":"turn.failed","error":{"message":"You've hit your usage limit. Example error"}}),&mut s);
    assert_eq!(s.failure, Some(F::Unknown));
}

#[test]
fn only_report_complete_single_turn_input() {
    let adapter = Native(Provider::Claude);
    for turns in [1, 2] {
        let v = serde_json::json!({"type":"result","subtype":"success","num_turns":turns,"result":"ok","modelUsage":{"example":{"contextWindow":200000}},"usage":{"input_tokens":10,"cache_read_input_tokens":80,"cache_creation_input_tokens":2}});
        let events = adapter.translate(&v, &mut Stream::default());
        assert_eq!(
            events.iter().any(|e| matches!(
                e,
                E::ContextWindow {
                    input: 92,
                    capacity: 200000
                }
            )),
            turns == 1
        )
    }
}

#[test]
fn unattended_permission_modes_are_refused() {
    let adapter = Native(Provider::Antigravity);
    assert!(adapter.unattended_args().is_err());
    for event in [
        serde_json::json!({"event":"init","init":{"permission_mode":"always-proceed"}}),
        serde_json::json!({"event":"step_update","step_update":{"step_type":"tool","step_index":7,"state":"DONE","tool_info":{"error":{"type":"permission_denied"}}}}),
    ] {
        let mut stream = Stream::default();
        assert!(matches!(
            &adapter.translate(&event, &mut stream)[..],
            [E::PermissionRequested(_)]
        ));
        assert_eq!(stream.failure, Some(F::Denied));
    }
}

#[test]
fn provider_envelopes_do_not_grant_permissions() {
    for provider in tropical_core::ALL {
        let adapter = Native(provider);
        for data in [
            serde_json::json!({"type":"control_request"}),
            serde_json::json!({"type":"permission_request"}),
        ] {
            let mut stream = Stream::default();
            assert!(matches!(
                adapter.translate(&data, &mut stream).as_slice(),
                [E::PermissionRequested(_)]
            ));
            assert_eq!(stream.failure, Some(F::Denied));
        }
        let args = adapter.args();
        assert!(
            !args
                .iter()
                .any(|a| a.contains("bypass") || a.contains("skip-permissions") || *a == "yolo")
        );
        if supports_unattended(provider) {
            assert_eq!(args, adapter.unattended_args().unwrap());
        }
    }
}
