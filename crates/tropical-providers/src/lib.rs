use std::{env, path::PathBuf, time::Duration};
use tokio::{process::Command, time::timeout};
use tropical_core::{ALL, Provider};
pub fn locate(p: Provider) -> Option<PathBuf> {
    let name = match p {
        Provider::Antigravity => "agy".into(),
        _ => p.to_string(),
    } + env::consts::EXE_SUFFIX;
    let root = env::current_dir().ok()?.canonicalize().ok()?;
    env::split_paths(&env::var_os("PATH")?)
        .filter(|d| d.is_absolute())
        .map(|d| d.join(&name))
        .find(|f| {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if !f
                    .metadata()
                    .is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
                {
                    return false;
                }
            }
            f.is_file() && f.canonicalize().is_ok_and(|v| !v.starts_with(&root))
        })
}
pub async fn doctor(config: &tropical_core::Config) {
    let mut tasks = vec![];
    for p in ALL {
        let access = if has_api_override(p) {
            "auth override blocked"
        } else if config
            .providers
            .get(&p)
            .is_some_and(|a| a.enabled && a.subscription_confirmed)
        {
            "enabled"
        } else {
            "off"
        };
        tasks.push(tokio::spawn(async move {
            if let Some(f) = locate(p) {
                let version = probe(&f, &["--version"], false)
                    .await
                    .ok()
                    .and_then(|s| {
                        s.split_whitespace()
                            .find(|w| {
                                w.contains('.') && w.chars().all(|c| c.is_ascii_digit() || c == '.')
                            })
                            .map(String::from)
                    })
                    .unwrap_or_else(|| "unknown".into());
                println!(
                    "{p} {} version {version} · {access} · auth and quota unprobed",
                    tropical_core::clean(&f.display().to_string())
                );
            } else {
                println!("{p} missing")
            }
        }))
    }
    for task in tasks {
        let _ = task.await;
    }
}
mod process;
pub use process::*;
mod native;
pub use native::*;
mod quota;
pub use quota::*;

async fn probe(path: &std::path::Path, args: &[&str], stderr: bool) -> anyhow::Result<String> {
    use std::process::Stdio;
    use tokio::io::AsyncReadExt;
    let mut command = Command::new(path);
    command
        .args(args)
        .current_dir(env::temp_dir())
        .stdin(Stdio::null())
        .stdout(if stderr {
            Stdio::null()
        } else {
            Stdio::piped()
        })
        .stderr(if stderr {
            Stdio::piped()
        } else {
            Stdio::null()
        });
    let (mut child, _tree) = process::spawn(&mut command)?;
    let result = timeout(Duration::from_secs(10), async {
        let mut buf = Vec::new();
        const MAX: u64 = 128 * 1024;
        if stderr {
            child
                .stderr
                .take()
                .unwrap()
                .take(MAX)
                .read_to_end(&mut buf)
                .await?;
        } else {
            child
                .stdout
                .take()
                .unwrap()
                .take(MAX)
                .read_to_end(&mut buf)
                .await?;
        }
        anyhow::ensure!(
            buf.len() < MAX as usize && child.wait().await?.success(),
            "native report unavailable"
        );
        Ok(String::from_utf8(buf)?)
    })
    .await;
    let _ = child.kill().await;
    result?
}
pub fn has_api_override(p: Provider) -> bool {
    let keys: &[&str] = match p {
        Provider::Codex => &["OPENAI_API_KEY", "CODEX_API_KEY", "OPENAI_BASE_URL"],
        Provider::Claude => &[
            "ANTHROPIC_API_KEY",
            "ANTHROPIC_AUTH_TOKEN",
            "ANTHROPIC_BASE_URL",
            "CLAUDE_CODE_USE_BEDROCK",
            "CLAUDE_CODE_USE_VERTEX",
            "CLAUDE_CODE_USE_FOUNDRY",
            "CLAUDE_CODE_OAUTH_TOKEN",
        ],
        Provider::Antigravity => &[
            "GEMINI_API_KEY",
            "GOOGLE_API_KEY",
            "GOOGLE_GENAI_USE_VERTEXAI",
            "ANTIGRAVITY_API_KEY",
        ],
        Provider::Qwen => &[
            "DASHSCOPE_API_KEY",
            "QWEN_API_KEY",
            "OPENAI_API_KEY",
            "OPENAI_BASE_URL",
        ],
    };
    keys.iter()
        .any(|k| env::var_os(k).is_some_and(|v| !v.is_empty()))
}
pub fn claude_subscription(method: &str, plan: &str) -> bool {
    method == "claude.ai" && matches!(plan, "pro" | "max" | "ultra" | "team" | "enterprise")
}
pub async fn check_login(p: Provider, path: &std::path::Path) -> anyhow::Result<()> {
    login_label(p, path)
        .await
        .map(drop)
        .map_err(anyhow::Error::msg)
}

/// Never return native error bodies, account IDs or other unfiltered output.
async fn login_label(p: Provider, path: &std::path::Path) -> Result<String, &'static str> {
    if has_api_override(p) {
        return Err("API or auth override set · remove it and relaunch");
    }
    match p {
        Provider::Claude => {
            let (method, plan) = claude_status(path)
                .await
                .map_err(|_| "First-party login unavailable · check claude auth status")?;
            if !claude_subscription(&method, &plan) {
                return Err("Claude subscription not established · check claude auth status");
            }
            Ok(format!("claude.ai · {plan}"))
        }
        Provider::Codex => {
            let status = probe(path, &["login", "status"], true)
                .await
                .map_err(|_| "Sign-in unavailable · check codex login status")?;
            if !status
                .lines()
                .any(|l| l.trim() == "Logged in using ChatGPT")
            {
                return Err("ChatGPT login required · check codex login status");
            }
            Ok("ChatGPT · plan unverified".into())
        }
        Provider::Antigravity => {
            quota::agy_signed_in(path)
                .await
                .map_err(|_| "Sign-in unavailable · check agy login --status")?;
            let v = quota::agy_usage(path)
                .await
                .map_err(|_| "Quota unavailable · check agy usage")?;
            if !quota::subscription(&v) {
                return Err(match quota::tier(&v) {
                    "Individual" => "Individual tier · Pro or Ultra subscription required",
                    "unknown" => "Subscription tier unknown · check agy usage",
                    _ => "No visible quota groups · check agy usage",
                });
            }
            let mut label = format!("Signed in · {}", quota::tier(&v));
            let low = v["command"]["data"]["groups"]
                .as_array()
                .into_iter()
                .flatten()
                .flat_map(|g| g["buckets"].as_array().into_iter().flatten())
                .filter_map(|b| b["remaining_fraction"].as_f64())
                .filter(|f| (0.0..=1.0).contains(f))
                .reduce(f64::min);
            if let Some(low) = low {
                label.push_str(&format!(" · min {:.1}% left", low * 100.0));
            }
            Ok(label)
        }
        Provider::Qwen => Ok("Qwen Subscription · login unverified".into()),
    }
}

pub async fn discover(p: Provider) -> Result<String, &'static str> {
    let path = locate(p).ok_or("CLI missing from trusted PATH")?;
    login_label(p, &path).await
}
