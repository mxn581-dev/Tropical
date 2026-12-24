# Tropical terminal gallery

See the [current permission profiles, native mapping, verification limits and previews](permissions.md). The older observations below describe the builds tested at the time.

Run `tropical` in a project directory. Choose a subscription with ↑ or ↓ and Enter, review the project permissions, then press Y to save or Esc to cancel. Send a message to start a session. Press Ctrl-P to switch providers, Ctrl-R to reopen a conversation or / to browse commands.

![Welcome with three sessions](terminal/100x30-recent.png)

## What changed

|Symptom reproduced on the previous installation|Cause|Repair|
|---|---|---|
|No active session|Session-only slash commands required an in-memory ID. Up and Down also recalled slash commands, so Enter could repeat them.|Project status works immediately. Commands that need a conversation offer a single hint. Prompt history excludes submitted commands.|
|Session not found|Bare resume and switch asked SQLite for the newest record even with an empty journal.|Empty interactive resume opens setup or the welcome screen. Inside the terminal, navigation handles empty lists and unavailable selections without adding chat errors.|
|No eligible provider after sending hello|The engine had already created a session before checking the route. The default policy disables every provider. Discovery alone never established access.|The terminal checks candidates first. Setup separates native evidence, project consent, sharing, automation restrictions and cooldowns. A blocked draft stays editable. The first eligible submission uses the existing engine to create a session.|
|Installed and enabled provider ignored|Manual routing restricts the order to the first priority entry. An earlier temporary picker choice did not repair this project default.|Setup can save the chosen manual default before a session starts. Ctrl-P also works between turns. Cross-provider handoffs require consent from every participant.|
|Repeated warnings and IDs|Errors, completion markers, routing events and user text shared a transcript.|A replaceable status line holds feedback. The transcript shows messages, compact switches, changes and foldable tools. Session IDs remain available in explicit inspection commands.|

Setup keeps the file allowlist and review, billing, sharing and cooldown checks in force. A grant applies to the current project. Automatic failover stays off by default. Native defaults and configured model IDs appear in the picker. A configured ID does not prove account access to that model. F5 refreshes native checks and requests Codex quota. Missing reports stay unknown.

## Screenshots

These are captures of the **installed executable** driven through Linux tmux pseudo-terminals. The providers, prompts, quota figures, tool events and errors in these images are fixtures. Each PNG renders the captured terminal cells and colors in DejaVu Sans Mono at 10 × 20 pixels per cell. Host fonts and terminal palettes can differ.

|Screen|80 × 24|100 × 30|120 × 40|160 × 50|
|---|---|---|---|---|
|First-run setup|[80x24](terminal/80x24-setup.png)|[100x30](terminal/100x30-setup.png)|[120x40](terminal/120x40-setup.png)|[160x50](terminal/160x50-setup.png)|
|Access confirmation|[80x24](terminal/80x24-permission.png)|[100x30](terminal/100x30-permission.png)|[120x40](terminal/120x40-permission.png)|[160x50](terminal/160x50-permission.png)|
|Welcome|[80x24](terminal/80x24-welcome.png)|[100x30](terminal/100x30-welcome.png)|[120x40](terminal/120x40-welcome.png)|[160x50](terminal/160x50-welcome.png)|
|Three recent sessions|[80x24](terminal/80x24-recent.png)|[100x30](terminal/100x30-recent.png)|[120x40](terminal/120x40-recent.png)|[160x50](terminal/160x50-recent.png)|
|Conversation|[80x24](terminal/80x24-conversation.png)|[100x30](terminal/100x30-conversation.png)|[120x40](terminal/120x40-conversation.png)|[160x50](terminal/160x50-conversation.png)|
|Provider picker|[80x24](terminal/80x24-picker.png)|[100x30](terminal/100x30-picker.png)|[120x40](terminal/120x40-picker.png)|[160x50](terminal/160x50-picker.png)|
|Slash commands|[80x24](terminal/80x24-commands.png)|[100x30](terminal/100x30-commands.png)|[120x40](terminal/120x40-commands.png)|[160x50](terminal/160x50-commands.png)|
|Streaming|[80x24](terminal/80x24-streaming.png)|[100x30](terminal/100x30-streaming.png)|[120x40](terminal/120x40-streaming.png)|[160x50](terminal/160x50-streaming.png)|
|Expanded tool|[80x24](terminal/80x24-tools.png)|[100x30](terminal/100x30-tools.png)|[120x40](terminal/120x40-tools.png)|[160x50](terminal/160x50-tools.png)|
|Quota failover|[80x24](terminal/80x24-failover.png)|[100x30](terminal/100x30-failover.png)|[120x40](terminal/120x40-failover.png)|[160x50](terminal/160x50-failover.png)|
|After handoff|[80x24](terminal/80x24-continued.png)|[100x30](terminal/100x30-continued.png)|[120x40](terminal/120x40-continued.png)|[160x50](terminal/160x50-continued.png)|
|Outage recovery|[80x24](terminal/80x24-recovery.png)|[100x30](terminal/100x30-recovery.png)|[120x40](terminal/120x40-recovery.png)|[160x50](terminal/160x50-recovery.png)|

