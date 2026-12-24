use anyhow::Result;
use std::{fs, hint::black_box, process::Command, time::Instant};
use tropical_core::*;

fn mean_us(n: u32, mut f: impl FnMut() -> Result<()>) -> Result<f64> {
    let start = Instant::now();
    for _ in 0..n {
        f()?
    }
    Ok(start.elapsed().as_secs_f64() * 1e6 / n as f64)
}
fn main() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    anyhow::ensure!(
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status()?
            .success(),
        "requires git"
    );
    let path = root.join("history.sqlite");
    let mut db = Store::open(&path)?;
    let config = Config {
        files: vec!["example.rs".into()],
        ..Config::default()
    };
    fs::write(root.join("example.rs"), "fn unit() {}\n".repeat(1024))?;
    let mut s = State::new(
        "Review sample".into(),
        vec![],
        Files::capture(&root, &config)?,
        String::new(),
    );
    db.append(&mut s, Event::SessionStarted)?;
    drop(db);
    let initial = path.metadata()?.len();
    let mut db = Store::open(&path)?;
    let elapsed = mean_us(2000, || {
        db.append(&mut s, Event::AssistantMessage("a".repeat(128)))
    })?;
    drop(db);
    println!(
        "events/s {:.0}, 2000-event growth {} bytes",
        1e6 / elapsed,
        path.metadata()?.len() - initial
    );
    println!(
        "checkpoint serialization {:.2} us",
        mean_us(500, || {
            black_box(serde_json::to_vec(&s)?);
            Ok(())
        })?
    );
    println!(
        "handoff {:.2} us, {} bytes",
        mean_us(500, || {
            black_box(s.handoff()?);
            Ok(())
        })?,
        s.handoff()?.len()
    );
    println!(
        "capture, prepare and stage {:.2} ms",
        mean_us(30, || {
            s.files = Files::capture(&root, &config)?;
            black_box(s.handoff()?);
            let _dir = s.files.stage()?;
            Ok(())
        })? / 1000.
    );
    println!(
        "reopen and load {:.2} us",
        mean_us(100, || {
            black_box(Store::open(&path)?.get(None)?);
            Ok(())
        })?
    );
    Ok(())
}
