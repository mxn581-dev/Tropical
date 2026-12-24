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
pub async fn doctor() {
    let mut tasks = vec![];
    for p in ALL {
        tasks.push(tokio::spawn(async move {
            if let Some(f) = locate(p) {
                let out = timeout(
                    Duration::from_secs(8),
                    Command::new(&f)
                        .arg("--version")
                        .current_dir(env::temp_dir())
                        .kill_on_drop(true)
                        .output(),
                )
                .await;
                let version = out
                    .ok()
                    .and_then(Result::ok)
                    .filter(|o| o.status.success())
                    .and_then(|o| String::from_utf8(o.stdout).ok())
                    .and_then(|s| {
                        s.split_whitespace()
                            .find(|w| {
                                w.contains('.') && w.chars().all(|c| c.is_ascii_digit() || c == '.')
                            })
                            .map(String::from)
                    })
                    .unwrap_or_else(|| "unknown".into());
                println!(
                    "{p} {} version {version} · auth and quota unknown",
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
pub async fn antigravity_report(report: &str) -> anyhow::Result<String> {
    use anyhow::{Context, ensure};
    let exe = locate(Provider::Antigravity).context("agy missing")?;
    let out = timeout(
        Duration::from_secs(10),
        Command::new(exe)
            .arg(report)
            .current_dir(env::temp_dir())
            .kill_on_drop(true)
            .output(),
    )
    .await??;
    ensure!(out.status.success(), "native quota report unavailable");
    Ok(tropical_core::limit(
        &tropical_core::clean(&String::from_utf8_lossy(&out.stdout)),
        4096,
    ))
}
mod quota;
pub use quota::*;
