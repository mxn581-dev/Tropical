# Permissions and autonomy

Use `/permissions` before a session or between turns. Shift+Tab cycles Plan, Ask, Auto-edit and Auto. The bar shows the provider, model, requested reasoning effort, effective Tropical profile and routing policy. Routing Auto controls which provider to use. Permission Auto controls which operations can proceed.

| Profile | Selected workspace files | Commands | Network |
|---|---|---|---|
| Plan · blue | Inspect supplied snapshots and produce analysis. Reject proposals and recovery writes. | Block | Block |
| Ask · neutral | Stage edits until approved | Review | Review |
| Auto-edit · mint | Apply eligible edits | Review | Review |
| Auto · mango | Apply eligible edits after policy checks | Run exact configured tasks in isolation. Review other requests. | Review |
| Full access · coral | Apply eligible edits | Broader literal argv in isolation, with review for destructive requests | Review |

Review can use an existing exact grant. The network column concerns model-requested HTTPS checks. Discovery, native authentication, quota checks and sending a task to a provider are separate from tool permissions. They can contact the provider. Tropical requires explicit provider authorization for inference.

## Reasoning effort

Use `/effort` to open the picker before your first message or between turns. Select `default`, `low`, `medium`, `high`, `xhigh` or `max`. You can also type a command such as `/effort high`. Both `/effort reset` and `/effort default` remove Tropical’s override.

```sh
tropical --effort medium
tropical --plan --effort high run --provider codex "Find the cause of the failing check"
tropical resume --effort low --message "Summarize the findings"
```

Tropical saves the choice with the conversation. Retries and handoffs carry the same request. Switching or resuming restores the saved level unless you supply an override. New conversations and older sessions without a saved choice use Default. The effort setting leaves file access, permission checks, approval rules and routing unchanged.

The status bar shows the **requested** level. Each model can interpret the level differently, limit it, ignore it or reject the request. Higher effort can consume more time or quota. If a model rejects a level, try Default. Tropical sends no effort override for Default.

