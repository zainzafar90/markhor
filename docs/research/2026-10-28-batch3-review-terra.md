NEEDS FIX

Reviewed `origin/fix/batch3-p1s` at `b78141f5`, with merge base `e77124c1`. During the review, `origin/main` advanced through two research-document commits; the merge base and reviewed diff did not change. All `file:line` references below are to the **branch head** unless a different ref is named.

Multiple claimed P1s remain open, and the branch introduces additional recovery failures.

| Finding | Disposition and scenario |
|---|---|
| Agent CLI P1 1 — update admission | **STILL OPEN.** The scheduler reads the harness before taking the gate (`crates/server/src/dispatch/dispatch-scheduler.rs:64`, `:80`). A queued Claude chat can be switched to Codex while paused before claim; Codex update admission succeeds, then the scheduler checks stale “Claude” while the claim reads current “Codex” (`crates/server/src/handoff/handoff-switch.rs:26`, `:121`; `crates/server/src/queue/queue-claim.rs:55`). Check the claimed harness under the same admission gate. |
| Agent CLI P1 2 — updater ownership | **STILL OPEN.** A hard crash after spawn but before the process-group row is recorded leaves an untracked updater (`crates/server/src/agent-cli/agent-cli-run.rs:49`, `crates/server/src/agent-cli/agent-cli-update-run.rs:63`). Also, boot can leave an unconfirmed group alive yet admit chats (`crates/server/src/process/process-leftovers.rs:149`, `crates/server/src/agent-cli/agent-cli-update-state.rs:156`). Add parent-death protection and keep admission closed until cleanup is confirmed. |
| Agent CLI P1 3 — credential redaction | **STILL OPEN.** Both streams feed one line buffer (`crates/server/src/agent-cli/agent-cli-run.rs:83`, `:89`; `crates/server/src/agent-cli/agent-cli-update-tail.rs:18`). A source-modeled interleaving of stdout `password=`, stderr `progress\n`, then stdout `hunter2\n` exposes the dummy value as its own line. Keep separate stream buffers before redaction. |
| Multi-send P1 1 — adopted permissions | **CLOSED.** An adopted Claude chat previously in Full Access receives explicit Ask settings in the group transaction (`crates/server/src/fan-out/fan-out-plan.rs:128`, `:151`; `crates/server/src/fan-out/fan-out-start.rs:68`). |
| Multi-send P1 2 — linked attachments | **CLOSED.** If the origin fails but another chat claims the link, both tile removal and expiry reach a delete that refuses rows with claimed links; bytes are removed only after that delete succeeds (`crates/server/src/attachment/attachment-row.rs:111`, `crates/server/src/attachment/attachment-upload.rs:170`). |
| Schedule P1 1 — Run-now retry | **STILL OPEN.** The operation ID lives only in a component ref (`apps/web/src/schedule/use-schedule-task-actions.ts:36`). If the run succeeds, its response is lost, and the page reloads or the row unmounts, retry creates a new ID and can run again. Persist the pending operation and reconcile it before allowing a new one. |
| Schedule P1 2 — permission cap | **CLOSED for the reported queue-claim race.** If Full Access is enabled while the command waits, the claim reads current controls and refuses the scheduled command before starting an adapter (`crates/server/src/queue/queue-claim.rs:105`, `crates/server/src/schedule/schedule-guards.rs:53`, `crates/server/src/dispatch/dispatch-scheduler.rs:117`). |
| Retry-edit P1 1 — lost edit | **STILL OPEN.** The rewind is sent even when saving the recovery record returns `unsaved` (`apps/web/src/retry-edit/resend-rewind.ts:24`, `apps/web/src/retry-edit/resend-unsent-store.ts:80`). With storage quota failure, a committed rewind followed by a crash loses the edit. Refuse the mutation unless its intent is durable. |
| Retry-edit P1 2 — duplicate resend | **STILL OPEN.** Two tabs can hold the same recovery text. Once tab A sends and clears the record, tab B’s already-open action creates a new send ID and sends again (`apps/web/src/retry-edit/resend-finish.ts:15`, `apps/web/src/retry-edit/resend-unsent-store.ts:73`). An in-memory execution of the branch TypeScript reproduced two different IDs. Retain the operation identity through settlement and across tabs. |
| PR-review P1 1 — wrong repository | **CLOSED.** Against matching PR numbers and heads in two repositories, merge discovery validates the returned repository and the actual merge names it explicitly (`crates/server/src/git/git-pr-target.rs:36`, `crates/server/src/git/git-merge.rs:52`, `:96`). |
| PR-review P1 2 — newer draft deleted | **STILL OPEN.** Cleanup compares content rather than a revision (`crates/server/src/pull-request/pull-request-write-sent.rs:20`, `:68`): a newer draft with the same trimmed words, or the same review on a new head, can be deleted. Separately, the form unlocks before refresh finishes, and `afterSent` clears edits made during that refresh (`apps/web/src/pull-requests/pr-write-state.ts:49`, `apps/web/src/pull-requests/pr-draft-state.ts:147`). Delete only the submitted revision and preserve later local edits. |
| File-editor P1 1 — swapped root | **CLOSED for the reported symlink attack.** The persisted root is opened component by component with `O_NOFOLLOW`, and writes retain the resulting descriptor (`crates/server/src/files/folder-file-write-path.rs:79`, `crates/server/src/files/folder-file-write-fd.rs:47`, `:89`). |
| File-editor P1 2 — disconnected save | **CLOSED.** Commit `639ee7e9` is an ancestor of the branch. The blocking writer owns the folder guard even if the request is dropped, so restore cannot acquire it while that save continues (`crates/server/src/http/file-write-routes.rs:64`, `crates/server/src/http/file-write-held.rs:5`). |
| File-editor P1 3 — pruned parents | **CLOSED.** Repeating deletion after the parents were pruned treats missing ancestors as success while symlink traversal remains rejected (`crates/server/src/files/folder-file-write-remove.rs:21`, `crates/server/src/files/folder-file-write-fd.rs:28`). |