![Conversation, code and provider switch](terminal/100x30-conversation.png)

### Seasonal Coco

[Compare the three welcome screens at full size](terminal/coco-seasons.png). These are 80 × 26 captures from the installed Linux binary using a fixture provider. The temporary directory names are standardized. The New Year example uses a December override.

![Default, Christmas and New Year welcome screens side by side](terminal/coco-seasons.png)

Use [`/season preview`](configuration.md#seasonal-coco) to see all three versions together. The original Lagoon supplies the fronds, face, sunglasses, trunk and island. Half-block sprite layers add the accessories. See also the [compact versions at 62 × 19](terminal/coco-compact.png) and [seasonal README banners](branding.md#seasonal-banners).

![Coco preview inside Tropical](terminal/coco-preview.png)

### Choosing Coco

![Five large and compact Coco designs](terminal/coco.png)

The gallery example ran at 135 × 24 in a separate PTY. **Lagoon** is the second design. Its split canopy frames both lenses and the curved trunk lands near the center of the island. Its compact form leaves space for three sessions on a short screen. Run `cargo run -p tropical-tui --example coco` in a terminal at least 125 columns wide and 24 rows tall to compare all five.

### Interaction references

The design borrows the filter-as-you-type pattern from [OpenCode](https://opencode.ai/docs/cli/tui/), editor and history conventions from [Claude Code](https://code.claude.com/docs/en/interactive-mode), a fixed editor and collapsible tools from [Pi](https://docs.earendil.com/pi/latest/usage), and keyboard navigation and multiline conventions from [Gemini CLI](https://geminicli.com/docs/reference/keyboard-shortcuts/). Tropical uses its own artwork, command bindings and project permission flow.

## Acceptance report

### Live check on 23 December 2026

A locked Linux release build was installed with the backup-preserving installer and compared byte for byte with the build output. SHA-256 `39a92b138af415f99cabb3e100de27b96cbe237d97c13e0bd1b55c00b34b5c7f`.

In a fresh, empty temporary working directory with separate Tropical storage and zero selected files, the installed program discovered the existing sign-ins. Native status reported Claude first-party Pro and Codex ChatGPT with the prolite plan. A native Codex report showed 70% remaining in the weekly window at that point. The live check used manual routing, one message per provider and a 60-second harness wait per turn.

1. Selected Claude in setup and confirmed project access. Sending `hello` created one conversation and returned a nonempty response.
2. Opened Ctrl-P, chose Codex and approved sharing in this disposable project. Asked for the first one-word message. Codex returned `hello`.
3. Verified two completed replies in the same session, in Claude then Codex order, with no failures or proposals. No existing Tropical project configuration was edited. No provider was deliberately exhausted.

Checked local command help and the public references for [Claude account status](https://code.claude.com/docs/en/cli-reference), [Codex authentication](https://developers.openai.com/codex/auth/), [Antigravity usage](https://antigravity.google/docs/cli/commands/usage/) and [Qwen authentication](https://qwenlm.github.io/qwen-code-docs/en/users/configuration/auth/). Native billing and overage settings remain outside Tropical. Qwen and Antigravity inference were not exercised in this check. Qwen sign-in requires user verification.

### Fixture and rendering checks

Stable Rust 1.100.1 on Linux. Formatting, workspace Clippy with warnings denied, 24 Rust tests, the CLI build, 36 Linux integration tests on both debug and installed executables, and the installer tests passed. The long-session fixture covered 50 transfers and five interruptions. Startup with no providers measured 34.88 ms on the first launch and 8.14 ms median over 20 warm launches. Native status checks can add latency and temporarily block input.

The PTY tour exercised cold setup, a retained draft, consent, streaming, provider selection, handoff context, tool folding, outage recovery, automatic quota failover, cooldown after restart and three recent sessions at all four sizes. A second project checked a blocked Claude override, cancelled consent, persistence of a Codex manual default and exactly one session after restart. The quota and outage cases were injected only in temporary fixtures.

Visual review led to moving the permission heading away from Coco, preserving shortcuts during selection feedback, reducing excess vertical spacing and hiding footer hints when recovery text needs the room. A separate PTY check resized through all four sizes under the default, native, transparent and monochrome themes. It exercised multiline paste, wide text, combining characters and cursor movement. There were no full-screen clear sequences during those edits and no idle output in the sample. Physical-display flicker, Windows rendering and clipboard delivery remain unverified. Editing operates on Unicode code points, highlighting is heuristic and tool folding applies globally.

### Reproducing the fixture tour

Run from the repository root with Python 3 and tmux on Linux. The harness uses temporary homes and a private provider PATH. It saves color terminal captures as ANSI text.

```sh
cargo build
python3 tests/integration.py
python3 tests/terminal.py target/terminal-captures
TROPICAL_BIN="$HOME/.local/bin/tropical" python3 tests/terminal.py target/installed-captures
```
