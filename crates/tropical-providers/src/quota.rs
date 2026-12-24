//! Optional, short-lived Codex app-server connection for window reports.
use crate::{locate, probe, process};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{process::Stdio, time::Duration};
use tokio::{
    io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    process::Command,
    time::timeout,
};
use tropical_core::{Provider, Window};

async fn reply(reader: &mut (impl AsyncBufRead + Unpin), id: u8) -> Result<Value> {
    let mut reader = reader.take(512 * 1024);
    let mut buf = String::new();
    loop {
        buf.clear();
        ensure!(
            reader.read_line(&mut buf).await? > 0,
            "Codex report missing"
        );
        let v: Value = serde_json::from_str(&buf)?;
        if v["id"] == id {
            ensure!(
                v["error"].is_null() && v["result"].is_object(),
                "Codex quota unavailable"
            );
            return Ok(v["result"].clone());
        }
    }
}
fn windows(v: &Value) -> Result<Vec<Window>> {
    let bucket = v["rateLimitsByLimitId"]
        .get("codex")
        .unwrap_or(&v["rateLimits"]);
    let mut out = vec![];
    for key in ["primary", "secondary"] {
        let w = &bucket[key];
        if let Some(used) = w["usedPercent"].as_u64().filter(|n| *n <= 100) {
            out.push(Window {
                used,
                minutes: w["windowDurationMins"].as_u64(),
                reset: w["resetsAt"].as_u64(),
            })
        }
    }
    if out.is_empty() {
        bail!("no visible Codex windows")
    }
    Ok(out)
}

pub async fn codex_usage() -> Result<(String, Vec<Window>, bool)> {
    let mut command = Command::new(locate(Provider::Codex).context("codex missing")?);
    command
        .args(["app-server", "--stdio"])
        .current_dir(std::env::temp_dir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let (mut child, _tree) = process::spawn(&mut command)?;
    let request = async {
        let mut sink = child.stdin.take().context("no stdin")?;
        let mut source = BufReader::new(child.stdout.take().context("no stdout")?);
        let init = json!({"method":"initialize","id":1,"params":{"clientInfo":{"name":"tropical","title":"Tropical","version":env!("CARGO_PKG_VERSION")}}});
        sink.write_all(format!("{init}\n").as_bytes()).await?;
        reply(&mut source, 1).await?;
        let account = json!({"id":2,"method":"account/read","params":{"refreshToken":false}});
        let ready = json!({"method":"initialized"});
        sink.write_all(format!("{ready}\n{account}\n").as_bytes())
            .await?;
        let result = reply(&mut source, 2).await?;
        let a = &result["account"];
        let mode = label(&a["type"]);
        let plan = label(&a["planType"]);
        let summary = format!("codex · auth {mode} · plan {plan}");
        if mode != "chatgpt" {
            return Ok::<_, anyhow::Error>((summary, vec![], false));
        }
        let query = json!({"id":3,"method":"account/rateLimits/read"});
        sink.write_all(format!("{query}\n").as_bytes()).await?;
        let report = reply(&mut source, 3).await;
        Ok((
            summary,
            report.and_then(|r| windows(&r)).unwrap_or_default(),
            true,
        ))
    };
    let result = timeout(Duration::from_secs(10), request).await;
    let _ = child.kill().await;
    result?
}
#[test]
fn incomplete_window() {
    let report =
        windows(&json!({"rateLimits":{"primary":{"usedPercent":23},"secondary":null}})).unwrap();
    assert_eq!(report.len(), 1);
    assert_eq!(report[0].reset, None);
    assert!(windows(&json!({})).is_err())
}

fn label(v: &Value) -> String {
    v.as_str()
        .filter(|s| {
            !s.is_empty()
                && s.len() <= 64
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-._".contains(&b))
        })
        .unwrap_or("unknown")
        .into()
}

pub async fn claude_status(path: &std::path::Path) -> Result<(String, String)> {
    let raw = probe(path, &["--restricted", "auth", "status", "--json"], false).await?;
    let v: Value = serde_json::from_str(&raw)?;
    ensure!(
        v["loggedIn"] == true && v["apiProvider"] == "firstParty" && v["apiKeySource"].is_null(),
        "first-party login unavailable"
    );
    Ok((label(&v["authMethod"]), label(&v["subscriptionType"])))
}
pub(crate) async fn agy_usage(path: &std::path::Path) -> Result<Value> {
    Ok(serde_json::from_str(
        &probe(path, &["usage", "--json"], false).await?,
    )?)
}
pub(crate) async fn agy_signed_in(path: &std::path::Path) -> Result<()> {
    // Only exit status matters. Native output may include an account identifier.
    probe(path, &["login", "--status"], false).await.map(|_| ())
}
pub(crate) fn tier(v: &Value) -> &'static str {
    let description = v["command"]["data"]["description"]
        .as_str()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    match description.as_str() {
        "google ai pro" | "google ai pro tier" => "Google AI Pro",
        "google ai ultra" | "google ai ultra tier" => "Google AI Ultra",
        s if s.contains("individual tier") => "Individual",
        _ => "unknown",
    }
}
fn agy_windows(v: &Value) -> Result<String> {
    let data = &v["command"]["data"];
    let groups = data["groups"].as_array().context("missing quota groups")?;
    let mut lines = vec![];
    for group in groups {
        for b in group["buckets"].as_array().into_iter().flatten() {
            let remaining = b["remaining_fraction"]
                .as_f64()
                .filter(|n| (0.0..=1.0).contains(n))
                .map(|n| format!("{:.1}%", n * 100.0))
                .unwrap_or("unknown".into());
            let reset = b["reset_time"]
                .as_str()
                .filter(|s| {
                    s.len() <= 40
                        && s.bytes()
                            .all(|c| c.is_ascii_digit() || b"-TZ.:+".contains(&c))
                })
                .unwrap_or("unknown");
            let group = tropical_core::limit(
                &tropical_core::clean(group["name"].as_str().unwrap_or("unknown")),
                64,
            );
            lines.push(format!(
                "{group} · {} · {remaining} remaining · {} used · reset {reset}",
                label(&b["window"]),
                b["remaining_fraction"]
                    .as_f64()
                    .filter(|v| (0.0..=1.0).contains(v))
                    .map(|n| format!("{:.1}%", 100.0 * (1.0 - n)))
                    .unwrap_or("unknown".into())
            ));
        }
    }
    ensure!(!lines.is_empty(), "no visible Antigravity windows");
    let tier = tier(v);
    Ok(format!("antigravity · tier {tier}\n{}", lines.join("\n")))
}
pub async fn agy_account(exe: &std::path::Path) -> Result<(String, bool)> {
    let status = agy_signed_in(exe).await.is_ok();
    let auth = if status { "signed in" } else { "unknown" };
    let data = agy_usage(exe).await?;
    let report = agy_windows(&data)?;
    Ok((
        format!("auth {auth} · {report}"),
        status && subscription(&data),
    ))
}
pub(crate) fn subscription(data: &Value) -> bool {
    matches!(tier(data), "Google AI Pro" | "Google AI Ultra")
        && data["command"]["data"]["groups"]
            .as_array()
            .is_some_and(|groups| !groups.is_empty())
}
pub async fn antigravity_report(report: &str) -> Result<String> {
    let exe = locate(Provider::Antigravity).context("agy missing")?;
    match report {
        "models" => Ok(tropical_core::limit(
            &tropical_core::clean(&probe(&exe, &["models"], false).await?),
            4096,
        )),
        "usage" => Ok(agy_account(&exe).await?.0),
        _ => bail!("unsupported native report"),
    }
}
