<!-- seasonal-hero:start -->
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/branding/banner-light.svg">
    <img width="100%" src="docs/assets/branding/banner.svg" alt="Tropical — Coco the palm tree on a small island at sunset">
  </picture>
</p>

<h3 align="center">Enjoy your vacation. We'll&nbsp;handle&nbsp;the&nbsp;agents.</h3>
<!-- seasonal-hero:end -->

<p align="center">An open-source, subscription-aware coding agent orchestrator built in Rust.</p>

<p align="center">
  <a href="CHANGELOG.md"><img alt="Version 0.3.0" src="https://img.shields.io/badge/version-0.3.0-16765b?labelColor=243534"></a>
  <a href=".github/workflows/check.yml"><img alt="CI targets Linux and Windows" src="https://img.shields.io/badge/CI-Linux%20%7C%20Windows-25678c?labelColor=243534"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-16765b?labelColor=243534"></a>
  <a href="Cargo.toml"><img alt="Stable Rust" src="https://img.shields.io/badge/Rust-stable-984328?labelColor=243534"></a>
  <a href="#quick-start"><img alt="Verified runtime on Linux" src="https://img.shields.io/badge/runtime-Linux-25678c?labelColor=243534"></a>
</p>

<p align="center">
  <a href="#quick-start"><strong>Quick Start</strong></a> ·
  <a href="docs/README.md">Documentation</a> ·
  <a href="#supported-providers">Providers</a>&nbsp;·&nbsp;<a href="#contributing">Contributing</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/branding/terminal/continued.png">
    <img width="92%" src="docs/assets/branding/terminal/demo.gif" alt="Tropical demo with simulated providers. Codex writes a Python function, Claude continues with tests and all three checks pass locally.">
  </picture>
  <br>
  <sub>Simulated providers and weekly limit · Real local Python checks · <a href="#screenshots">View stills</a></sub>
</p>