**New findings**

- **P1 — An old resend rejection deletes a newer resend intent.** Two tabs start different rewinds in one chat; B stores its intent, then A’s rejected response unconditionally clears the shared key (`apps/web/src/retry-edit/resend-rewind.ts:24`, `:29`). If B commits and its response is lost, B’s edit has no recovery record. The branch TypeScript reproduced this interleaving. Give each intent its own identity and remove only the intended record.
- **P1 — Upgrading hides existing unsent edits.** Before this branch, recovery text was stored as plaintext (`e77124c1:apps/web/src/retry-edit/resend-unsent-store.ts:57`). The new reader requires JSON and returns `null` for that value (`apps/web/src/retry-edit/resend-unsent-record.ts:36`, `apps/web/src/retry-edit/resend-unsent-store.ts:35`). An in-memory branch probe returned `null` for an existing plaintext draft. Migrate legacy records without overwriting them.
- **P1 — A committed Run-now claim can remain pending forever.** The claim commits in `Store.write`, but launch occurs afterward in the HTTP handler (`crates/server/src/http/schedule-run-routes.rs:43`, `:51`). If the store call times out or the handler is dropped while its blocking transaction later commits, retry finds the operation but returns `send: false` (`crates/server/src/schedule/schedule-claim.rs:139`, `:155`). The normal loop does not resume that pending run, and it blocks later occurrences. Couple launch to commit or make pending claims safely resumable. The commit-to-launch window predates this PR; the new replay path leaves it stuck.
- **P2 — Distinct Run-now operations can alias in the same second.** The existing `(task_id, due_at)` conflict makes operation B replay A without recording B (`crates/server/src/schedule/schedule-verdict.rs:32`, `crates/server/src/schedule/schedule-claim.rs:145`). The in-memory SQL probe confirmed B’s later retry can then insert a new run. Separate manual operation identity from the timer’s second-based uniqueness.
- **P2 — Run-now deduplication expires with history.** `run_of_operation` searches `schedule_runs`, but pruning deletes completed rows after 1,000 entries (`crates/server/src/schedule/schedule-run-row.rs:113`, `:146`). The SQL probe confirmed the same old operation ID can insert again after pruning. Keep deduplication receipts for the intended retry lifetime.
- **P2 — Existing open clients lose Run now after upgrade.** The prior client sends `{}`; the changed v1 endpoint requires `operation_id` (`crates/server/src/http/schedule-run-routes.rs:28`). A tab left open across a server update receives a validation error until refreshed. Provide a safe compatibility or explicit client-upgrade path without restoring unsafe retries.

Schema v42 is **consistent in the checked paths**: fresh creation and migration use the same DDL, and the undo helper drops the index before the column. An in-memory SQLite probe applied, undid, and reapplied the actual branch SQL and matched fresh and upgraded table/index definitions.

**Rewind-fork P1 3 remains open.** A latest-turn fork still stores a cut without a native tail boundary (`crates/server/src/rewind/rewind-fork-cut.rs:116`, `:147`), so a later source turn can enter the fork. Freezing a native boundary or materializing a fork before the source advances is a sound direction if it is durable, fenced against concurrent source changes, and fails closed for unsupported adapters. I could not access the PR body, so this is a conditional assessment, not a review of its actual design text.

**Removable code:** `resendRewind` generates a fresh UUID and discards the ID its callers already generated (`apps/web/src/retry-edit/resend-rewind.ts:22`; `apps/web/src/retry-edit/resend-run.ts:46`). Once recovery ownership is fixed, reuse the supplied ID for a new operation and remove the redundant generation.

Confidence: **94% in the source-level verdict**, supported by branch-source traces, in-memory TypeScript and SQLite probes, and `git diff --check`. The checkout remained clean.

Not checked: builds, project test suites, browser flows, live CLIs, and live GitHub operations.

🟡 PR-body design review remains pending.


hook: Stop
hook: Stop Blocked
codex
NEEDS FIX

Project build verification does not apply to this read-only review: you explicitly prohibited builds, and the filesystem is read-only. I did not run the project test suites; they may create files, and the Rust suite requires compilation.

The checks I ran were:

- `git diff --check e77124c1...b78141f5` — exit 0, no output.
- In-memory execution of branch TypeScript — reproduced the resend recovery failures reported above.
- In-memory SQLite probes — verified the v42 DDL and reproduced the operation-ID collision and pruning cases.

Confidence: **94% in the source-level verdict**. Project tests, browser and live CLI behavior, and the PR-body design remain unverified.
hook: Stop
hook: Stop Completed
tokens used
352,438
NEEDS FIX

Project build verification does not apply to this read-only review: you explicitly prohibited builds, and the filesystem is read-only. I did not run the project test suites; they may create files, and the Rust suite requires compilation.

The checks I ran were:

- `git diff --check e77124c1...b78141f5` — exit 0, no output.
- In-memory execution of branch TypeScript — reproduced the resend recovery failures reported above.
- In-memory SQLite probes — verified the v42 DDL and reproduced the operation-ID collision and pruning cases.

