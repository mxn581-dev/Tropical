# Verification report · 23 December 2026

Tested on Ubuntu 24.04.5 x86_64, WSL2, Rust stable 1.100.1. The local install used `cargo install --locked --path crates/tropical-cli --root target/dist`. Rust crates were pre-fetched, then verified offline.

|Area|Result and scope|
|---|---|
|Format and lint|cargo fmt --all --check and workspace Clippy, all targets with warnings denied, passed|
|Rust tests|13 passed across core, providers and TUI|
|Linux integration|15 passed with the release installation and isolated fake executables|
|Terminal|Ratatui test backend resize coverage and Linux pseudo-terminal startup, help and exit checks|
|Native discovery|Real codex 0.180.0, claude 2.1.352, agy 1.5.31 and qwen 0.30.3 reported versions. Local help checked.|
|Native inference|No live tasks, account queries or deliberate quota consumption. No authenticated execution or live failover claim.|
|Windows|Cross-target type checking and Clippy passed for x86_64-pc-windows-msvc using blake3/pure and LIBSQLITE3_SYS_USE_PKG_CONFIG=1. This bypasses the bundled C build for checking. Linking, process cleanup, native adapters and terminal behavior require Windows execution. A CI workflow is included and has not run here.|

The end-to-end fixture starts with an uncommitted file containing 40. A fake Codex tool writes 41 into scratch and reports exhaustion. A fake Claude checks for 41 in both the prompt and staged bytes before writing 42. The test checks checkpoint ordering, refuses a stale approval after a local edit, applies the approved proposal once, rejects repeat approval and executes the temporary repository's test. These direct scratch writes simulate tool effects. The real conservative adapters normally request JSON replacements. A separate fixture covers this path.

Additional cases cover unknown quota, explicit recovery after full exhaustion, unavailable executables, incomplete tool events, timeouts, malformed data, network errors, process death, partial replies, generic rate limits, blocked permission requests, provider consent, changed policy, switch cap, manual routing, other provider streams and an optional Codex quota exchange. Two tests kill the Tropical parent, after a completed first tool and while the receiving CLI is active. They recover the staged proposal, enforce the review gate and resume without changing the source file. A competing writer is refused.

## Measurements

Single workstation release results. The startup benchmark measures process launch to a rendered /help hint on a 100 by 30 Linux pseudo-terminal with no provider probes. Cold means a fresh data directory. OS caches were not flushed. The second benchmark uses one synthetic 13 KiB file in an ordinary temporary Git repository, local full-sync SQLite and 2,000 assistant events with 128-byte payloads.

|Metric|Observed|
|---|---:|
|First startup|47.57 ms|
|Warm startup, 20 launches|10.35 ms median, 10.63 ms p95|
|Idle resident memory, excluding children|8,376 KiB|
|Idle process CPU over five seconds|0.00% at scheduler tick resolution|
|Durable event append throughput|392 events/s|
|Database growth after close, 2,000 events|933,888 bytes|
|Serialize materialized checkpoint, 500 iterations|25.61 µs mean|
|Construct handoff, 500 iterations|31.54 µs mean|
|Context package|16,964 bytes|
|Capture files and Git, prepare and stage, 30 iterations|13.58 ms mean|
|Reopen SQLite and load state, 100 iterations|993.06 µs mean|

The measured startup, idle and preparation targets were met on this workload. Handoff timings exclude provider launch, model time, remote reconciliation and subprocess shutdown. The benchmark does not predict performance on large repositories, network filesystems or Windows.

## Reproduce

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --release --locked
TROPICAL_BIN=target/release/tropical python3 tests/integration.py -v
python3 tests/startup.py
cargo run --locked --release -p tropical-core --example measure
```

The Python harness requires Linux, Git and Python 3. It creates temporary fake providers on an isolated PATH. For an optional real smoke test use a separate empty test directory with a fresh policy, no selected files, one verified native subscription, manual routing and a 20-second timeout. Run `tropical run --provider codex "Reply with OK only"` once. This consumes real usage and may be billable. Never force an exhaustion event.

## Remaining work

- Validate each native turn, subscription-only behavior and current event schema with authorized opt-in accounts. Detect more provider-specific rejections only after obtaining safe evidence. No common authoritative balance API is assumed.
- Expand isolation and process supervision, test permission equivalence across providers, validate Windows native executables and consider safely supporting Windows package-manager shims. Current discovery expects .exe on Windows. Network access and native hooks are outside Tropical's complete control.
- Native thread resumption, interactive tool approval bridges, automatic repository discovery and autonomous command/test execution are unavailable. Recovery uses a fresh local handoff. Run tests independently and record important results with `note`.
- Improve editor navigation, syntax highlighting and Markdown beyond the current subset. UI tool details display only normalized events. There is no raw terminal replay, automatic reset timer, animated mascot, background service or automatic summary generator.
- Add schema migrations, stronger secret handling and secure temporary-state recovery. Validate high-volume and adversarial workloads. Review the [security notes](security.md) before sharing source material.
- Establish a signed release process. Local binaries are unsigned and the included CI configuration has not executed remotely.
