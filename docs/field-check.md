# Live checks on 23 December 2026 (Pacific)

## Natural failover

Using the installed 0.2.0 binary before development, a temporary Git repository, separate TROPICAL_HOME, a 75-second attempt limit and only helper.py selected, I enabled sharing between Qwen and Claude. Qwen was first in auto priority. The one task asked for double(n) to return twice n using a JSON replacement, with no tools.

The [filtered journal](natural-failover.json) covers one task UUID. Qwen Code 0.30.3, explicitly in [subscription mode](https://qwenlm.github.io/qwen-code-docs/en/users/configuration/auth/), reported qwen4-max. Its genuine [headless](https://qwenlm.github.io/qwen-code-docs/en/users/features/headless/) rejection matched the weekly-credit diagnostic, failed result and zero input/output checks. No exact reset was reported. Tropical committed the failure and checkpoint, skipped the attempted provider and selected Claude automatically. Claude Code 2.1.352 (first-party Pro, claude-opus-5-5) proposed return n * 2. The original and current objectives matched. Eight seconds elapsed from session creation to completion at journal resolution. No second submission or intervention was needed for the proposal.

A separate usage check still showed Qwen exhausted. After inspecting the diff I approved it by digest in the synthetic checkout. Independent Python assertions for -7, 0 and 4 returned -14, 0 and 8. The approval and checks required human-equivalent review outside the automatic chain. No quota was induced or retried. The cross-session skip and revised release are tested with fixtures. Qwen success remains unverified.

## Account checks

Codex 0.180.0 reported ChatGPT prolite and a weekly window at 29% used, reset 1798322164 Unix. No Codex inference was requested here. See [earlier live tests](provider-capabilities.md).

Antigravity 1.6.3 supported agy login --status (exit 0), models (including Gemini Neon), and usage --json. The data contained description and groups only. Individual tier, Gemini and Claude/GPT groups each showed 100% remaining for weekly and 5h. Gemini resets were 2026-12-31T03:02:11Z and 2026-12-24T08:02:11Z respectively. Other resets were unknown. These are point-in-time native values. They establish neither a paid plan nor overage settings.

Google documents [personal OAuth, Cloud and key authentication](https://antigravity.google/docs/install/), [free and subscription entitlements](https://antigravity.google/docs/plans/), [credit overages](https://antigravity.google/docs/cli/credits/), [quota reporting](https://antigravity.google/docs/cli/commands/usage/) and [headless stdin, events and permissions](https://antigravity.google/docs/cli/headless/). Individual can have included access. The report does not establish subscription-backed inference. No prompt, login flow, credit operation or settings change was attempted. Tropical now requires signed-in status, visible groups and an exact recognized Pro or Ultra description in addition to user attestation. Those positive description formats are conservative fixture assumptions, unverified on a real paid account.

## New session under v0.3.0

The development debug build reopened the same database. For this independent task I disabled Claude in the temporary policy, enabled Codex, kept Qwen first and set a one-turn, 60-second budget with zero retries or switches. The [filtered events](unattended-live.json) show that `tropical run --auto` skipped Qwen on cooldown before login, skipped Claude and launched only Codex. The task asked it to keep double and add triple. The [ephemeral read-only Codex CLI](https://developers.openai.com/codex/noninteractive/) accepted the extra shell_tool disable flag and returned one replacement without tool events. Codex reported 9,270 input and 41 output tokens. The local changed, nonempty and no-trailing-space checks passed. A completion report and checkpoint were produced. I inspected the change, applied it with the digest and independently checked both functions for -7, 0 and 4. All six outputs matched. There was no second live Qwen submission.

The development dashboard also reopened the first session, displayed the recorded weekly failure and Claude success, and refreshed first-party Claude login, Codex plan and weekly usage and Antigravity Individual and quota groups. No personal configuration was changed. This audit used three live inference attempts in total, including the rejection.
