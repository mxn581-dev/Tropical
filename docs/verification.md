# Tropical terminal redesign verification

## Seasonal Coco

The Linux release matched the reinstalled executable byte for byte. Formatting, workspace Clippy with warnings denied, 34 Rust tests, 36 integration tests, 11 permission tests, installer checks, the startup benchmark and the four-size terminal tour passed. Calendar tests supplied dates around December 15, December 27, January 1 and January 6 in three different years. The tests include a century rollover. No system clock changes were needed.

`python3 tests/season.py /tmp/coco` captures a temporary tmux session. Set `TROPICAL_BIN` to test an installed executable. The checks exercise the local date, manual selections, persistence across restart, preview and dismissal, live resizing, motion stopping on input and reduced motion. The [comparison images](terminal.md#seasonal-coco) render captured terminal cells. Provider discovery and replies use a fixture. In a separate 100 × 30 PTY, the installed Christmas welcome screen showed no additional redraw bytes and 0.00% CPU at process tick resolution over five seconds after the motion ended.

Both seasonal SVGs were rendered locally at 1440 × 360 and visually inspected. Hosted GitHub rendering and native Windows or macOS terminals were outside this check.

## Previous reports

See the [current permission profiles, native mapping, verification limits and previews](permissions.md). The older observations below describe the builds tested at the time.

## Permissions and reasoning effort

The Linux x86-64 build passed formatting, Clippy with warnings denied, 30 Rust tests, 36 integration tests and 11 permission and effort tests. The installer checks and release startup benchmark passed. The installed binary matched the locked release byte for byte. The installed terminal tour exercised the effort picker, mid-conversation changes, switching sessions and reset at 80 × 24, 100 × 30, 120 × 40 and 160 × 50. The [effort previews](permissions.md#terminal-previews) use the 100 × 30 captures with a sample temporary path.

Git repositories, file writes, isolation checks, journal recovery and terminal interaction ran locally. Provider replies and failovers used fixtures. The tests checked the arguments and temporary settings for six effort choices on each adapter. Native checks covered installed help and Qwen’s settings loader. No live model requests were made to measure the resulting reasoning budget.

## Previous terminal checks

The [terminal gallery and acceptance report](terminal.md) cover the installed redesign, including its live two-provider check and separate fixture tests. The following measurements and test counts describe earlier builds.

# Earlier Tropical 0.3.0 verification

23 December 2026 Pacific time, Linux x86-64 under WSL, stable Rust 1.100.1. [Live evidence](field-check.md) and the [capability matrix](provider-capabilities.md) separate native account and inference observations from the simulations below.

## What to rely on

The reviewed workflow is usable for small explicitly selected text files. The genuine Qwen → Claude recovery ran on 0.2.0. A 0.3.0 development invocation read its cooldown and ran one unattended Codex step. No limit was induced, no real failed request was repeated, and no provider settings were changed. The final release has fixture coverage of those paths. This is not evidence of full-night reliability, universal provider support, or remote exactly-once execution.

## Automated checks

* Formatting and workspace Clippy with warnings denied passed. All 23 Rust tests and 36 Linux integration tests passed on the development tree, with integration repeated against the locked release and installed binary. Installer tests cover a first install, identical reinstall, conflict refusal, backed-up replacement and symlink refusal. The installed executable matched the release byte for byte. The packaged configuration matched generated defaults.
* Temporary Git repositories and a separate PATH exercised real subprocesses with synthetic streams. Coverage includes quota cooldowns across invocations, automatic and explicit transfers, API and subscription blocks, revoked consent, approvals, known reset refusal, malformed streams, network failure, active-operation interruption, timeouts, cancellation and process-group cleanup, application SIGKILL during writes and fallback, and reopening committed proposals. An injected SQLite transaction abort checks event/projection/cooldown rollback. A separate process exited inside an uncommitted UPDATE. The original projection survived and integrity_check returned ok. Two concurrent project roots retained distinct objectives and baselines. Same-project concurrent writers are refused.
* Automation fixtures cover incremental proposals, stop-on-proposal, retry, switch, turn and runtime ceilings, directory and provider restrictions, inspection-only refusal of edits, required-change verification, explicit resume and permission stops. Overnight coverage uses short tasks only.
* Windows x86_64-pc-windows-msvc cross-target Clippy passed with blake3/pure and LIBSQLITE3_SYS_USE_PKG_CONFIG=1. Windows linking, terminal rendering and provider operations were not exercised. No remote CI or push.

## Fifty sequential simulated transfers

`Handoff.test_long_session` starts at zero, then alternates a Python provider fixture between Claude and Codex on each of 51 different objectives. Five attempts end with a network failure during an open file operation. Ordinary resume is refused. Reviewed continuation proceeds from the last staged value. Four explicit compactions supplement automatic compaction.

|Measurement|Release observation|
|---|---|
|Receiver checks|50/50 valid original goals, step transitions, instructions, prior file bytes, checkpoints and nine structured memory fields|
|Duplicate staged changes|0 extra file events, 51 distinct increments and 51 assistant replies. The five interrupted attempts were explicitly retried.|
|Retained history|507 events including 51 user messages and five interruptions. The checkout remained unchanged.|
|Actual successful receiver prompts|3,047 bytes median, 4,378 maximum, including file text and instructions|
|Successful resume latency|155.8 ms median and 166.2 ms p95 installed. A run alongside builds and tests measured 196.5 ms median and 365.6 ms p95.|

Latency includes CLI startup, Git, sign-in fixtures, process launch and durable writes. It excludes manual reconciliation time, failed attempts and real inference. The guard checks every passed anchor with a known answer. It does not measure semantic understanding, exact recall of arbitrary conversation, or duplication of remote work. Chapter excerpts are lossy. Pin critical facts and consult the full journal when needed.

## Local performance

Single release samples on the same host before and during development. Startup used a 100 × 30 Linux PTY, 20 warm launches and five seconds idle. The core example uses synthetic 13 KiB text and 2,000 repeated assistant events. The figures are sensitive to filesystem and build contention.

|Measurement|0.2.0 rerun|0.3.0|
|---|---:|---:|
|First launch to help hint|54.38 ms|51.20 ms|
|Warm median / p95|10.45 / 11.02 ms|10.72 / 12.22 ms|
|Idle resident memory|8,768 KiB|8,924 KiB|
|Idle CPU at tick resolution|0.00%|0.00%|
|Durable events per second|379|351|
|SQLite growth|933,888 B|954,368 B|
|Checkpoint serialization|25.50 µs|40.36 µs|
|Handoff preparation|42.13 µs|37.97 µs|
|Handoff size|17,022 B|18,544 B|
|Capture, prepare and stage|12.42 ms|12.40 ms|
|Reopen and load|953.95 µs|926.77 µs|

The richer projection coincided with 7.4% lower sustained write throughput, 58% slower checkpoint serialization and 8.9% larger handoffs on this repeated-message sample. Warm startup p95 increased 1.20 ms. These single runs cannot isolate causality. The local dashboard scans retained records and may slow down in very large journals.

## Terminal review

I compared documented interaction patterns from [OpenCode](https://opencode.ai/docs/tui/), [Claude Code](https://code.claude.com/docs/en/interactive-mode) and [Pi](https://pi.dev/docs/latest/keybindings) with Tropical's editor, session flow, activity feedback and recovery. Version 0.2 required typing provider names and copying session IDs, used Up/Down only for history, and re-rendered the entire visible transcript on each preview. Version 0.3 adds filterable pickers, path and command completion, vertical editing, session prompt recall, explicit OSC 52 copy, mouse scrolling and smaller redraws. The charcoal background, mint headings and palm, mango selection and coral warnings remain consistent. The failover view shows the unknown reset and checkpoint during routing.

The earlier renderer had five synthetic previews. See the [current PTY captures](terminal.md). The PTY test covers switching, paste, streaming, reopening, picker navigation, completion and note entry. The test backend exercises narrow and wide sizes. A release burst of 10,000 messages plus 10,000 deltas across 100 frames took 298 ms on the in-memory backend. This excludes terminal transport, SQLite and inference. Mouse events, clipboard delivery and subjective flicker were not measured on a physical terminal. Clipboard support depends on the terminal and multiplexer. Mouse capture may require Shift for host selection. Highlighting is heuristic, edits are Unicode code-point based, tool folding is global and Codex/Qwen refresh by message. Explicit native reports can briefly block terminal input.

## Reproduce without inference

```sh
cargo fmt --all
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build
python3 tests/integration.py
python3 tests/install.py
cargo build --release --workspace --locked
TROPICAL_BIN=target/release/tropical python3 tests/integration.py
python3 tests/startup.py
cargo run --release --locked -p tropical-core --example measure
cargo test --release -p tropical-tui burst_rendering -- --nocapture
```

The earlier 0.2.0 audit follows for historical comparison.

---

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
