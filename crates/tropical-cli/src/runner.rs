//! Only literal argv enters a disposable Linux namespace. The provider process
//! has already exited. No provider environment, shell evaluation or host cwd.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
use anyhow::ensure;
use anyhow::{Result, bail};
use tropical_core::*;

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn restrict() -> std::io::Result<()> {
    use libc::*;
    // Reject other ABIs, sockets (including vsock), keyrings and async I/O
    // that could bypass the syscall filter. Applied before exec and inherited.
    let stmt = |code: u16, jt: u8, jf: u8, k: u32| sock_filter { code, jt, jf, k };
    let mut filter = [
        stmt(0x20, 0, 0, 4),
        stmt(0x15, 1, 0, 0xc000003e),
        stmt(6, 0, 0, SECCOMP_RET_KILL_PROCESS),
        stmt(0x20, 0, 0, 0),
        stmt(0x35, 0, 1, 0x40000000),
        stmt(6, 0, 0, SECCOMP_RET_KILL_PROCESS),
        stmt(0x15, 7, 0, SYS_socket as u32),
        stmt(0x15, 6, 0, SYS_io_uring_setup as u32),
        stmt(0x15, 5, 0, SYS_keyctl as u32),
        stmt(0x15, 4, 0, SYS_add_key as u32),
        stmt(0x15, 3, 0, SYS_request_key as u32),
        stmt(0x15, 2, 0, SYS_ptrace as u32),
        stmt(0x15, 1, 0, SYS_connect as u32),
        stmt(6, 0, 0, SECCOMP_RET_ALLOW),
        stmt(6, 0, 0, SECCOMP_RET_ERRNO | EPERM as u32),
    ];
    let prog = sock_fprog {
        len: filter.len() as u16,
        filter: filter.as_mut_ptr(),
    };
    // SAFETY: only syscalls on the child and stack-owned filter before exec.
    unsafe {
        if syscall(SYS_close_range, 3u32, u32::MAX, CLOSE_RANGE_CLOEXEC) != 0
            || prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0
            || prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, &prog) != 0
            || prctl(PR_SET_PDEATHSIG, SIGKILL) != 0
            || setsid() < 0
        {
            return Err(std::io::Error::last_os_error());
        }
    }
    Ok(())
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub async fn execute(
    p: &Project,
    s: &State,
    op: &Operation,
    timeout: std::time::Duration,
    mut cancel: tokio::sync::watch::Receiver<bool>,
) -> Result<Files> {
    use std::process::Stdio;
    use tokio::process::Command;
    ensure!(
        !*cancel.borrow() && !timeout.is_zero(),
        "execution cancelled"
    );
    let work = s.files.stage()?;
    let jail = tempfile::tempdir()?;
    let mut formatted = false;
    let mut child = match op {
        Operation::Command(args) => {
            validate_command(args)?;
            formatted = p
                .config
                .automation
                .tasks
                .iter()
                .any(|t| t.argv == *args && t.category == TaskKind::Format);
            let mut cmd = Command::new("/usr/bin/unshare");
            cmd.args([
                "--user",
                "--map-root-user",
                "--mount",
                "--net",
                "--ipc",
                "--uts",
                "--pid",
                "--fork",
                "--kill-child",
                "--propagation",
                "private",
                "--",
                "/bin/sh",
                "-c",
                include_str!("isolate.sh"),
                "isolate",
            ])
            .arg(jail.path())
            .arg(work.path())
            .args(args);
            // SAFETY: restrict performs only async-signal-safe operations.
            unsafe {
                cmd.pre_exec(restrict);
            }
            cmd
        }
        Operation::Get(url) => {
            let mut cmd = Command::new("/usr/bin/curl");
            cmd.args([
                "-q",
                "--fail",
                "--silent",
                "--globoff",
                "--proto",
                "=https",
                "--max-filesize",
                "1048576",
                "--",
                url,
            ]);
            cmd
        }
        _ => bail!("invalid operation"),
    };
    let mut child = child
        .env_clear()
        .env("PATH", "/usr/sbin:/usr/bin:/bin")
        .env("HOME", "/tmp")
        .env("TMPDIR", "/tmp")
        .current_dir(jail.path())
        .kill_on_drop(true)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let status = tokio::select! {
        biased;
        _=cancel.wait_for(|v|*v)=>None,
        _=tokio::time::sleep(timeout)=>None,
        r=child.wait()=>Some(r?)
    };
    let Some(status) = status else {
        let _ = child.kill().await;
        bail!("operation cancelled or timed out")
    };
    ensure!(
        status.success(),
        "operation or sandbox failed ({status}) · no host fallback"
    );
    let mut files = s.files.clone();
    if formatted {
        files.collect(work.path(), &p.config, "")?;
    }
    Ok(files)
}

#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
pub async fn execute(
    _: &Project,
    _: &State,
    _: &Operation,
    _: std::time::Duration,
    _: tokio::sync::watch::Receiver<bool>,
) -> Result<Files> {
    bail!("no verified command sandbox on this platform")
}
