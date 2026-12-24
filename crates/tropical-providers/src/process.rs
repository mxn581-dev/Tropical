use serde_json::Value;
use std::{path::Path, process::Stdio, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    process::Command,
    sync::watch,
};
use tropical_core::{Event, Failure};
pub trait Adapter {
    fn args(&self) -> Vec<&'static str>;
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
}
pub struct Job<'a> {
    pub exe: &'a Path,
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
    command
        .args(adapter.args())
        .current_dir(job.cwd)
        .kill_on_drop(true)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(unix)]
    command.process_group(0);
    let mut child = command.spawn()?;
    let pid = child.id().unwrap_or_default();
    let mut stdin = child.stdin.take().unwrap();
    let mut reader = BufReader::new(child.stdout.take().unwrap().take(8 * 1024 * 1024));
    let input = adapter.input(job.prompt);
    let writer = tokio::spawn(async move { stdin.write_all(input.as_bytes()).await });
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
                emit(event)?;
            }
        }
        let status = child.wait().await?;
        Ok::<_, anyhow::Error>(if !status.success() {
            Some(stream.failure.unwrap_or(if status.code().is_none() {
                Failure::Crash
            } else {
                Failure::Unknown
            }))
        } else if !stream.completed && stream.failure.is_none() {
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
    #[cfg(unix)]
    if pid > 0 {
        // The child is its own process group leader. Also stop descendants retaining pipes.
        unsafe {
            libc::kill(-(pid as i32), libc::SIGKILL);
        }
    }
    #[cfg(windows)]
    if child.id().is_some() {
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .output()
            .await;
    }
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
