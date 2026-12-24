//! Optional, short-lived Codex app-server connection for window reports.
use crate::locate;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{process::Stdio, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWriteExt, BufReader},
    process::Command,
    time::timeout,
};
use tropical_core::{Provider, Window};

async fn reply(reader: &mut (impl AsyncRead + Unpin), id: u8) -> Result<Value> {
    let mut reader = BufReader::new(reader.take(512 * 1024));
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
        if let Some(used) = w["usedPercent"].as_u64() {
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

pub async fn codex_usage() -> Result<Vec<Window>> {
    let mut child = Command::new(locate(Provider::Codex).context("codex missing")?)
        .args(["app-server", "--stdio"])
        .current_dir(std::env::temp_dir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()?;
    let request = async {
        let mut sink = child.stdin.take().context("no stdin")?;
        let mut source = child.stdout.take().context("no stdout")?;
        let init = json!({"method":"initialize","id":1,"params":{"clientInfo":{"name":"tropical","title":"Tropical","version":env!("CARGO_PKG_VERSION")}}});
        sink.write_all(format!("{init}\n").as_bytes()).await?;
        reply(&mut source, 1).await?;
        sink.write_all(
            b"{\"method\":\"initialized\"}\n{\"id\":2,\"method\":\"account/rateLimits/read\"}\n",
        )
        .await?;
        windows(&reply(&mut source, 2).await?)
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