| Installed CLI | How Tropical requests effort |
|---|---|
| [Claude Code 2.1.352](https://code.claude.com/docs/en/model-config) | Passes `--effort LEVEL` in the restricted headless invocation. Availability depends on model. |
| [Codex 0.180.0](https://developers.openai.com/codex/config-reference/) | Passes `exec --effort LEVEL` before the stdin marker. The selected model determines the available reasoning levels. |
| [Qwen Code 0.30.3](https://qwenlm.github.io/qwen-code-docs/en/users/configuration/settings/) | Sets `model.reasoningEffort` in a new `.qwen/settings.json` inside the disposable provider directory. Leaves the project and user settings untouched. Native settings precedence and model support still apply. |
| [Antigravity 1.6.4](https://antigravity.google/docs/cli/headless/) | Passes `--effort LEVEL` with the plan and sandbox flags. The native `none` option is distinct from Tropical’s Default. |

## Select and reset

```sh
tropical --plan
tropical --auto-edit
tropical --auto
tropical --permissions full
tropical --plan run --provider codex "Plan a fix"
tropical trust
tropical --auto run "Fix the selected implementation and test it"
```

Start in Ask. Use `tropical config` to check the external policy and selected files before trusting a checkout. The interactive confirmation or explicit `tropical trust` enables automatic workspace operations. Trust is bound to the canonical workspace identity, selected paths, exclusions, constraints and automation configuration. Changes to those settings require a matching grant. Provider consent and handoff consent remain separate.

`/permissions plan|ask|auto-edit|auto|full|reset` selects a profile or resets the workspace. `/plan` and `/auto` are shortcuts. `/approve` opens a pending review or selects Ask when nothing is pending. Use Esc to defer. Finish or cancel a running turn before switching. Ordinary choices persist locally. Resuming uses the more restrictive of the session and workspace choices unless explicitly changed. The handoff contains the current profile. A quota switch retains it. Session and workspace rules include the requesting provider.

Full access needs a separate confirmation. In the CLI, trust the workspace first and type FULL at the terminal. In the TUI, select Full and confirm with Y. A new conversation, switching sessions or restarting ends that activation. A Full access event remains in history. The restarted session is capped at Ask. `tropical reset` or `/permissions reset` clears saved rules, trust and ordinary defaults without deleting the provider configuration.

## Review and recovery

`/changes` lists pending edits and applied edits still available for undo. `/diff` shows their diffs. For Ask, use `/approve` or the existing single-path `tropical diff` and `tropical apply ID PATH --approve DIGEST` flow. Read the complete change before accepting. For the CLI review flow, use the printed session and digest.

```sh
tropical review
tropical review ID --decision once --digest DIGEST
tropical review ID --decision reject --instructions "Keep my local implementation" --digest DIGEST
```

The terminal offers 1 for once, 2 for the session, 3 for the workspace, 4 for reject and 5 for reject with instructions. In the CLI use `session` or `workspace` for matching approvals. Those choices require trust and match the operation, provider, reported model, profile, automation state, workspace boundary, provider settings and exact selected baseline and proposed bytes. No prefix, command-name or directory wildcard grants. Protected edits and detected destructive operations need individual approval. Rejection instructions become session notes for subsequent turns.

Automatic writes require a fresh selected baseline, regular text paths, and either a clean Git comparison against both HEAD and index, an eligible new path, or the session's own previous write. Existing untracked files, unverified baselines, blanking a nonempty file and major truncations require review. Changes already staged on an earlier turn stay under review. Direct deletes are unsupported. A clean Git comparison cannot determine semantic safety. Review changes to code before running it outside isolation.

Before each write Tropical commits a checkpoint and the intended before/after bytes. It replaces one file at a time and journals the result. `/undo` reverses the latest write. `/restore path` reverses the session's writes to one path. `/restore` reverses all remaining writes in reverse order. The corresponding CLI commands are `tropical undo ID` and `tropical restore ID [--path PATH]`. A new file can be removed only while it still matches Tropical's bytes. A conflict stops recovery, so earlier paths in a multi-file restore may already be restored. Unrelated paths are untouched. For a crash between the filesystem and journal commits, use `tropical recover ID` to compare the actual bytes to both sides of the checkpoint. It never retries a write blindly. After an interrupted provider or external operation inspect effects before using `resume --reviewed`. Keep independent backups and avoid simultaneous writers.

## Automation policy

Add exact argument vectors to the external policy, for example with the relevant Python files selected.

```toml
[[automation.tasks]]
category = "test"
argv = ["python3", "-B", "test.py"]

[[automation.tasks]]
category = "lint"
argv = ["python3", "-m", "tabnanny", "."]
```

Categories are `build`, `test`, `lint` and `format`. No task is preapproved by default. Only format tasks can return changes to selected files. Those results pass the same edit checks. Tests and builds can run arbitrary code. Task output stays private to the sandbox and only the exit outcome is recorded. A passing command verifies the selected snapshot, which may differ from the entire project.

`--auto run` and `run --auto` use [bounded execution](configuration.md#unattended-proposals). For compatibility an untrusted workspace gets a visible warning and stays in proposal-only operation, respecting Plan. `run --overnight` uses the longer budget with the current profile. `--permissions auto` selects the profile independently of multi-step operation. The limits include elapsed time, retries, turns, switches, directories, verification and stops. Automatic edits can complete between steps. An operation needing approval checkpoints and pauses for `tropical review`. Do not interpret a completed proposal-only run as permission to write the proposals. Native escalation requests are denied and stop the attempt. Review the checkpoint before continuing.

## Provider capability matrix

Local Linux versions and help were inspected for this implementation. The links are official references. Mode names come from installed help where versions differ. Tropical sends a fresh prompt and the selected text to each restricted native process. Every profile uses the same restrictive native launch on a given provider. Broader Tropical permissions only authorize separately validated local operations after a successful response. No native confirmation is answered affirmatively.

| Provider | Available native controls | Tropical mapping and limitations |
|---|---|---|
| [Claude Code 2.1.352](https://code.claude.com/docs/en/cli-reference) | [Permissions](https://code.claude.com/docs/en/permissions) include manual, plan, acceptEdits, auto, dontAsk and bypassPermissions. Sandbox and tool availability are separate controls. | Restricted safe mode, empty built-in tool set, strict MCP, dontAsk, permission prompts off, slash commands and persistence off. Eligible for bounded work. |
| [Codex 0.180.0](https://developers.openai.com/codex/agent-approvals-security/) | Read-only, workspace-write and danger-full-access sandboxes. On-request, never and automatic review options. Read-only alone can still run commands. | [Ephemeral exec](https://developers.openai.com/codex/noninteractive/) with read-only sandbox, never request escalation, shell_tool disabled, web search disabled, no subagents or memory reads, user configuration ignored. Eligible for bounded work. The legacy read-only follow-up flag retains the reviewed-session gate and report handling with shell disabled. |
| [Qwen Code 0.30.3](https://qwenlm.github.io/qwen-code-docs/en/users/features/approval-mode/) | Plan, default, auto-edit, classifier-driven auto and yolo. [Sandbox backends](https://qwenlm.github.io/qwen-code-docs/en/users/features/sandbox/) depend on platform. | Safe mode, plan, zero tool calls, subscription mode, chat recording off. No container backend assumed. Eligible for bounded work. |
| [Antigravity 1.6.4](https://antigravity.google/docs/cli/headless/) | Plan, accept-edits, auto, terminal sandbox and [allow, ask and deny rules](https://antigravity.google/docs/permissions/). [Tool permission settings](https://antigravity.google/docs/settings/?tab=cli) are distinct from agent mode. | Plan, embedded server, sandbox, slash commands off, session-only strict settings denying file, command, web and MCP actions. Refuses reported permissive modes. Excluded from unattended routing because no verified global tool-off switch was found. |

The ordinary response protocol accepts one complete JSON object with `tropical_files` mapping selected paths to replacement text, optionally one `tropical_command` argument array or `tropical_get` HTTPS URL. Prose never runs. Native control requests cannot grant authority. Unknown or incompatible launch options fail the attempt. The adapter flags assume trusted native installations honoring documented behavior. A native CLI itself still needs account and network access. A tool notification may arrive after an effect. These restrictions cannot contain a malicious provider executable.

## Isolation and verification limits

Local commands require Linux x86-64, unprivileged user namespaces, util-linux tools, seccomp and a compatible system runtime. The runner uses [unshare](https://man7.org/linux/man-pages/man1/unshare.1.html), a temporary root, read-only system runtime mounts, cleared environment, [dropped capabilities](https://man7.org/linux/man-pages/man1/setpriv.1.html), private PID and network namespaces, and a syscall filter inherited by descendants. Only selected copies appear in `/work`. User-installed toolchains, the host project, credentials and most system configuration are absent. Commands requiring those resources can fail. No host fallback. Rejected syntax includes command chains, pipes, redirection, absolute program paths and shell expansion. The runner treats indirect execution as untrusted even for a configured test. It does not provide a VM or comprehensive resource quotas.

Network checks are separate, explicit HTTPS GETs through system curl with a clean environment, no redirects, no query strings or embedded credentials, and no response body returned to the agent. Inspect the exact URL, including any data in the path. Other request types are unsupported. The command and GET runners refuse execution on unverified platforms.

**Observed locally** — CLI versions and help, the installed Qwen settings loader reading `high` in a temporary project, Rust tests and lint, temporary Git repositories, child process isolation, Python compilation, linting, tests and formatting, conflicts, symlink denial, journal failure injection, undo and terminal interaction. The captures below are from the fixture terminal tour.

**Simulated** — All five profiles and all six effort choices against all four native-shaped fixture streams, quota failover, denials and interruptions. Tests inspect launch arguments and disposable settings. Actual model reasoning budgets remain unverified. No live inference, live quota exhaustion or successful external network request was used for this change. Windows command execution and live provider enforcement were not tested. Previous live observations are [historical](provider-capabilities.md).

## Terminal previews

![Reasoning effort picker](terminal/effort-picker.svg)

![Medium effort in a conversation](terminal/effort-conversation.svg)

![Profile picker](terminal/permissions-picker.svg)

![Ask review with a diff](terminal/permissions-review.svg)

![Status bar for each profile](terminal/permissions-status.svg)
