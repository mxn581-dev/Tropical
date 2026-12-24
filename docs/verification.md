# Tropical 0.2.0 audit and verification

23 December 2026 Pacific time. Ubuntu 24.04.5 x86-64 on WSL2, stable Rust 1.100.1. The [capability matrix](provider-capabilities.md) covers live results separately from the tests below. The [filtered event extract](live-evidence.json) preserves the order and outcomes observed during development.

## Daily use assessment

Useful for short, reviewed changes to explicitly selected files with Claude and Codex. The controlled handoff preserved a proposed file, sent the original objective, and resulted in a passing test command. It remains a limited environment for prolonged work. Large projects, native threads, interactive tool approvals, remote cancellation, unattended failover and extended use under real workloads remain unverified or unsupported. Manual selection applies between turns. A running turn must finish or be cancelled and reconciled first.

## Implementation audit

Reviewed all four crates, examples, manifests, lockfile, test harnesses, CI and documentation. Found no production mock dispatch. The fake executables live under tests and run on a temporary PATH. Earlier direct scratch writes simulated capabilities that the production prompts ordinarily forbid.

|Area|Finding and resolution|
|---|---|
|Native accounts|An installed CLI and a TOML checkbox could mask API mode. Common key and endpoint overrides now block inference. Claude requires first-party subscription auth. Codex checks ChatGPT login and ignores user config on exec. Qwen explicitly selects subscription mode. Antigravity checks native quota group visibility and rejects the observed Individual marker. These checks cannot attest to spending limits or detect every configuration.|
|Parsing and errors|Concatenated Codex commentary could invalidate a final proposal. The final complete message is used. Empty successes, malformed streams and unexpected trailing records fail closed. A quota-sounding sentence alone no longer authorizes failover. Qwen diagnostic messages are suppressed. Native permission requests terminate the attempt.|
|Streams|Claude text deltas and Antigravity fragments can update the screen without polluting durable history or duplicating the final answer. Antigravity tool steps and nested init model are recognized. Codex and Qwen show complete message blocks. Raw stderr and reasoning are discarded.|
|Routing and approval|An explicit selection could bypass future cooldowns. Only an explicit CLI retry without a new message can retry an unknown reset. The engine rechecks prior sharing and subscription consent, policy and selected bytes before transfers. Applying also verifies the original sharing policy and all selected baselines. A command follow-up requires explicit Codex selection, completed work and no pending proposals.|
|Journal and restart|A failed first turn could lose its session in the UI. The UI receives the session ID immediately. A new message resets completed status, retention excludes the session being resumed, and a switch records a checkpoint. Unchanged proposals no longer generate new file events. Terminal events, proposals, cooldown and status commit together. An injected SQLite abort verifies rollback.|
|Process lifecycle|Version and usage probes previously had unbounded capture or direct-child-only cleanup. They now use bounded streams, timeouts and the same process group or job object guard as inference. A Linux SIGINT test timed out under confinement with the original signal handler. The Unix CLI now polls an atomic SIGINT/SIGTERM flag and passes both inside and outside the sandbox. Detached descendants and abrupt parent death remain limitations.|
|Interface|Avoided stale provider and usage labels on fresh sessions, replaced raw optional values in status, added explicit account queries, bounded history loading, local session switching, multiline paste normalization, draft recovery, Unicode cursor navigation, inline code and expanded fenced highlighting. New output keeps scrollback open. Historical completion messages are labeled separately. The editor is code-point based and highlighting is heuristic. Terminal clipboard support uses normal selection and bracketed paste.|
|Installation|The executable directory was absent from the Rust toolchain PATH. The Unix installer uses the user's existing local bin directory, refuses conflicting files and symlinks and never edits startup scripts.|

## Automated and local checks

- Passed formatting, workspace Clippy with warnings denied, 18 Rust tests, debug build and locked workspace release build.
- All 28 Linux integration tests passed separately against debug, release and the installed binary. Tests use synthetic data only. They cover controlled and quota-triggered switches, unchanged proposals, terminal paste and switching, reopening completed sessions, account gates, permission and cooldown refusals, interruptions, child cleanup, SQLite history, redaction and reviewed command scope. The synthetic quota test changes 40 to 41 in scratch, simulates exhaustion, requires the receiver to see 41, then approves 42 and executes the Python assertion.
- The release installed at ~/.local/bin/tropical matched target/release/tropical byte for byte. From a separate checkout, version, doctor, providers, status and filtered usage ran. Temporary installs verified no-clobber behavior on conflicting files, symlinks and identical reinstall. The installed binary passed the additional unsandboxed SIGINT fixture.
- Windows x86_64-pc-windows-msvc cross-target Clippy passed with blake3/pure and LIBSQLITE3_SYS_USE_PKG_CONFIG=1 to skip the bundled C build. No Windows linking, terminal, process or provider execution was attempted. No remote CI or push.

## Measurements

One local release run with a Linux pseudo-terminal at 100 × 30. First launch to the help hint took 44.66 ms. Twenty warm launches measured 10.31 ms median and 10.66 ms p95. Idle resident memory was 8,640 KiB with 0.00% process CPU over five seconds at scheduler tick resolution.

The included synthetic 13 KiB benchmark measured 370 durable events/s and 933,888 bytes of growth over 2,000 events. Checkpoint serialization took 25.47 µs, handoff preparation 30.67 µs for 17,022 bytes, capture and staging 13.58 ms and reopen 891.63 µs. Provider startup and inference are excluded. These measurements do not establish long-session performance.

## Reproduce without inference

```sh
cargo fmt --all
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build
python3 tests/integration.py
cargo build --release --workspace --locked
TROPICAL_BIN=target/release/tropical python3 tests/integration.py
python3 tests/startup.py
cargo run --locked --release -p tropical-core --example measure
```

The Python harness requires Linux, Git and Python 3. Read the [security notes](security.md) before enabling native inference. Never induce a real limit for testing.
