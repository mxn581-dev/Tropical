# Configuration

Start with `tropical` and choose a provider. The first confirmation creates the local policy. You can also create an all-disabled policy with `tropical init`. For advanced settings, edit the path printed by `tropical config`. The [complete default](../examples/config.toml) is valid TOML. The automation section is optional. Unknown fields are rejected. The canonical launch directory identifies the project. Different launch directories have different sessions. Storage defaults to `$HOME/.tropical/<project-hash>` on Unix and `%LOCALAPPDATA%\.tropical\<project-hash>` on Windows. Set `TROPICAL_HOME` to a trusted absolute directory outside the checkout to change the parent.

|Setting|Semantics|
|---|---|
|files|Exact paths relative to the launch directory using forward slashes. At most 32, UTF-8, 32 KiB each and 64 KiB combined. Parent directories must exist. No globbing or recursive selection.|
|exclude|Case-insensitive path substrings. Built-in sensitive path exclusions also apply. Use a nonempty substring.|
|constraints|User instructions carried in each handoff, at most 4096 bytes combined. Altering files, exclusions or constraints requires a new session.|
|timeout_seconds|Per provider wall time, 1 through 86400 seconds.|
|retention_days|At the next submission, remove completed sessions older than this with no pending operations or retained undo revisions. Zero disables pruning. Other states remain for recovery.|
|providers.NAME.enabled|Project allowlist. NAME is claude, codex, antigravity or qwen.|
|providers.NAME.subscription_confirmed|Your assertion that the native CLI has the intended sign-in and billing. Native mode checks supplement this assertion. Account billing remains outside Tropical.|
|providers.NAME.share_handoff|Allow sharing selected text, task state and recent messages across providers. Required for all participants, including on manual resume.|
|router.priority|Ordered provider array. Each provider runs at most once per automatic chain. An explicit initial selection can name another enabled provider.|
|router.mode|manual, priority, auto, quota_aware, round_robin, conserve or task.|
|router.automatic_failover|Required for automatic switches. Manual mode permits explicit selection between turns.|
|router.max_switches|Maximum automatic switches per invocation. Zero stops after one attempt.|
|router.allow_paid_api|Only false is supported. Does not override native account billing.|
|router.tasks|Map of case-insensitive task substrings to provider names. The first matching key in lexical order takes priority in task mode.|

`tropical route claude` moves Claude to the front and sets manual mode. `tropical route auto` enables automatic failover. Other route commands switch automatic failover off. Set it explicitly in TOML to combine it with another nonmanual mode. Manual pins the first provider. Priority and auto scan in order. Conserve moves the first to the end. Round-robin advances from the most recent run. Quota-aware ranks known positive headroom before unknown and exhausted last. Use `tropical usage --codex` for an explicit Codex window query. The minimum remaining percentage across reported windows is cached for five minutes or until a reported reset, whichever is earlier. A zero report blocks new work while fresh. There is no live cross-vendor percentage feed.

Cooldowns are local to each project. A known reset is compared with Unix time in seconds. An unknown reset excludes a provider until an explicit CLI retry succeeds. Verify recovery first, then use `tropical resume ID --provider NAME` on unfinished work without a new message. Known active cooldowns and fresh zero headroom still block that retry. No automatic retry timer runs. Local token counts cover reported events in the selected session. Missing counts are unknown. Use `tropical usage --antigravity` for an explicit native report.

Use `tropical note ID CATEGORY "text"` to attach user observations. Categories are completed, outstanding, decision, test, failure, rejected, hypothesis, next, constraint, architecture, implementation and reference. The latest twelve per category go into handoffs, with each limited to 1024 bytes. Provider responses are labelled unverified. No private reasoning or automatic model summary is required.


`tropical usage --claude` asks for first-party auth mode and plan. `--antigravity` displays model-group windows, while local balance reflects only cooldowns and cached routing data. `--codex` displays the reported plan and windows. Native reports can be requested even when inference is disabled. These operations start native processes and may contact their services. Qwen has no verified machine-readable subscription balance here. A CLI version check makes no account query.

## Seasonal Coco

Type `/season` to open the picker. The optional appearance section in the external project configuration has these defaults.

```toml
[appearance]
season = "auto"
seasonal_effects = true
reduced_motion = false
```

| Command | Welcome screen |
| --- | --- |
| `/season auto` | Use the local calendar. Christmas runs December 15–26 and New Year runs December 27–January 5, inclusive. All other dates use Lagoon. |
| `/season christmas` | Santa hat, lights and a gift on the sand. |
| `/season new-year` | Black and gold party hat. December looks ahead to the following year. In other months a manual selection celebrates the current year. |
| `/season default` | Keep the original Lagoon artwork year-round. |
| `/season preview` | Compare all three editions without saving. Esc or typing closes the preview. |

