use serde_json::Value;
use std::{path::Path, process::Stdio, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    process::Command,
    sync::watch,
};
use tropical_core::{Effort, Event, Failure};
pub trait Adapter {
    fn command_report(&self, _: &Value) -> bool {
        false
    }
    fn scratch_event(&self, _: &Value) -> bool {
        false
    }
    fn args(&self) -> Vec<&'static str>;
    fn configure_effort(
        &self,
        level: Effort,
        _cwd: &Path,
        _args: &mut Vec<&str>,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            level == Effort::Default,
            "this adapter has no effort override"
        );
        Ok(())
    }
    fn unattended_args(&self) -> anyhow::Result<Vec<&'static str>> {
        anyhow::bail!("no unattended adapter")
    }
    fn input(&self, prompt: &str) -> String {
        prompt.into()
    }
    fn translate(&self, data: &Value, state: &mut Stream) -> Vec<Event>;
}
#[derive(Default)]
pub struct Stream {
    pub completed: bool,
    pub failure: Option<Failure>,
    pub reset: Option<u64>,
    pub text: bool,
    pub model: Option<String>,
    pub pending: String,
    pub weekly_diagnostic: bool,
}
pub struct Job<'a> {
    pub exe: &'a Path,
    pub unattended: bool,
    pub effort: Effort,
    pub review_scratch: bool,
    pub allow_reported_commands: bool,
    pub model: Option<&'a str>,
    pub cwd: &'a Path,
    pub prompt: &'a str,
    pub timeout: Duration,
    pub cancel: watch::Receiver<bool>,
}
pub async fn execute(
    adapter: &impl Adapter,
    mut job: Job<'_>,
    mut emit: impl FnMut(Event) -> anyhow::Result<()>,
) -> anyhow::Result<Stream> {
    let mut command = Command::new(job.exe);
    let mut args = if job.unattended {
        adapter.unattended_args()?
    } else {
        adapter.args()
    };
    adapter.configure_effort(job.effort, job.cwd, &mut args)?;
    if let Some(model) = job.model {
        let pos = args.len() - usize::from(args.last() == Some(&"-"));
        args.splice(pos..pos, ["--model", model]);
    }
    command
        .args(args)
        .current_dir(job.cwd)
        .kill_on_drop(true)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let (mut child, _tree) = spawn(&mut command)?;
    let mut stdin = child.stdin.take().unwrap();
    let mut reader = BufReader::new(child.stdout.take().unwrap().take(8 * 1024 * 1024));
    let input = adapter.input(job.prompt);
    let mut writer = tokio::spawn(async move { stdin.write_all(input.as_bytes()).await });
    let mut stream = Stream::default();
    let work = async {
        let mut buf = Vec::new();
        loop {
            buf.clear();
            if (&mut reader)
                .take(512 * 1024)
                .read_until(b'\n', &mut buf)
                .await?
                == 0
            {
                break;
            }
            if buf.len() >= 512 * 1024 || reader.get_ref().limit() == 0 {
                return Ok(Some(Failure::Malformed));
            }
            if buf.iter().all(u8::is_ascii_whitespace) {
                continue;
            }
            let Ok(v) = serde_json::from_slice::<Value>(&buf) else {
                return Ok(Some(Failure::Malformed));
            };
            if !v.is_object() {
                return Ok(Some(Failure::Malformed));
            }
            for event in adapter.translate(&v, &mut stream) {
                if (job.unattended
                    || !((job.allow_reported_commands && adapter.command_report(&v))
                        || (job.review_scratch && adapter.scratch_event(&v))))
                    && matches!(
                        event,
                        Event::ToolStarted(_) | Event::ToolCompleted(_) | Event::CommandExecuted(_)
                    )
                {
                    emit(Event::PermissionRequested("native tools blocked".into()))?;
                    return Ok(Some(Failure::Denied));
                }
                let deny = matches!(event, Event::PermissionRequested(_));
                emit(event)?;
                if deny {
                    return Ok(Some(Failure::Denied));
                }
            }
        }
        let delivered = (&mut writer).await?.is_ok();
        let status = child.wait().await?;
        if status.code().is_none() {
            return Ok(Some(Failure::Crash));
        }
        if !delivered && stream.failure.is_none() {
            return Ok(Some(Failure::Unknown));
        }
        Ok::<_, anyhow::Error>(if !status.success() {
            Some(stream.failure.unwrap_or(Failure::Unknown))
        } else if (!stream.completed || !stream.text) && stream.failure.is_none() {
            Some(Failure::Unknown)
        } else {
            stream.failure
        })
    };
    let result = tokio::select! {biased;
    _=job.cancel.wait_for(|c|*c)=>Ok(Some(Failure::Cancelled)),
    _=tokio::time::sleep(job.timeout)=>Ok(Some(Failure::Timeout)),
    r=work=>r
    };
    writer.abort();
    let _ = child.kill().await;
    stream.failure = result?;
    Ok(stream)
}

