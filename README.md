# Tropical

A local-first Rust terminal for continuing coding tasks across installed agent CLIs. Start in a project, select a few text files, and review proposed changes before writing them back. The SQLite journal survives restarts. Automatic handoff requires sharing permission from every provider involved.

**0.2.0** supports reviewed, small-file tasks. A live Claude → Codex handoff preserved the first proposal, completed a second file and passed four Python assertions. Claude then recovered the result. Qwen rejected the only request due to an existing weekly limit. Antigravity showed Individual tier, so inference was skipped. [See the capability matrix and evidence](docs/provider-capabilities.md). Automatic quota failover has only been simulated. Native account limits and overages remain the user's responsibility.

## Install and launch

Use stable Rust with a C compiler for bundled SQLite, Git and a terminal. On Windows use the MSVC toolchain with Visual Studio C++ build tools. The Cargo commands work in PowerShell and Bash. On the audited WSL machine, load the new tools in the current Bash shell with `source "$HOME/.cargo/env"`.

```sh
./install.sh
tropical version
tropical doctor
cd /path/to/your/project
tropical init
tropical config
tropical
```

The Unix installer publishes a release binary at `~/.local/bin/tropical` and leaves shell configuration alone. That directory must be on PATH. Set `TROPICAL_BIN_DIR` to a different absolute directory if needed. An identical installation is accepted. For a different existing executable or a symlink it stops without replacing anything. With a prebuilt release use `./install.sh --from-release`. On Windows use `cargo install --locked --path crates/tropical-cli`.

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

Run tests independently before recording a result. Tropical never executes shell text from replies. For a trusted, reviewed checkout with no pending proposals you can explicitly permit a single Codex follow-up to use its native read-only sandbox. This suppresses automatic failover for the turn. For example, with test.py and its imports selected, use `tropical resume ID --provider codex --read-only-commands --message "Run python3 -B test.py once and report the result"`. The prompt limits the requested command. Native sandbox permissions determine actual access. A successful turn means the CLI signalled completion. It does not certify a correct patch or passing tests.

To enable failover, authorize each desired provider separately and set `share_handoff = true` for all participants. Set router priority, then use `tropical route auto`. A confirmed quota rejection can move the selected text and bounded conversation to another authorized CLI. Ordinary rate limits stop the run. Inspect `tropical export ID` for routing records, `tropical handoff ID` for the continuation package and `tropical resume ID` to resume. Without an ID these commands use the most recently updated session. For an interrupted operation, inspect changes and outside effects before `tropical resume ID --reviewed`. When a reset time is unknown and you have verified recovery, `tropical resume ID --provider codex` explicitly retries that provider.

## In the terminal

Type `/help`. Enter submits, Ctrl-J inserts a newline, Up/Down recall prompts, Left/Right edit, Ctrl-A/E jump within a line, Ctrl-Y inserts the last reply into the draft, PgUp/PgDn scroll, Ctrl-End returns to the bottom, Ctrl-T toggles tool details and Esc cancels work. Ctrl-C cancels while working and exits while idle. Use terminal selection to copy and bracketed paste for multiline text. Set `NO_COLOR=1` for monochrome.

- Between turns use `/provider claude`, `/provider codex`, `/provider antigravity` or `/provider qwen`. Send a follow-up to continue the current session. Both sides must consent to sharing. Tropical checkpoints before changing providers. Selecting a name alone sends no prompt. `/route [policy]` persists a policy. `/models antigravity` explicitly queries the native model list.
- `/status`, `/usage`, `/sessions`, `/switch [id]` and `/new` inspect or change sessions locally. `/resume [id]` can submit unfinished work. From the shell, `tropical resume` opens a completed session in a terminal or prints a summary when redirected.
- `/usage codex`, `/usage claude` and `/usage antigravity` explicitly query native reports. From the shell use `tropical usage --codex --claude --antigravity`. An unknown field means the CLI did not provide usable data.
- `/checkpoint`, `/context`, `/handoff`, `/compact` and `/diff` inspect or reduce local context. Compaction keeps four recent messages for subsequent turns and preserves the journal.
- `/settings` prints effective settings. `/clear` clears only the view. `/exit` closes the terminal.

## Reference

[Configuration](docs/configuration.md) · [Architecture](docs/architecture.md) · [Provider audit](docs/provider-capabilities.md) · [Security](docs/security.md) · [Verification, measurements and gaps](docs/verification.md) · [Developer instructions](AGENTS.md)

MIT license. Independent implementation. No affiliation with provider vendors.