Choices persist per workspace. A change during a conversation takes effect when you return to the welcome screen with `/new`. The idle welcome screen checks for a local date change. The full-size New Year hat shows the celebration year. Smaller terminals use simpler accessories, reserving space for the editor.

Snow or confetti moves for up to eight one-second steps on the full-size welcome screen. Typing stops movement. Set `reduced_motion = true` for static decoration or `seasonal_effects = false` to remove the particles. Neither setting removes the accessories. [See the terminal captures](terminal.md#seasonal-coco).

## Unattended proposals

Older policies may omit the entire automation table. The default values appear in the [generated template](../examples/config.toml). Edit the existing section, or add it once to a 0.2 policy. For example, for edits under src only, with Claude and Codex already enabled individually and consented to sharing:

```toml
[automation]
max_seconds = 600
overnight_seconds = 14400
max_turns = 6
max_switches = 1
max_retries = 1
directories = ["src"]
providers = ["claude", "codex"]
commands = ["inspect", "propose", "verify"]
stop_on = ["outage"]
require = ["changed", "nonempty", "json", "no_trailing_space"]
checkpoint_every = 2
```

* `run --auto` and `run --overnight` use the same controls. Only the time ceiling differs (default 900 or 28800 seconds, configurable 1–86400). Neither changes router settings. For quota switches the router must also allow failover. Both switch limits apply. Each provider process is still capped by timeout_seconds. Login and retry waits consume the budget. Local file, Git, cleanup and SQLite calls can add time outside the timer.
* Every selected file must be in a listed directory. A dot means the whole launch directory subject to the exact file allowlist. Provider restrictions also intersect the normal policy. An empty provider array allows none. Antigravity is currently excluded from unattended dispatch.
* The high-level activity categories are inspect (required), propose (accept selected text replacements) and verify (required for checks). For builds, tests, lint and formatting, add exact [automation tasks](permissions.md#automation-policy). Verification checks the proposed files in memory. Changed requires at least one proposal. Nonempty rejects blank replacements. Json parses proposed .json files. No_trailing_space rejects whitespace at line ends. Without changed, a prose answer can pass. An empty require array requests no verification. These checks cannot prove correctness.
* A model can return a JSON replacement with `"tropical_more":true` to request another step. Only changed proposals can continue. Successful steps count toward max_turns, default eight. A final response ends work immediately. Only a reported service outage without text or changes can retry, at most max_retries times (0–10). Ordinary rate limits, auth failures, network uncertainty, permission requests and failed checks stop the run. Optional stop_on values are proposal (stop before continuing a changed proposal), outage (no retry), and quota (no switch). Checkpoint frequency is in successful steps. Failures and final reports include a checkpoint independently.
* Inspect `tropical export ID` and `tropical diff ID`. A stopped unattended session retains its mode on `tropical resume ID`, with current policy and a fresh invocation budget. Use an explicit --provider to choose the same provider again, subject to the gates. Only resume interrupted work with --reviewed after checking effects. A completed session returns to ordinary interactive use. Automatic writes depend on the effective [permission profile](permissions.md). Cooldowns still apply.

## Models, context and reports

Under a provider section, optional `models = ["example-model"]` lists only IDs authorized for that CLI. Replace the example with a subscription-backed ID. Letters, digits, dots, underscores and hyphens are permitted with an alphanumeric first character. Omitting it keeps the native default available. `--provider NAME --model ID` pins only that provider for this invocation. Automatic fallback uses the recipient's default. The interactive picker retains a selection between turns until changed or cleared.

`tropical context ID` shows original and current objectives, files, compaction counts and serialized handoff bytes. When a single-turn, single-model Claude report supplies all input and cache counts and model capacity, it also shows their ratio as counts. Aggregate session tokens are never treated as a current context percentage. `tropical memory ID` displays structured entries. The terminal accepts `/memory decision keep the parser pure` and the other note categories, including architecture, implementation and reference. Keep each note under 1024 bytes. Constraint entries are pinned, with excess rejected after twelve. Other categories roll over at twelve. Prior messages remain in the local journal until normal retention. Set retention_days to zero for indefinite history.

`status`, `usage` and `/usage` read local history. Explicit `status --refresh` requests available native reports without inference. The sanitized summaries are displayed for five minutes with observation times. A failed refresh can leave the previous stamped observation visible. Only Codex numeric reports influence headroom routing. Other percentages describe specific observed windows. Eligibility describes the selected or latest session and current router, subject to fresh permission and login checks. A new session has no prior sharing restrictions.