#[cfg(unix)]
#[tokio::test]
async fn hangs_are_bounded() {
    struct Hang;
    impl Adapter for Hang {
        fn args(&self) -> Vec<&'static str> {
            vec!["10"]
        }
        fn translate(&self, _: &Value, _: &mut Stream) -> Vec<Event> {
            vec![]
        }
    }
    let (_tx, cancel) = watch::channel(false);
    let job = Job {
        exe: Path::new("/bin/sleep"),
        unattended: false,
        effort: Effort::Default,
        review_scratch: false,
        allow_reported_commands: false,
        model: None,
        cwd: Path::new("/tmp"),
        prompt: "",
        cancel,
        timeout: Duration::from_millis(30),
    };
    assert_eq!(
        execute(&Hang, job, |_| Ok(())).await.unwrap().failure,
        Some(Failure::Timeout)
    );
}

#[cfg(windows)]
fn contain(child: &tokio::process::Child) -> std::io::Result<std::os::windows::io::OwnedHandle> {
    use std::{
        io,
        mem::size_of,
        os::windows::io::{FromRawHandle, OwnedHandle},
        ptr,
    };
    use windows_sys::Win32::System::JobObjects::*;
    let process = child
        .raw_handle()
        .ok_or_else(|| io::Error::other("missing process handle"))?;
    // SAFETY: CreateJobObject returns a new owned handle. SetInformation reads
    // the typed structure during this call. The child handle is borrowed.
    unsafe {
        let raw = CreateJobObjectW(ptr::null(), ptr::null());
        if raw.is_null() {
            return Err(io::Error::last_os_error());
        }
        let owner = OwnedHandle::from_raw_handle(raw);
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if SetInformationJobObject(
            raw,
            JobObjectExtendedLimitInformation,
            ptr::from_ref(&limits).cast(),
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        ) == 0
            || AssignProcessToJobObject(raw, process) == 0
        {
            return Err(io::Error::last_os_error());
        }
        Ok(owner)
    }
}

// Keep the group guard alive even when a future is dropped during cancellation.
#[cfg(unix)]
pub(crate) struct Tree(u32);
#[cfg(unix)]
impl Drop for Tree {
    fn drop(&mut self) {
        if self.0 > 0 {
            // SAFETY: this is the process group created below, never our own.
            unsafe {
                libc::kill(-(self.0 as i32), libc::SIGKILL);
            }
        }
    }
}
#[cfg(windows)]
pub(crate) type Tree = std::os::windows::io::OwnedHandle;

pub(crate) fn spawn(command: &mut Command) -> anyhow::Result<(tokio::process::Child, Tree)> {
    #[cfg(unix)]
    command.process_group(0);
    #[cfg(target_os = "linux")]
    {
        let parent = std::process::id();
        // SAFETY: use only async-signal-safe syscalls between fork and exec.
        unsafe {
            command.pre_exec(move || {
                if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) != 0
                    || libc::getppid() as u32 != parent
                {
                    libc::_exit(125)
                }
                Ok(())
            });
        }
    }

    let child = command.kill_on_drop(true).spawn()?;
    #[cfg(windows)]
    let tree = contain(&child)?;
    #[cfg(unix)]
    let tree = Tree(child.id().unwrap_or_default());
    Ok((child, tree))
}
