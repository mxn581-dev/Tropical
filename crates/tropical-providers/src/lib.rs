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
pub async fn check_login(p: Provider, path: &std::path::Path) -> anyhow::Result<()> {
    anyhow::ensure!(
        !has_api_override(p),
        "API or authentication override detected"
    );
    match p {
        Provider::Claude => {
            let (method, plan) = claude_status(path).await?;
            anyhow::ensure!(
                method == "claude.ai"
                    && matches!(
                        plan.as_str(),
                        "pro" | "max" | "ultra" | "team" | "enterprise"
                    ),
                "Claude subscription login not established"
            );
        }
        Provider::Codex => {
            let status = probe(path, &["login", "status"], true).await?;
            anyhow::ensure!(
                status
                    .lines()
                    .any(|l| l.trim() == "Logged in using ChatGPT"),
                "Codex ChatGPT login not established"
            );
        }
        Provider::Antigravity => {
            // agy documents that usage is unavailable with Gemini API key auth.
            quota::agy_signed_in(path).await?;
            let v = quota::agy_usage(path).await?;
            anyhow::ensure!(
                matches!(quota::tier(&v), "Google AI Pro" | "Google AI Ultra")
                    && v["command"]["data"]["groups"]
                        .as_array()
                        .is_some_and(|groups| !groups.is_empty()),
                "Antigravity subscription not established"
            );
        }
        Provider::Qwen => (),
    }
    Ok(())
}
