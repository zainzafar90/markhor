NEEDS FIX

Reviewed `origin/fix/batch3-p1s` at **`c99dd9d4`**. `origin/main` advanced during the review to `f67b1e2a`; that commit adds a research document, and the merge base remains `e8a7dfb7`. All file and line references below are to the pinned branch head.

The prior review’s open findings and new P1/P2 findings:

- **Agent CLI P1 1 — CLOSED.** Retried switching a queued chat from Claude to Codex while Codex update admission holds the gate. The claim reads and checks the current harness inside that gate (`crates/server/src/dispatch/dispatch-scheduler.rs:80`, `crates/server/src/dispatch/dispatch-claim.rs:22`, `crates/server/src/queue/queue-claim.rs:106`).

- **Agent CLI P1 2 — STILL OPEN.** If the server dies after spawning the updater but before recording its group, a quick restart has no row to hold admission while the watchdog gives a TERM-resistant child three seconds to exit (`crates/server/src/agent-cli/agent-cli-run.rs:63`, `crates/server/src/agent-cli/agent-cli-update-run.rs:63`). Recorded groups also have the watchdog/boot-signal race described in new P1 1 below. Require ownership before execution and confirm the whole group is gone before reopening admission.

- **Agent CLI P1 3 — CLOSED for the reported stream interleaving.** Retried stdout `password=`, stderr `progress\n`, then stdout `hunter2\n`: each stream now has its own unfinished-line buffer before redaction (`crates/server/src/agent-cli/agent-cli-update-tail.rs:57`, `:67`).

- **Schedule P1 1 — STILL OPEN.** With browser storage blocked or full, Run now still sends using an ID kept only in memory. If the response is lost and the page reloads, the next attempt gets a new ID and can run again (`apps/web/src/schedule/schedule-run-operation.ts:20`, `:24`; `apps/web/src/schedule/use-schedule-task-actions.ts:39`). The in-memory branch-code probe reproduced the changed ID. Refuse the operation when its retry ID cannot be persisted.

- **Retry-edit P1 1 — CLOSED for the reported unsaved-intent scenario.** When the initial intent save fails, the rewind is not sent (`apps/web/src/retry-edit/resend-rewind.ts:26`). Two other lost-intent paths remain in new P1s 4 and 5.

- **Retry-edit P1 2 — STILL OPEN.** Two tabs can finish the same recovery whose stored text is `null`. After the rewind returns the original text, it no longer matches the captured `null`, so each tab can create a different send ID (`apps/web/src/retry-edit/unsent-resend.tsx:30`, `:43`; `apps/web/src/retry-edit/resend-unsent-store.ts:151`). An in-memory execution of the branch code produced two IDs. Preserve the recovery’s send ID when resolving its text.

- **PR-review P1 2 — STILL OPEN.** Retried a newer same-text draft saved while the server is fetching the PR header. `revision_sent` runs afterward, captures that newer row as the submitted revision, and deletes it after posting; matching also ignores the draft’s head (`crates/server/src/pull-request/pull-request-write.rs:51`, `:65`; `crates/server/src/pull-request/pull-request-write-sent.rs:19`, `:97`). The local edit counter protects edits made during refresh, but cannot identify the submitted server revision. Send an explicit revision with the write.

- **Rewind-fork P1 3 — STILL OPEN.** Forking the latest source turn still produces a cut with no native tail boundary; a later source turn can enter the fork (`crates/server/src/rewind/rewind-fork-cut.rs:116`, `:137`, `:147`). Freeze or materialize the native boundary before the source advances.

- **New P1: an old resend rejection deletes a newer intent — STILL OPEN.** The sequential case is guarded, but the ownership read and deletion are separate operations. A modeled cross-tab interleaving in which B stores its intent after A’s read and before A’s clear still deletes B (`apps/web/src/retry-edit/resend-rewind.ts:35`; `apps/web/src/retry-edit/resend-unsent-store.ts:125`). Use per-operation records or an atomic ownership mechanism.

- **New P1: upgrading hides plaintext unsent edits — CLOSED for the reported plaintext case.** A legacy plaintext value is now read and migrated (`apps/web/src/retry-edit/resend-unsent-store.ts:26`, `:42`; `apps/web/src/retry-edit/resend-unsent-record.ts:43`). The concurrent migration race is new P1 6 below.

- **New P1: a committed Run-now claim remains pending after a dropped handler — CLOSED for that reported window.** `write_then` invokes the launch after commit even if the HTTP caller is dropped; a replay has `send: false`, so it does not launch the same claim twice (`crates/server/src/store/store-handle.rs:68`, `:84`; `crates/server/src/schedule/schedule-claim.rs:161`; `crates/server/src/schedule/schedule-loop.rs:74`). A separate, **pre-existing** limitation remains: after three delivery persistence failures, the worker returns with the run pending until boot recovery, which can block later occurrences (`crates/server/src/schedule/schedule-send.rs:39`, `:50`; `crates/server/src/schedule/schedule-loop.rs:133`).

