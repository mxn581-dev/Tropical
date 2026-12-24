# Operator guide

[Quick Start](../README.md#quick-start) · [Configuration](configuration.md) · [Trust boundaries](security.md)

## First conversation

Run `tropical` in the project directory. Choose a signed-in provider with the arrow keys and Enter. Read the project permission prompt. Press **Y** only if you have verified that subscription, permissions and overage settings. Esc cancels. Send `hello` to create a session. Interactive setup saves project preferences automatically. No initialization command or configuration editing is needed to chat.

**Ctrl-P** opens the model picker before or between turns. Type to filter, then press Enter. When a switch needs sharing consent, the screen names the providers that will be allowed to exchange context for this project. You can cancel and use `/new` to start separately. **Ctrl-R** reopens a saved conversation. Type **/** for the command palette.

The following capture uses simulated providers.

![Welcome with recent conversations](terminal/100x30-recent.png)

## Working with selected files

File access starts empty. To share specific files, inspect the external policy path with `tropical config` and edit the file allowlist in a trusted editor. For example, set `files = ["src/main.rs"]` at the top and start a new session. The CLI example assumes you have authorized Codex and are using **Ask** mode. Review your [permission profile](permissions.md) before continuing.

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

Run tests independently before recording a result. A successful turn means the CLI signalled completion. Check the patch and run the project tests before trusting the result. Tropical keeps the native Codex shell disabled, including for the legacy read-only follow-up flag. See [isolated commands](permissions.md#automation-policy) for the supported task configuration.

To enable failover, authorize each desired provider separately and set `share_handoff = true` for all participants. Set router priority, then use `tropical route auto`. A confirmed quota rejection can move the selected text and bounded conversation to another authorized CLI. Ordinary rate limits stop the run. Inspect `tropical export ID` for routing records, `tropical handoff ID` for the continuation package and `tropical resume ID` to resume. Without an ID these commands use the most recently updated session. For an interrupted operation, inspect changes and outside effects before `tropical resume ID --reviewed`. When a reset time is unknown and you have verified recovery, `tropical resume ID --provider codex` explicitly retries that provider.

## Daily use

After configuring the file and provider allowlists, run these from the same project root. `tropical route auto` persists automatic quota failover. `run --auto` and `run --overnight` separately select bounded unattended operation for one task. Omit the route command if you want to keep your current policy.

```sh
tropical status --refresh
tropical route auto
tropical run --auto "Fix the boundary case in the selected parser and propose a regression test"
tropical context
tropical memory
tropical diff
tropical sessions parser
tropical resume
```

For a longer time ceiling use `tropical run --overnight "Review the selected modules and propose small refactors"`. This is a foreground process. An untrusted workspace stays in proposal-only operation. Trusted profiles can apply eligible edits or run configured commands. See [automation policy](permissions.md#automation-policy) before starting a run. The default limit is eight successful steps, two quota switches and one outage retry within 15 minutes or eight hours overnight. Each attempt also has the project timeout. [Configure directories, providers, command categories, stop conditions, verification and checkpoints](configuration.md#unattended-proposals). Built-in text checks do not run a project test suite. Run real project tests independently after reviewing the patch.

For a selected session, `tropical note ID architecture "The parser returns a syntax tree"` records a fact. `tropical compact ID` reduces the next handoff, `tropical handoff ID` previews exactly the ordinary continuation prompt, and `tropical export ID` includes sensitive local history. Resume stopped work with `tropical resume ID`. Review uncertain effects before using `--reviewed`.

## In the terminal

Type `/help` for the full reference. Enter sends, Ctrl-J inserts a newline, Up/Down move between lines or recall history, Ctrl-A/E jump to line boundaries and Ctrl-W deletes a word. Tab completes slash commands and selected paths such as `@src/ma`. Esc cancels work or closes a picker. Ctrl-C interrupts a turn and exits while idle. Scroll with the mouse or PgUp/PgDn. Ctrl-End follows output. Ctrl-T toggles tool details. Ctrl-Y inserts the last answer, Ctrl-G requests clipboard copy on OSC 52 terminals, and bracketed paste accepts multiline text. Set `TROPICAL_THEME=transparent` to keep the terminal background, `TROPICAL_THEME=native` to use terminal colors or `NO_COLOR=1` for monochrome.

|Action|Command|
|---|---|
|Change Coco’s appearance|Use [`/season`](configuration.md#seasonal-coco) to choose a seasonal override or `/season preview` to compare editions.|
|Choose reasoning effort|Open `/effort`, set `/effort high` or use `/effort reset` to return to the provider default. The [CLI option and native mappings](permissions.md#reasoning-effort) also apply to resumed conversations.|
|Review workspace permissions|Use `/permissions` to choose a profile and `/changes` to inspect pending and applied edits. In Ask mode, open `/approve` for review. See [recovery](permissions.md#review-and-recovery) for undo and restore.|
|Review access|Use `/setup` to select a project default in manual mode before starting a session. F5 in the picker refreshes native status and requests Codex quota.|
|Choose a provider and an allowed model|Ctrl-P or `/provider`, type to filter, arrows and Enter to choose. `/provider codex` selects its default.|
|Search local sessions|Ctrl-R or `/sessions` for the recent 50. `/sessions parser` searches all saved objectives and IDs before limiting results.|
|Load or continue| `/switch ID` opens locally. `/resume ID` can submit unfinished work. `/new` starts fresh.|
|Inspect context| `/context`, `/memory`, `/memory decision keep the CLI stable`, `/compact`, `/checkpoint`, `/handoff`, `/history` (recent events)|
|Check resources| `/usage` shows local observations. `/usage codex`, `/usage claude`, `/usage antigravity` explicitly refresh native reports. `/models antigravity` queries installed agy.|
|Review and configure| `/diff`, `/status`, `/route auto`, `/settings`, `/clear` (view only), `/exit`|
