use crate::{Adapter, Stream};
use serde_json::Value;
use tropical_core::{Event as E, Failure as F, Provider};

pub struct Native(pub Provider);
impl Adapter for Native {
    fn args(&self) -> Vec<&'static str> {
        match self.0 {
            Provider::Codex => vec![
                "exec",
                "--json",
                "--sandbox",
                "read-only",
                "--ephemeral",
                "--skip-git-repo-check",
                "--web-search",
                "disabled",
                "--no-subagents",
                "--no-read-memories",
                "-",
            ],
            Provider::Claude => vec![
                "-p",
                "--output-format",
                "stream-json",
                "--verbose",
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
                "--disable-slash-commands",
            ],
            Provider::Qwen => vec![
                "--output-format",
                "stream-json",
                "--safe-mode",
                "--approval-mode",
                "plan",
                "--max-tool-calls",
                "0",
                "--chat-recording=false",
            ],
        }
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
        if self.0 == Provider::Antigravity {
            match string(&v["event"]) {
                "init" => out.push(E::NativeSession(string(&v["conversation_id"]).into())),
                "step_update" => {
                    let step = &v["step_update"];
                    if step["step_type"] == "agent_response" {
                        message(s, &step["text_delta"], &mut out)
                    }
                }
                "result" => {
                    let r = &v["result"];
                    if r["status"] == "SUCCESS" {
                        s.completed = true;
                        if !s.text {
                            message(s, &r["response"], &mut out)
                        }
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
            "permission_request" | "control_request" => {
                out.push(E::PermissionRequested("native request denied".into()));
                s.failure = Some(F::Denied)
            }
            "thread.started" => out.push(E::NativeSession(string(&v["thread_id"]).into())),
            "system" if v["subtype"] == "init" => {
                out.push(E::NativeSession(string(&v["session_id"]).into()))
            }
            "turn.failed" | "error" => fail(s, &v["error"], v),
            "turn.completed" => {
                s.completed = true;
                usage(&v["usage"], &mut out)
            }
            "item.started" | "item.completed" => {
                let item = &v["item"];
                let done = v["type"] == "item.completed";
                let id = string(&item["id"]).to_owned();
                match string(&item["type"]) {
                    "agent_message" if done => message(s, &item["text"], &mut out),
                    "command_execution" | "file_change" | "mcp_tool_call" | "web_search" => {
                        if done {
                            out.push(E::ToolCompleted(id));
                            if let Some(cmd) = item["command"].as_str() {
                                out.push(E::CommandExecuted(format!(
                                    "{cmd} [exit {}]",
                                    item["exit_code"]
                                )))
                            }
                            for c in list(&item["changes"]) {
                                out.push(E::FileModified(string(&c["path"]).into()))
                            }
                        } else {
                            out.push(E::ToolStarted(id))
                        }
                    }
                    _ => (),
                }
            }
            "rate_limit_event" if v["rate_limit_info"]["status"] == "rejected" => {
                let r = &v["rate_limit_info"];
                let kind = match string(&r["rateLimitType"]) {
                    "seven_day" => F::Weekly,
                    "five_hour" => F::Quota,
                    _ => F::RateLimit,
                };
                s.reset = r["resetsAt"].as_u64();
                set_error(s, kind);
            }
            "assistant" | "user" => {
                if !v["error"].is_null() {
                    fail(s, &v["error"], v)
                }
                for block in list(&v["message"]["content"]) {
                    match string(&block["type"]) {
                        "text" if v["type"] == "assistant" && v["error"].is_null() => {
                            message(s, &block["text"], &mut out)
                        }
                        "tool_use" => out.push(E::ToolStarted(string(&block["id"]).into())),
                        "tool_result" => {
                            out.push(E::ToolCompleted(string(&block["tool_use_id"]).into()))
                        }
                        _ => (),
                    }
                }
            }
            "result" => {
                if v["is_error"] == true || v["subtype"].as_str().is_some_and(|t| t != "success") {
                    fail(s, &v["error"], &v["result"])
                } else if v["subtype"] == "success" || v["is_error"] == false {
                    s.completed = true;
                    if !s.text {
                        message(s, &v["result"], &mut out)
                    }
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
        "rate_limit" | "rate_limit_exceeded" => F::RateLimit,
        "authentication_failed" | "unauthorized" => F::Auth,
        "permission_denied" => F::Denied,
        "network_error" => F::Network,
        "overloaded_error" | "service_unavailable" => F::Outage,
        "context_length_exceeded" => F::Context,
        "invalid_request_error" => F::Invalid,
        _ if msg.starts_with("you've hit your usage limit.")
            || msg.starts_with("you’ve hit your usage limit.") =>
        {
            F::Quota
        }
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
    assert_eq!(a.translate(&event, &mut s).len(), 1);
    let result =
        serde_json::json!({"event":"result","result":{"status":"SUCCESS","response":"yes"}});
    assert!(a.translate(&result, &mut s).is_empty());
    assert!(s.completed);
}
