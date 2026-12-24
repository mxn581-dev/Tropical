# Provider capabilities for 0.3.0

See the [current permission profiles, native mapping, verification limits and previews](permissions.md). The older observations below describe the builds tested at the time.

See the [December 23 live audit and filtered event extracts](field-check.md). The first two attempts used the existing 0.2.0 binary and the third used the 0.3.0 development build. All automated integration tests use stand-ins on a private PATH.

|Capability|Claude Code 2.1.352|Codex 0.180.0|Qwen Code 0.30.3|Antigravity 1.6.3|
|---|---|---|---|---|
|Native account evidence|Live claude.ai Pro|Live ChatGPT prolite|Subscription mode, tier unknown|Live signed in, Individual|
|Inference and selected-file proposal|Live fallback|Live unattended turn|Weekly refusal only|Fixture only, subscription unconfirmed|
|Automatic quota routing|Live receiver|Live next session after cooldown|Live source and later skip|No live transfer|
|Stream display|Deltas simulated, complete reply live|Live blocks|Diagnostic suppressed live, success simulated|Deltas and steps simulated|
|Limits|Conditional events simulated|Live weekly report|Weekly exhaustion, amount and reset unknown|Live weekly and 5h groups|
|Model|Live claude-opus-5-5|No model reported|Live qwen4-max on rejection|Live list, selection unverified|
|Unattended tool restrictions|Restricted empty tool list|Read-only and shell_tool disabled|Plan, safe mode and zero calls|Excluded, no verified tool-off mode|
|Explicit native command|Unsupported|Previously verified on reviewed follow-up|Unsupported|Unsupported|

Model overrides use configured native identifiers and are fixture-tested. An accepted identifier does not establish billing or model availability. Native session resume is unsupported. Tropical reconstructs context on each attempt. CLI-specific login checks, local process control, and provider-supplied status cannot establish remote cancellation, actual invoicing or universal isolation. See [security](security.md).

---

# Provider validation for 0.2.0

23 December 2026, Pacific time. Linux x86-64 under WSL. All four programs were found on PATH. Versions, help and native account queries were checked from temporary directories. Inference used separate synthetic Git checkouts and temporary Tropical policies. The [event extract](live-evidence.json) lists Unix seconds, event names and selected non-sensitive values in SQLite sequence order. It omits routing chatter, prompts, reply bodies, native IDs, stderr, account identifiers and raw protocol objects.

## Capability matrix

**Implemented** describes a code path. **Fixture-tested** means synthetic protocol or process coverage. **Live-tested** means a native observation in the evidence below. **Blocked** indicates a known eligibility or execution obstacle. **Unsupported** indicates an intentionally absent Tropical feature. **Unverified** means no successful test of that capability.

|Capability|Claude Code 2.1.352|Codex 0.180.0|Antigravity 1.6.3|Qwen Code 0.30.3|
|---|---|---|---|---|
|Discovery and version|Live-tested|Live-tested|Live-tested|Live-tested|
|Subscription evidence|Live-tested, first-party Pro|Live-tested, ChatGPT prolite|Blocked, Individual tier|Live-tested, subscription mode, tier unknown|
|Inference and streamed response events|Live-tested|Live-tested|Fixture-tested, live blocked|Fixture-tested, live blocked by existing limit|
|Selected source inspection and JSON edit|Live-tested|Live-tested|Implemented, live blocked|Implemented, live blocked|
|Explicit command follow-up|Unsupported|Live-tested|Unsupported|Unsupported|
|Local cancellation of native process|Live-tested|Live-tested|Unverified|Unverified|
|Tropical context continuation|Live-tested|Live-tested|Unverified|Unverified|
|Provider errors|Fixture-tested|Fixture-tested|Unverified live|Live-tested rejection, revised classifier fixture-tested|
|Input/output counts|Live-tested|Live-tested|Implemented|Live-tested zero report only|
|Model reported in turn|Live-tested|Unverified, absent|Implemented, conditional|Live-tested on rejection|
|Quota windows|Fixture-tested conditional events|Live-tested weekly|Live-tested 5h and weekly|Unavailable in tested stream|
|Automatic quota handoff|Fixture-tested|Fixture-tested|Unverified|Unverified|
|Native thread resume through Tropical|Unsupported|Unsupported|Unsupported|Unsupported|

A successful version check establishes installation only. No live test forced a quota event. Local cancellation proves neither remote cancellation nor a zero charge. The session is reconstructed with a fresh process each turn. Selected file text and staged copies travel together. Inspection here means the model reasoned from the supplied source and tests. No arbitrary repository traversal was needed.

## Native checks and billing

