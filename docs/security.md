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

See [permissions, capability matrix and limits](permissions.md) before granting trust. Provider eligibility, handoff consent, subscription checks and cooldowns are separate from workspace permissions. Keep provider binaries, operating system tools and the external storage directory trusted. Never use a project-controlled PATH or temporary directory.

* Providers receive selected text in a private staging directory and continuation prompt. Each adapter requests restrictive native controls. These processes inherit the authentication environment. A temporary directory cannot confine a malicious executable, plugin or hook. Native tool requests are refused. The legacy Codex follow-up option keeps the shell disabled.
* Tropical accepts structured file proposals and literal requests for isolated execution. Only explicitly selected text files can be applied. Replacements can change program behavior, including future build scripts. Configure task arguments outside the checkout and review any code before running it in your ordinary environment. Network checks can disclose information in the URL.
* One writer lock covers a project. Linux pins the parent directory during replacement and rejects links. No writer lock prevents races with external editors or hostile concurrent writers. A filesystem write and its SQLite journal commits are separate. Inspect `tropical changes` and use `tropical recover` to reconcile interrupted writes against the recorded before and after bytes.
* Undo requires the current working bytes to match Tropical's write. It cannot restore externally modified content or reverse effects outside the selected files. Keep independent backups.

## Local data

SQLite, its WAL and exported sessions contain plaintext. Storage may include selected file content, prompts, diffs, provider messages and commands. Use an encrypted local volume and private directories. Redaction filters common credential patterns, private-key markers, terminal controls and sensitive path names. It is heuristic, with false positives and gaps, including fragmented, encoded or unusual secrets. Never submit secrets. Raw stderr and reasoning events are discarded. Provider applications retain their own logging and telemetry policies. Tropical has no telemetry client.

Completed sessions without pending operations or retained undo revisions are eligible for automatic retention cleanup. Deletion does not guarantee secure erasure. The CLI normally removes temporary directories when a turn ends. Abrupt termination can leave copies under the system temporary directory. Review these before reuse of a shared machine. SIGKILL can also leave detached subprocesses. Linux parent-death handling covers the direct child. Windows job assignment follows spawn. Neither ensures containment of every descendant.

## Recovering

`tropical export` is sensitive. Review it locally along with `tropical diff` and external tool effects. Running or interrupted sessions require `--reviewed` on resume. That flag acknowledges your reconciliation. It cannot make a remote side effect exactly-once. If repository bytes changed, preserve your edits and start a fresh session with verified facts. Never revert unknown changes just to satisfy the baseline check. A provider with unknown capacity remains unknown until actual evidence arrives.

## Unattended boundaries

Unattended runs apply the configured budget, directory, provider, stop and verification limits. Antigravity is excluded. Only trusted automatic profiles can enable direct edits or configured tasks by default. Previously granted exact rules can authorize matching requests. A blocked local request pauses at a checkpoint. Native escalation stops the attempt. Inspect the session and verify any external effects before resuming.

Ctrl-G explicitly sends the filtered last reply to the terminal clipboard via OSC 52. Use only with a trusted terminal. Clipboard history, multiplexers and remote sessions can expose it. The renderer never reads the clipboard. Native usage queries save filtered labels and quota information in local SQLite, including after the display cache expires.
