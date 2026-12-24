# Configuration

Use `tropical init` and edit the path printed by `tropical config`. The [complete default](../examples/config.toml) is valid TOML. All fields in that template are required. Unknown fields are rejected. The canonical launch directory identifies the project. Different launch directories have different sessions. Storage defaults to `$HOME/.tropical/<project-hash>` on Unix and `%LOCALAPPDATA%\.tropical\<project-hash>` on Windows. Set `TROPICAL_HOME` to a trusted absolute directory outside the checkout to change the parent.

|Setting|Semantics|
|---|---|
|files|Exact paths relative to the launch directory using forward slashes. At most 32, UTF-8, 32 KiB each and 64 KiB combined. Parent directories must exist. No globbing or recursive selection.|
|exclude|Case-insensitive path substrings. Built-in sensitive path exclusions also apply. Use a nonempty substring.|
|constraints|User instructions carried in each handoff, at most 4096 bytes combined. Altering files, exclusions or constraints requires a new session.|
|timeout_seconds|Per provider wall time, 1 through 86400 seconds.|
|retention_days|At the next submission, remove completed sessions older than this with no pending proposals. Zero disables pruning. Other states remain for recovery.|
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

Use `tropical note ID CATEGORY "text"` to attach user observations. Categories are completed, outstanding, decision, test, failure, rejected, hypothesis, next and constraint. The latest twelve per category go into handoffs, with each limited to 1024 bytes. Provider responses are labelled unverified. No private reasoning or automatic model summary is required.


`tropical usage --claude` asks for first-party auth mode and plan. `--antigravity` displays model-group windows, while local balance reflects only cooldowns and cached routing data. `--codex` displays the reported plan and windows. Native reports can be requested even when inference is disabled. These operations start native processes and may contact their services. Qwen has no verified machine-readable subscription balance here. A CLI version check makes no account query.