Start a task in Codex, ask Claude Code to check the edge cases, then pick up where you left off tomorrow. **Tropical keeps the conversation in one terminal.** It uses your installed agent CLIs and saves project history locally. Google Antigravity and Qwen Code have [partial support](#supported-providers).

## Features

<table>
  <tr>
    <td align="center" valign="top" width="33%"><img src="docs/assets/branding/icons/compass.svg" width="56" alt=""><br><sub><strong>SMART ROUTING</strong></sub><br>Route tasks by priority or quota.</td>
    <td align="center" valign="top" width="33%"><img src="docs/assets/branding/icons/chest.svg" width="56" alt=""><br><sub><strong>PERSISTENT MEMORY</strong></sub><br>Resume with saved goals and notes.</td>
    <td align="center" valign="top" width="33%"><img src="docs/assets/branding/icons/island.svg" width="56" alt=""><br><sub><strong>LOCAL-FIRST</strong></sub><br>Store history on your device.</td>
  </tr>
  <tr>
    <td align="center" valign="top"><img src="docs/assets/branding/icons/current.svg" width="56" alt=""><br><sub><strong>AUTOMATIC HANDOFF</strong></sub><br>Switch at known quota limits.</td>
    <td align="center" valign="top"><img src="docs/assets/branding/icons/terminal.svg" width="56" alt=""><br><sub><strong>INTERACTIVE TERMINAL</strong></sub><br>Find chats and change models.</td>
    <td align="center" valign="top"><img src="docs/assets/branding/icons/crab.svg" width="56" alt=""><br><sub><strong>BUILT IN RUST</strong></sub><br>Run a single native binary.</td>
  </tr>
</table>

## Quick Start

On **Linux**, open a checkout of Tropical with stable Rust, Git and a C compiler installed. The installer builds from source. Sign in to at least one supported CLI using its own app.

```sh
./install.sh
```

From the project you want to work on, launch Tropical.

```sh
"$HOME/.local/bin/tropical"
```

1. Choose a provider with the arrow keys and press **Enter**. Check the account, subscription and overage settings before pressing **Y** to grant project access.
2. Try *“Write a Python function that clamps a number to a range.”* No files are shared by default.
3. Press **Ctrl-P** to change provider or model. Review the sharing prompt before continuing. Use **Ctrl-R** to reopen a conversation.

<details>
<summary><strong>Linux</strong></summary>

The installer leaves your shell settings alone. If `~/.local/bin` is on your PATH, run these checks and launch by name. The doctor checks installed CLI versions.

```sh
tropical version
tropical doctor
tropical
```

</details>

<details>
<summary><strong>macOS</strong> · unverified</summary>

There is no macOS job in the [checks workflow](.github/workflows/check.yml). The installer and native provider integrations have only been exercised here on Linux.

</details>

<details>
<summary><strong>Windows</strong> · CI target, native runtime unverified</summary>

The workflow includes Windows builds and Rust tests. Terminal, installer and provider integration checks here ran on Linux under WSL. Use the Linux instructions inside WSL. See [platform coverage](docs/verification.md) before relying on native Windows behavior.

</details>

<details>
<summary><strong>Building from source</strong></summary>

To build without installing, run from the workspace root.

```sh
cargo build --release --locked
target/release/tropical version
```

Launch the resulting binary from your project directory. The launch directory identifies the project.

</details>

<details>
<summary><strong>Updating Tropical</strong></summary>

From a checkout of the version you want, use the same installation directory as before. The installer backs up a different regular executable alongside the new one and refuses symlinks. Back up your local data before changing versions.

```sh
./install.sh --upgrade
```

</details>

<details>
<summary><strong>Uninstalling Tropical</strong></summary>

For a default Linux install, confirm this is your Tropical executable before removing it.

```sh
unlink ~/.local/bin/tropical
```

This leaves backups, [project policies and sessions](docs/configuration.md) and native sign-ins in place. If you set `TROPICAL_BIN_DIR`, use your chosen location.

</details>

## Supported providers

**Claude Code and Codex** have completed live tasks and continued each other’s work. When Qwen reported a weekly limit, Tropical continued the task on Claude. Successful Qwen inference and subscription-backed Antigravity inference remain unverified.

<details>
<summary>Compact provider list for small screens</summary>

- **Claude Code** uses Claude.ai. Live inference and two-way handoff worked. Quota events were simulated.
- **OpenAI Codex** uses ChatGPT. Live inference, two-way handoff and a weekly usage report worked.
- **Google Antigravity** uses Google sign-in. Live usage reports worked. Inference was simulated and handoff is unverified.
- **Qwen Code** uses subscription mode. A live weekly limit passed the task to Claude. Successful replies are unverified.

</details>

| Provider | Native auth | Inference | Session handoff | Quota detection | Verification |
| --- | --- | --- | --- | --- | --- |
| Claude Code | Claude.ai | Live | Both ways | Fixture events | Verified |
| OpenAI Codex | ChatGPT | Live | Both ways | Live window | Verified |
| Google Antigravity | Google account | Fixture | Unverified | Live windows | Experimental |
| Qwen Code | Subscription | Refusal only | Sent to Claude | Live weekly limit | Partial |

**Live** means observed on a specific CLI and account in a previous audit. **Fixture** means simulated. A usage window alone does not prove automatic switching. Native thread resume is unsupported. Tropical rebuilds context for each turn. [Capability matrix](docs/provider-capabilities.md) · [Live evidence](docs/field-check.md)

> **Billing and privacy**<br>
> Providers can receive your prompt, selected files and shared context. Local history is plaintext. Check each provider’s billing and overage settings. Tropical cannot guarantee a zero charge. [Review the trust boundaries](docs/security.md).

<p align="center"><img src="docs/assets/branding/divider.svg" width="140" alt=""></p>

## Screenshots

Select a capture to read it at full size. These screens use simulated accounts, replies and limits. Use [`/effort`](docs/permissions.md#reasoning-effort) to choose a reasoning level before or during a conversation. The default leaves the choice to the provider.

<table>
  <tr>
    <td width="50%"><strong>Welcome</strong><br><a href="docs/assets/branding/terminal/welcome.png"><img src="docs/assets/branding/terminal/welcome.png" alt="Coco and the empty task prompt"></a></td>
    <td width="50%"><strong>Conversation</strong><br><a href="docs/assets/branding/terminal/conversation.png"><img src="docs/assets/branding/terminal/conversation.png" alt="Codex displays a Python clamp function"></a></td>
  </tr>
  <tr>
    <td><strong>Provider and model</strong><br><a href="docs/assets/branding/terminal/picker.png"><img src="docs/assets/branding/terminal/picker.png" alt="Searchable list of providers and their availability"></a></td>
    <td><strong>Permission modes</strong><br><a href="docs/assets/branding/terminal/permissions.png"><img src="docs/assets/branding/terminal/permissions.png" alt="Plan, Ask, Auto-edit, Auto and Full permission choices"></a></td>
  </tr>
  <tr>
    <td><strong>Usage dashboard</strong><br><a href="docs/assets/branding/terminal/dashboard.png"><img src="docs/assets/branding/terminal/dashboard.png" alt="Session tokens, reported usage and cooldown"></a></td>
    <td><strong>Cross-provider handoff</strong><br><a href="docs/assets/branding/terminal/continued.png"><img src="docs/assets/branding/terminal/continued.png" alt="Claude adds three assertions after a simulated Codex limit"></a></td>
  </tr>
</table>

[See the passing checks](docs/assets/branding/terminal/passed.png) · [More terminal sizes and setup screens](docs/terminal.md)

## How Tropical works

<p align="center"><img width="100%" src="docs/assets/branding/architecture.svg" alt="Your request goes through Tropical and its routing policy to an authorized native provider. Tropical keeps session memory locally."></p>

Tropical saves a checkpoint before switching agents. The next agent receives the goal, relevant conversation, notes and selected file contents. You can inspect that context with `/handoff`.

Automatic handoff starts **off**. Every participating provider needs sharing permission. A confirmed quota failure can trigger a switch. Ordinary rate limits stop the run, and uncertain results need review. [Read about routing and recovery](docs/architecture.md).

## Configuration

Run `tropical config` in the project to find its local policy. To work on one file, edit the top-level list and start a new session.

```toml
files = ["src/main.rs"]
```

Start in **Ask** mode. Use `/diff` to inspect proposed edits and `/approve` to review them. Trusted automatic modes can write eligible files. Check [permissions and recovery](docs/permissions.md) before enabling them.

[Working with files](docs/guide.md#working-with-selected-files) · [Routing, limits and storage](docs/configuration.md) · [Example policy](examples/config.toml)

## Roadmap

Open areas for testing include native Windows terminals, successful Qwen and paid Antigravity turns, and recovery during longer unattended runs. See the [verification notes](docs/verification.md) for current coverage.

## Contributing

You can help by reproducing a bug, sharing a terminal capture with fictional data or adding a provider fixture. Start with the [contributor guide](CONTRIBUTING.md) and [code of conduct](CODE_OF_CONDUCT.md). For sensitive issues, follow the [security policy](SECURITY.md).

## License

[MIT](LICENSE) © 2026 Tropical contributors. Tropical is independent of the provider vendors.

<p align="center">
  <img src="docs/assets/branding/coco.svg" width="80" alt="Coco, Tropical’s sunglasses-wearing palm tree">
  <br>
  <a href="#quick-start">Quick Start</a> · <a href="docs/README.md">Documentation</a> · <a href="CHANGELOG.md">Changelog</a>
</p>
