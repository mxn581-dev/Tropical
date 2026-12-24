# Architecture decisions

![Your terminal connects to Tropical, routing and native providers. A local journal stores session memory.](assets/branding/architecture.svg)

## From request to checkpoint

1. The CLI opens the project policy and SQLite journal for the launch directory. The session holds the objective, notes, selected file snapshots and recent conversation.
2. The router ranks providers. The driver checks authorization, native account evidence, cooldowns and sharing consent before starting a fresh process in a staging directory.
3. The adapter translates provider output into events. The journal commits each state change with its events. A confirmed quota failure can lead to a checkpoint and a new attempt with a different provider.
4. Workspace permissions determine whether proposed operations can proceed. A file replacement and a database commit are separate operations. Tropical records the intended bytes before writing so recovery can check the actual result.

See [permissions, recovery and isolation](permissions.md) for current behavior and the [runtime map](#runtime-map) for crate boundaries. The versioned notes below describe earlier builds.

## Changes in 0.3.0

The persisted session adds optional fields with Serde defaults. No database reset is needed when opening v0.2 journals. New event variants are forward additions. Preserve a separate database copy if you expect to downgrade. Filtered account observations are stored separately. The dashboard joins success, failure and model events by attempt UUID across retained project history.

Context compaction runs in the event projection. Original and current objectives, constraints, structured notes, current selected bytes and in-flight tools are independent of the rolling transcript. Proposal messages contribute paths and progress to that transcript. Exceeding ten entries folds all but four into 120-byte excerpts per message. Four chapters at a time become shorter first/last excerpts, keeping three such archive entries. Only the most recent eight provider and failure entries are included, while sharing checks consult every prior provider. Full normalized records remain local subject to redaction, size limits and configured retention.

A bounded run shares the ordinary writer lock, preflight and completion transaction. Repeated steps and outage retries re-enter routing with the same provider, fresh policy and baseline checks, and remaining time. Quota switches consume both the configured router and automation budgets. No model controls those limits. The final report accompanies a digest checkpoint under the same writer lock. An abrupt kill can preempt that report. The last committed projection and interruption gates remain authoritative.


## Changes in 0.2.0

The original milestones below describe 0.1. The [current audit](verification.md) and [live matrix](provider-capabilities.md) supersede their verification claims. The driver rechecks native login where supported, policy and selected bytes before launch. A selected manual transfer records a checkpoint before the next provider starts. Normalized terminal events, proposals, cooldown and outcome commit together. Optional previews are transient. Completed assistant messages form the durable dialogue. Local reconstruction preserves the objective and selected files. A one-turn Codex option permits explicitly requested native read-only commands on completed, reviewed sessions.

## Original decisions

M0. Use Rust libraries with a small command driver. One local project writer owns SQLite and a bounded child process at a time. Typed events and a projection commit together. Use short-lived provider executions with explicitly selected text files in a disposable directory. Return edits for human review. Do not run repository commands from model text. Fresh prompts carry observed facts and separately labelled claims. Fail closed when prior work cannot be reconciled. No provider was invoked for inference during the audit.

M1. Four crates separate configuration/domain, adapters, UI and driver. Project means canonical launch directory. Store policy outside the checkout under a hash of this path. PATH discovery is separate from explicit version probes, and auth is never inferred. Only native executables are resolved on Windows.

M2. The adapter selects arguments, encodes stdin and translates a bounded JSON stream. Drop raw stderr. Cancel through a watch channel, stop process groups on Unix and request tree termination on Windows. A successful exit without a terminal event is inconclusive. Python fixtures are test-only.

M3. Codex and Claude translate complete message blocks as they arrive, ignore reasoning blocks, and only consider provider error envelopes for switching. Error strings are version sensitive. Tests use synthetic native-shaped JSON.

M4. SQLite WAL with full synchronization writes a new immutable event and the current projection together. History survives projection compaction. The handoff includes the current selected text, bounded dialogue, structured user notes and provider-reported commands, distinct from local observations. Local state is plaintext. Retention deletes only expired completed sessions with no pending proposals.

M5. A project lock serializes runs and approvals. A failed turn commits scratch edits and a checkpoint before another CLI sees any data. Both sides must allow handoff. Only confirmed quota failures may switch. Unknown outcomes require review. A separate single-file approval checks the content hash and starting bytes.

M6. Antigravity consumes one user envelope and closes stdin. Qwen uses text stdin and stream-json output. Account quota retrieval is kept separate from local usage. Native authentication is untouched. Fixtures verify dispatch, not provider acceptance.

M7. Scheduler ranks candidates separately from authorization. Manual pins, priority and auto preserve order, conserve defers the first, round-robin advances after the last recorded run, task matches keywords, quota-aware sorts known headroom before unknown then exhausted. Only confirmed exhaustion supplies local headroom today. Native agy usage is explicit and display-only.

M8. Ratatui redraws only when state changes. One asynchronous execution feeds UI events. Idle input uses blocking terminal polling, with faster polls during a turn. Coco has compact and expanded forms. Rendering supports headings, bold text, fenced keywords and colored diff lines. Native permission elevation is refused. The CLI handles file approval.

M9. At a completed tool boundary, re-read selected scratch paths before committing the tool result. A cold restart sees running or interrupted status and requires explicit reconciliation. Linux sets a parent-death signal, Windows attaches the child to a kill-on-close job. Detached descendants and an abrupt kill before the first boundary remain risks. Git observations are HEAD and selected index entries. Compare captured working bytes separately before switching and applying.

M10. Verification uses a temporary installation and isolated terminal, process and SQLite benchmarks. An optional Codex app-server request reads rate windows and stores only numeric observations. No daemon, login or paid fallback runs in the background.

## Runtime map

|Crate|Responsibility|
|---|---|
|tropical-core|Project policy, scheduler trait, redaction, selected files, typed records, journal, materialized session and handoff|
|tropical-providers|Executable discovery, version probes, adapter trait, process limits, native event translation and optional quota reports|
|tropical-cli|Clap commands, writer lock, authorization checks, execution lifecycle and terminal controller|
|tropical-tui|Crossterm input, Ratatui rendering, display state, minimal Markdown and Coco|

A UUID identifies each session, task, provider attempt and event. A new user turn has its own task ID. The history sequence orders events even when wall-clock seconds coincide. The current session row holds the latest projection, including proposed and original content. History remains append-only during normal use, with deletion at session retention boundaries. There is no general migration or historical projection rebuild facility yet.

A scheduler returns an order. The driver still enforces enablement, subscription confirmation, handoff consent, cooldown, installation, switch count and an attempted-provider set. Policy is rechecked on each launch. Provider output is capped at 512 KiB per line and 8 MiB per run. A command exit without a terminal event never establishes success.

When a turn fails, the child is stopped and selected scratch bytes are reconciled. Outstanding tools, malformed streams and uncertain outcomes force review. On confirmed exhaustion, the driver records the failure, cooldown and checkpoint before preparing a fresh handoff. It verifies the policy and selected working bytes and populates a fresh scratch directory from the projection. Only the receiving model can decide whether it understands a task. Tropical supplies the evidence and requests verification. It cannot prove semantic continuity or impose exactly-once execution on a remote agent.
