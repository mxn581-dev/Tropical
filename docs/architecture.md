# Architecture decisions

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
