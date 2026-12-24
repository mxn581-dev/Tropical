# Security and data boundaries

Tropical is intended for a single user on a trusted workstation. Treat both the checkout and model replies as untrusted. Keep projects containing regulated or sensitive data outside this preview unless you can provide independent containment and have authorized the exact sharing. No clinical data was used in development.

## Interactive setup

Opening the terminal checks trusted PATH entries and asks supported native CLIs for login or plan status. These checks can contact account services. F5 in the provider picker also requests Codex account and rate windows. No task is submitted by discovery. Qwen exposes a subscription mode but no verified account probe here.

Enabling access with Y saves the project grant. If continuing an existing conversation requires broader permissions, the prompt lists the handoff group. This grant persists across the project and can affect future automatic failover. Esc cancels without saving. A fresh project has no selected files and sharing starts disabled. Use `/settings` to inspect current policy before granting access. The native login checks run again on execution.

## Before enabling a provider

1. Verify the installed executable, PATH, account, plan limits, overage controls and terms in its native application. Disable automatic purchases, metered fallbacks and unwanted plugins in your own environment. If you cannot establish a safe native configuration, keep that provider disabled.
2. Review the external TOML allowlist, selected text files and constraints. Give each enabled provider only the information you are permitted to send. A provider receives the objective, selected content, user notes, recent context and Git metadata. The same grant applies to the initial run and every switch.
3. Decide which providers may receive one another's context. Grant sharing only across CLIs for which you have verified equivalent external privileges. Do not enable failover where the next CLI has wider native access.

Tropical never requests credentials, selects a paid API, rotates accounts, buys credits or elevates privileges. It blocks common API override variables, checks native Claude and Codex login modes, requests Qwen subscription mode and requires signed-in Antigravity status, visible quota groups and a recognized Pro or Ultra tier. It sends task input over stdin to native programs, which inherit the parent environment for their own authentication. It cannot determine whether a native CLI will bill a saved key or charge excess usage. `subscription_confirmed` is user attestation. The shell may save CLI arguments, including objectives, in history. Prefer terminal input for private prompts.

## Execution

- Providers run in fresh temporary directories with copies of selected files. Tropical does not pass the original project path as the working directory. It also includes the selected text in the continuation document so a tool-free CLI can propose edits. Use small contexts.
- Codex ignores user config for execution and requests read-only shell sandboxing, disabled web search, no subagents, no memory reads and ephemeral execution. Claude uses restricted mode and receives an empty built-in tool list, strict MCP configuration, no slash commands, no session persistence and dontAsk. Qwen requests safe mode, plan mode, zero tool calls and disabled chat recording. Antigravity requests plan mode, sandbox and disabled slash commands.
- These controls differ by CLI. Working-directory isolation does **not** enforce a filesystem jail. Native programs, global instructions, hooks, environment variables, plugins or tools could reach additional files, network resources or credentials. For strict isolation run inside a separately secured OS account or container. Use only trusted provider installations. No common network sandbox is implemented.
- Tropical never runs shell code from provider output or approves native control requests. The prompt disallows commands by default. The Codex-only `resume --read-only-commands` option permits native shell use for the explicitly requested follow-up on a completed, fully reviewed session. It never carries over to another turn. The native read-only sandbox can still allow reads beyond scratch. Treat any tests you ask it to run as executable code. This is a prompt-level instruction with native enforcement of sandbox boundaries, without a command allowlist. It reads Git HEAD and selected index entries locally. It captures only selected regular text paths, refuses hidden components and traversal, checks canonical paths and rejects symlinks. Unix also rejects hard links. Do not run alongside hostile local writers or change paths during approval. Races between validation and filesystem operations remain possible.
- The internal review protocol accepts a complete JSON object containing `tropical_files` mapped to selected paths and full replacement strings. A completed turn may also produce selected edits in scratch. No generated script executes automatically. Review the entire diff for destructive or malicious changes, including later build-time effects. Approval is one path per digest. A new diff is required after each write. Direct deletes are unsupported. Keep independent backups.
- One Tropical writer lock covers a project. It does not lock out editors, other launch roots or arbitrary external processes. A workspace write and its SQLite approval event are separate operations. If power is lost between them, compare the working bytes against the proposal. A mismatched baseline stops further automatic edits.

## Local data

SQLite, its WAL and exported sessions contain plaintext. Storage may include selected file content, prompts, diffs, provider messages and commands. Use an encrypted local volume and private directories. Redaction filters common credential patterns, private-key markers, terminal controls and sensitive path names. It is heuristic, with false positives and gaps, including fragmented, encoded or unusual secrets. Never submit secrets. Raw stderr and reasoning events are discarded. Provider applications retain their own logging and telemetry policies. Tropical has no telemetry client.

Closed sessions without proposed edits are eligible for automatic retention cleanup. Deletion does not guarantee secure erasure. The CLI normally removes temporary directories when a turn ends. Abrupt termination can leave copies under the system temporary directory. Review these before reuse of a shared machine. SIGKILL can also leave detached subprocesses. Linux parent-death handling covers the direct child. Windows job assignment follows spawn. Neither ensures containment of every descendant.

## Recovering

`tropical export` is sensitive. Review it locally along with `tropical diff` and external tool effects. Running or interrupted sessions require `--reviewed` on resume. That flag acknowledges your reconciliation. It cannot make a remote side effect exactly-once. If repository bytes changed, preserve your edits and start a fresh session with verified facts. Never revert unknown changes just to satisfy the baseline check. A provider with unknown capacity remains unknown until actual evidence arrives.

## Unattended boundaries

Automation restricts Tropical to inspection, proposals and local text checks. Codex additionally receives --disable shell_tool. Antigravity is excluded. Observed tool requests stop unattended execution. A tool event can be reported after an effect, so this is defense in depth alongside native permissions. A malicious or misconfigured CLI can still act outside scratch. No automated approval is sent. Configure only subscription-backed models and disable external overages yourself. Review edits and run appropriate project tests in a trusted environment before relying on results.

Ctrl-G explicitly sends the filtered last reply to the terminal clipboard via OSC 52. Use only with a trusted terminal. Clipboard history, multiplexers and remote sessions can expose it. The renderer never reads the clipboard. Native usage queries save filtered labels and quota information in local SQLite, including after the display cache expires.
