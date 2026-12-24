# Tropical

A local-first Rust terminal for continuing coding tasks across installed agent CLIs. Start in a project, select a few text files, and review proposed changes before writing them back. The SQLite journal survives restarts. Automatic handoff requires sharing permission from every provider involved.

**0.1 development preview.** Discovery was verified with all four installed Linux CLIs. Model turns, quota transitions and cross-provider recovery have been tested with fixtures only. Native billing and account eligibility remain under the control of the CLIs. Tropical cannot guarantee zero charges. Keep providers disabled unless you have verified your account, disabled any unwanted overage or fallback and confirmed the CLI is safe for this project.

## Install and launch

Use stable Rust with a C compiler for bundled SQLite, Git and a terminal. On Windows use the MSVC toolchain with Visual Studio C++ build tools. The same Cargo commands work in PowerShell and Bash. On the audited WSL machine, load the new tools in the current Bash shell with `source "$HOME/.cargo/env"`.

```sh
cargo install --locked --path crates/tropical-cli
tropical version
tropical doctor
cd /path/to/your/project
tropical init
tropical config
tropical
```

Alternatively run `cargo build --release --locked` at the workspace root. The single executable is `target/release/tropical` or `target\release\tropical.exe`. Launch it by absolute path in the desired project. No database service is needed.

`init` creates an external local policy and refuses to overwrite it. `config` prints its location. All providers start disabled, with no files selected. Before enabling one, read the [trust boundaries](docs/security.md). Configure the existing sign-in in the provider's own application. Tropical does not sign in, choose billing accounts, buy credits, or switch to API keys.

## First task

Edit the generated TOML in a trusted editor. For example, set `files = ["src/main.rs"]` at the top for an existing project. Under `[providers.codex]` set `enabled = true` and `subscription_confirmed = true` after verifying that CLI's billing and permissions. Leave sharing off for a single-provider session.

```sh
tropical route codex
tropical run --provider codex "Review src/main.rs and propose a small improvement"
tropical sessions
tropical status
tropical usage
tropical diff
```

`diff` shows the session ID, proposed text changes and current approval digest. Inspect each change. Applying replaces **one** selected file, or creates a selected missing file. Substitute the printed values for ID and DIGEST.

```sh
tropical apply ID src/main.rs --approve DIGEST
tropical diff ID
tropical note ID test "cargo test passed after review"
tropical resume ID --message "Explain the remaining risks"
```

Run tests independently before recording a result. Tropical never executes suggested commands for you. A successful turn means the CLI signalled completion. It does not certify a correct patch or passing tests.

To enable failover, authorize each desired provider separately and set `share_handoff = true` for all participants. Set router priority, then use `tropical route auto`. A confirmed quota rejection can move the selected text and bounded conversation to another authorized CLI. Ordinary rate limits stop the run. Inspect `tropical export ID` for routing records, `tropical handoff ID` for the continuation package and `tropical resume ID` to resume. Without an ID these commands use the most recently updated session. For an interrupted operation, inspect changes and outside effects before `tropical resume ID --reviewed`. When a reset time is unknown and you have verified recovery, `tropical resume ID --provider codex` explicitly retries that provider.

## In the terminal

Type `/help`. Enter submits, Ctrl-J inserts a newline, arrows recall prompts, PgUp/PgDn scroll, End returns to the bottom, Ctrl-T toggles tool details and Esc cancels work. Ctrl-C cancels while working and exits while idle. Set `NO_COLOR=1` for monochrome.

- `/provider [name]` selects an initial provider for the UI. `/route [policy]` persists a policy. `/models antigravity` explicitly queries the native model list.
- `/status`, `/usage`, `/sessions`, `/resume [id]` and `/new` inspect or change sessions. Resuming unfinished work can submit a turn.
- `/checkpoint`, `/context`, `/handoff`, `/compact` and `/diff` inspect or reduce local context. Compaction keeps four recent messages for subsequent turns and preserves the journal.
- `/settings` prints effective settings. `/clear` clears only the view. `/exit` closes the terminal.

## Reference

[Configuration](docs/configuration.md) · [Architecture](docs/architecture.md) · [Provider audit](docs/provider-capabilities.md) · [Security](docs/security.md) · [Verification, measurements and gaps](docs/verification.md) · [Developer instructions](AGENTS.md)

MIT license. Independent implementation. No affiliation with provider vendors.