- **Claude** reported logged in, claude.ai, firstParty, pro and no API key source through `claude --restricted auth status --json`. The tool-free print invocation uses the installed binary and existing sign-in. Restricted mode, an empty tool list, strict MCP, disabled slash commands, dontAsk and no session persistence constrain it. The interactive usage panel required a trust decision in the temporary directory, so no trust was saved. Numeric limits remain unknown without an event. See the [CLI reference](https://code.claude.com/docs/en/cli-reference), [headless guide](https://code.claude.com/docs/en/headless), [terms](https://code.claude.com/docs/en/legal-and-compliance) and [usage and costs](https://code.claude.com/docs/en/costs).
- **Codex** reported ChatGPT through `codex login status`. App Server account/read with refreshToken false returned chatgpt and prolite. The initial rate report had hasCredits false. Tropical's subsequent account/rateLimits/read displayed 28% used, 72% remaining over 10,080 minutes, reset 1798322164 Unix. No 5h window appeared. The observed exec stream did not name a model. The adapter uses ephemeral read-only exec with user config ignored, web search disabled, no subagents or memory reads. See [execution](https://developers.openai.com/codex/noninteractive/), [App Server](https://developers.openai.com/codex/app-server/) and [authentication](https://developers.openai.com/codex/auth/).
- **Antigravity** initially reported 1.5.31. The executable changed to 1.6.3 during the checks without an explicit update command. Version, relevant help and usage were rechecked. It returned Individual tier via `agy usage --json`. Tropical displayed Gemini Models 100% remaining weekly and 5h, resets 2026-12-31T02:56:33Z and 2026-12-24T07:56:33Z. Claude and GPT models showed 100% for each with unknown resets. The [pricing page](https://antigravity.google/pricing/) includes a subscription-free Individual tier. Subscription backing could not be established, so no prompt was sent. [Usage](https://antigravity.google/docs/cli/commands/usage/) excludes Gemini API-key login. [Headless mode](https://antigravity.google/docs/cli/headless/) documents the stdin envelope, deltas and tool steps.
- **Qwen** displayed Qwen Subscription and Qwen4-Max in its native safe-mode UI. Local help marks the auth subcommand removed. Tropical explicitly selected qwen-subscription, safe mode, plan, zero tool calls and recording off. The only request (session e6184cb4…) reported qwen4-max, zero input and output and a weekly-credit rejection with an approximate 16-hour wait. No retry, upgrade or invented reset timestamp. The development build saved the diagnostic as a message and stopped as Unknown. The revised parser suppresses that diagnostic and requires a failed result and zero usage for its narrow weekly classification. This exact revised branch is simulated. See [authentication](https://qwenlm.github.io/qwen-code-docs/en/users/configuration/auth/) and [headless output](https://qwenlm.github.io/qwen-code-docs/en/users/features/headless/).

These were point-in-time observations. A final invoice cannot be inferred from the login mode. No API credentials were supplied or extracted, and no purchases or billing changes were made. Existing account-level overage settings were not independently audited.

## Controlled handoff evidence

Session 11d70ccd… was run through Tropical during development. A fresh Python repository contained low.py and high.py with helpers returning None. test.py checked flooring and capping −5 and 5 at 2. Initial execution failed at the first assertion. Three paths were selected. Only Claude and Codex were enabled, both with sharing consent and a 60-second per-attempt timeout.

|Step|Observation|Reported input / output|
|---|---|---|
|1. Claude|Identified both stubs, proposed only low.py using max(value, minimum), recorded completed work and the outstanding cap. Model claude-opus-5-5.|2 / 201|
|2. Explicit resume with Codex|Tropical recorded checkpoint af115161… before changing providers. Codex identified the preserved floor_at implementation, proposed only high.py with min(value, maximum), and correctly reported that tests had not yet run.|10,234 / 72|
|3. Review and test|Reviewed both replacements and approved each separately. A Codex follow-up ran python3 -B test.py once in scratch, exit 0. Independent execution in the checkout printed “four checks passed”.|20,871 / 93|
|4. Reverse switch|At checkpoint e5e2e1f7… Claude identified both helpers and the passing test result. No edits or commands repeated.|2 / 32|

The two file events, two approvals, one native command and four completed turns are visible in order. The independent test was outside Tropical. The reverse switch verified context only. This was a manual switch with available capacity. There is no evidence of a live automatic failover.

Two additional short prompts were interrupted about 450 ms after launch. The Claude and Codex child processes were present before SIGINT and absent at CLI exit. Sessions f11f7110… and e3e6d439… recorded Cancelled and SessionInterrupted with no usage events.

One later release-terminal follow-up on 11d70ccd… loaded history and selected Claude. A reply naming both helpers and a 2 / 129 report arrived. The PTY harness matched an old completion marker, attempted exit early and cancelled during shutdown. This explains the interrupted final status **after** the four completed turns. The renderer now labels historical completions separately. The corrected terminal flow and final Unix signal implementation were regression-tested with fixtures. Token-level preview timing is unverified live. Across all tests there were eight bounded submissions including the rejection and cancellations. No further inference was used for regression testing.
