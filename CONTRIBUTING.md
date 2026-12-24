# Contributing to Tropical

A useful change starts with something another developer can reproduce. For a terminal bug, include the terminal size and the keys you pressed. For a routing bug, describe the policy, expected provider and observed result using fictional data.

Read the [code of conduct](CODE_OF_CONDUCT.md) and [development instructions](AGENTS.md). Follow the [security policy](SECURITY.md) for vulnerabilities.

## Local checks

Use stable Rust with rustfmt and Clippy, Git and a C compiler for bundled SQLite. From the workspace root, run the following checks.

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

On Linux, build the CLI and run the Python 3 integration suite. The installer tests use a disposable binary and destination.

```sh
cargo build
python3 tests/integration.py
python3 tests/install.py
```

For UI work, see the [tmux fixture tour](docs/terminal.md#reproducing-the-fixture-tour). For documentation changes, check relative links, image descriptions, both GitHub themes and a phone-width rendering.

## Working with providers

- Keep protocol translation in `tropical-providers`. Verify command flags against installed help and public vendor documentation. Record which versions you checked.
- Use temporary homes, a private PATH and synthetic repositories for fault injection. Never exhaust an account for a test. Preserve native credentials, configuration and billing choices.
- Keep provider allowlists, handoff consent, review and cooldown checks on every path. Commit each projection change and its events together. See the [architecture notes](docs/architecture.md).
- Use a minimal synthetic fixture to reproduce a provider event. Exclude raw streams, private prompts, transcripts, exports, tokens, account details and identifying paths.

## Opening a pull request

Describe what changes for the person at the terminal and why. Include the smallest reproduction, list checks you ran and identify anything you could not verify. Separate real observations from fixture results. For a visual change, attach a sanitized before and after. Update the [documentation](docs/README.md) if behavior changes.
