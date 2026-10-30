NEEDS FIX

Reviewed branch head `87fe05ed` against merge base `ebb4c6c`. File references below are to that branch head.

**Prior open items**

1. **CLOSED — unknown steer:** resolving a stranded OpenCode steer sets retirement; the next ordinary turn starts a fresh session (`crates/server/src/queue/queue-retire.rs:13`, `crates/server/src/queue/queue-claim.rs:179`). The new context-loss problem is below.
2. **STILL OPEN — committed denials:** if OpenCode’s permission reply fails, the adapter logs the error and proceeds; SQLite still says denied and the native agent may remain blocked (`crates/server/src/dispatch/active-run-delivery.rs:69`, `crates/adapter-opencode/src/approval_drive.rs:79`).
3. **CLOSED — losing Send-now edit:** when another tab promotes the row, the edited text is retained outside the unmounted row and displayed (`apps/web/src/steer/use-held-edit.ts:21`, `apps/web/src/steer/held-edit-note.tsx:9`).
4. **STILL OPEN — shared-process registration gap:** a crash after spawn but before the asynchronous note is recorded leaves boot cleanup without that process identity (`crates/adapter-opencode/src/server.rs:163`, `crates/server/src/notes/notes-listen.rs:54`).
5. **STILL OPEN — scratch storage:** Git writes the snapshot before the 256 MiB admission check. A large incompressible tracked file can exhaust disk during capture (`crates/server/src/checkpoint/checkpoint-snapshot.rs:123`, `crates/server/src/checkpoint/checkpoint-turn-diff.rs:71`).
6. **STILL OPEN — search size bound:** a file can grow after the metadata check and before Git reads it. The unreadable-name case is addressed (`crates/server/src/project-search/project-search-bounds.rs:129`, `crates/server/src/project-search/project-search-run.rs:147`).

**Prior P2s**

1. **CLOSED — false unknown-steer fence:** a requeued steer running as its own unknown turn has a non-null `run_id`, so it no longer fences later work (`crates/server/src/queue/queue-ready.rs:13`). Confirmed with an in-memory SQL probe.
2. **STILL OPEN — pinned snapshot deletion:** trimming can observe “unpinned,” then a patch can pin the generation before deletion; the patch can still lose its objects (`crates/server/src/checkpoint/checkpoint-scratch.rs:174`, `crates/server/src/checkpoint/checkpoint-turn-patch.rs:69`).
3. **CLOSED — cancelled pre-scans:** a blocking scan retains its admission slot until it exits, even after its request is dropped (`crates/server/src/project-search/project-search-bounds.rs:78`).
4. **STILL OPEN — scoped search rejected by unrelated files:** the 1,000-large-file case is fixed, but a repo with over 300,000 listed paths outside `src` still hits the global listing limit before scope is applied (`crates/server/src/project-search/project-search-bounds.rs:63`, `crates/server/src/project-search/project-search-index-list.rs:145`).
5. **CLOSED — history scan per queued row:** the unknown lookup uses the new partial index (`crates/server/src/store/store-schema-fence.rs:5`). An in-memory 100,000-history/200-chat probe used that index.

**New P1s**

1. **An expired approval can still reach the agent.** A slow earlier steer holds the delivery worker; a later approval times out and is marked expired. When the worker reaches it, both the closed acknowledgement and an available send can be ready, and `select!` can send the approval anyway. An **Allow** can therefore execute after Markhor reports it expired. Make delivery and expiry share one authoritative settlement (`crates/server/src/dispatch/active-run-delivery.rs:107`, `crates/server/src/approval/approval-decide.rs:116`).
2. **Retirement silently discards the agent’s chat context.** After cancelling an unknown steer, the next turn starts a fresh OpenCode session without a handoff or context-lost notice. “Continue the plan” is sent to an agent that never saw the plan, while the UI still shows the prior conversation. Preserve or seed safe context and tell the user before continuing (`crates/server/src/queue/queue-claim.rs:179`, `crates/server/src/dispatch/dispatch-input.rs:35`, `crates/adapter-opencode/src/setup.rs:48`).

`origin/main` advanced to `007198ed` during review. A read-only merge check found conflicts, including queue claim, shared-process ownership, and schema migration files; those need integration before merge.

Confidence: **85%**. The checkout remained clean; `git diff --check` passed. No builds, application suites, browser runs, or live-provider tests were run.

🟡 Merge is blocked on the findings and conflicts above.


hook: Stop
hook: Stop Blocked
codex