- **New P2: same-second Run-now operations alias — CLOSED for the reported retry.** Distinct operation IDs now obtain distinct rows and replay their own rows (`crates/server/src/schedule/schedule-claim.rs:142`). The synthetic future slot introduces new P1 2 below.

- **New P2: Run-now deduplication expires with history — STILL OPEN.** Receipts survive ordinary pruning for 30 days, but the client imposes no matching retry expiry. After 30 days and more than 1,000 newer runs, pruning can remove the receipt and an old pending retry can run again (`crates/server/src/schedule/schedule-run-row.rs:113`, `:146`; `apps/web/src/schedule/schedule-run-operation.ts:11`). The branch SQL reproduced the deletion.

- **New P2: existing open clients lose Run now after upgrade — CLOSED for the requested upgrade path.** An old `{}` request receives an explicit instruction to reload and does not launch (`crates/server/src/http/schedule-run-routes.rs:29`, `:36`, `:47`).

New P1 findings from this round:

1. **The watchdog can exit before killing resistant updater children.** On server death, if boot sends group TERM before the watchdog processes pipe EOF, its `trap 'exit 0' TERM` ends the watchdog. Boot then treats the leader’s exit as termination and removes the ownership row even if another group member survives (`crates/server/src/agent-cli/agent-cli-watch.sh:1`, `:3`; `crates/server/src/process/process-stop.rs:57`, `:64`; `crates/server/src/process/process-leftovers.rs:149`). An isolated fake-process probe delayed the watchdog and found a TERM-resistant child alive after the production three-second grace. Keep the watchdog effective through this signal race and retain the admission hold until the **whole group** is confirmed gone.

2. **A manual run can consume the next scheduled timer slot.** Two distinct Run-now operations in second `N` can place the second row at synthetic `due_at = N+1`. If the timer is due at `N+1`, its claim advances `next_due_at`, but its insert conflicts with that manual row and returns no claim, silently losing the scheduled occurrence (`crates/server/src/schedule/schedule-claim.rs:105`, `:126`, `:146`; `crates/server/src/schedule/schedule-verdict.rs:33`). An in-memory execution of the branch SQL reproduced the advance with no timer row. Separate manual identity from timer slots, and do not advance a timer after a conflicting insert.

3. **A late Run-now response can erase a newer operation’s retry ID.** Tabs A and B retry operation X; A receives success and starts operation Y; then B’s delayed success for X calls `settled(taskId)` and removes Y’s stored ID. If Y’s response is lost, a reload retries with a fresh ID and can duplicate Y (`apps/web/src/schedule/use-schedule-task-actions.ts:39`; `apps/web/src/schedule/schedule-run-operation.ts:32`). The branch-code probe reproduced the sequence. Clear only the operation ID whose response settled.

4. **An outcome-unknown rewind response deletes its recovery record.** A store operation can time out while its blocking transaction later commits. The server returns `persistence_failed` with “retry with the same id,” but the client classifies the HTTP 500 as `rejected` and clears the intent; a reload can then lose the edited replacement after the rewind (`crates/server/src/store/store-handle.rs:119`; `crates/server/src/http/http-error.rs:64`; `apps/web/src/api/http-call.ts:77`; `apps/web/src/retry-edit/resend-rewind.ts:33`). The branch-code probe confirmed that the 500 clears recovery. Retain the record for uncertain outcomes. This behavior was present at the first reviewed branch head; it is newly identified in this review.

5. **A failed second intent save deletes an existing intent.** Tab A has a durable rewind intent. Tab B hits a storage quota error while saving another intent; its failure path unconditionally calls `clear`, deleting A’s persisted record. If A commits and its response is lost, its edit has no recovery record (`apps/web/src/retry-edit/resend-rewind.ts:26`; `apps/web/src/retry-edit/resend-unsent-store.ts:104`, `:125`). The branch-code probe reproduced the deletion. A failed save must leave the previously stored record intact.

6. **Legacy migration can overwrite a newer pending intent.** Tab A reads legacy plaintext, then tab B stores a new rewind intent before A writes the migrated record. A’s unconditional migration write replaces B’s record; B can subsequently commit without a recovery record (`apps/web/src/retry-edit/resend-unsent-store.ts:26`, `:33`, `:42`). A modeled cross-tab interleaving reproduced the overwrite. Make migration conditional on the value still being the legacy value, or keep intents in separately owned records.

`git diff --check origin/main...origin/fix/batch3-p1s` passed, and the checkout was clean at the final check. The focused probes used branch TypeScript and SQL in memory and isolated fake shell processes; the cross-tab cases were modeled interleavings.

Confidence: **94% in the source-level verdict**. No builds, project test suites, browser race tests, real agent updates, or full server boot-recovery tests were run.

🟡 Merge is blocked by the open findings.

