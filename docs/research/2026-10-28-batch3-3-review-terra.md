NEEDS FIX

Reviewed `origin/fix/batch3-p1s` at `5511c8cb`, against merge base `04b0c3b0`.

Previous findings:

- **STILL OPEN — latest-turn fork:** a fork without a next run still has no native tail boundary, so later source turns can enter it (`crates/server/src/rewind/rewind-fork-cut.rs:116`, `:147`).
- **STILL OPEN — Run-now retry expiry:** after seven days, an unanswered ID is deleted and a new click gets a new ID. If the original ran, that retry can run it again (`apps/web/src/schedule/schedule-run-operation.ts:14`, `:26`).
- **STILL OPEN — legacy intent migration:** an old tab can write another unsent edit after `:legacy` exists; the next migration skips that value and deletes the old key. The in-memory branch-code probe lost the second edit (`apps/web/src/retry-edit/resend-unsent-store.ts:82`).
- **STILL OPEN — updater group confirmation:** the original TERM-before-EOF fake-process retry ended successfully, but the forced-KILL path still clears ownership without checking that the group is gone (`crates/server/src/scripts/script-leftover.rs:18`, `crates/server/src/process/process-leftovers.rs:149`).
- **CLOSED — updater before ownership:** the watchdog waits for the recorded group before releasing the command (`crates/server/src/agent-cli/agent-cli-run.rs:70`, `:139`).
- **CLOSED — Run-now storage, late response, and timer collision:** blocked storage refuses a run; a late response clears only its own ID; two manual runs and a timer can share a second (`apps/web/src/schedule/schedule-run-operation.ts:18`, `:55`; `crates/server/src/store/store-schema-schedule-operation.rs:23`).
- **CLOSED — resend rejection, failed second save, and unknown 500:** retries leave the other intent intact and retain the uncertain 500 result (`apps/web/src/retry-edit/resend-rewind.ts:27`, `:38`).
- **CLOSED — two tabs resolving null text:** both retain the same send ID, even after one removes the record (`apps/web/src/retry-edit/resend-unsent-store.ts:22`).
- **CLOSED for the reported PR-header race:** a later same-text save increments the revision and survives cleanup of the submitted revision (`crates/server/src/pull-request/pull-request-write-drafts.rs:90`, `crates/server/src/pull-request/pull-request-write-sent.rs:37`).
- **CLOSED for the reported cases:** one legacy plaintext edit survives; a committed Run-now claim launches after a dropped handler; and an old `{}` Run-now request asks for a reload (`apps/web/src/retry-edit/resend-unsent-store.ts:75`, `crates/server/src/store/store-handle.rs:84`, `crates/server/src/http/schedule-run-routes.rs:36`).

New round-3 P1s:

- **STILL OPEN — blocked storage permits a destructive rewind.** When the `localStorage` getter throws, `pageStorage()` substitutes memory storage; `begin()` reports the intent held and the rewind is sent. A lost response followed by reload loses the replacement text. The branch-code probe sent the rewind (`apps/web/src/retry-edit/resend-unsent.ts:6`, `apps/web/src/retry-edit/resend-rewind.ts:27`). Require durable storage before sending.
- **STILL OPEN — a post can name another editor’s revision.** A locally edited draft remains displayed while a shared query refresh supplies another tab’s newer revision; `revision()` sends that newer number, so cleanup deletes the other draft after posting the local text (`apps/web/src/pull-requests/pr-draft-state.ts:101`, `:121`, `:155`; `crates/server/src/pull-request/pull-request-write-sent.rs:37`). Bind the revision to the displayed draft.
- **STILL OPEN — draft revision reuse deletes a replacement.** Post revision 1, delete that row, then create a new draft: its revision resets to 1, and the delayed post cleanup deletes it. In-memory SQLite reproduced the deletion (`crates/server/src/store/store-schema-pr-draft-revision.rs:3`, `crates/server/src/pull-request/pull-request-write-sent.rs:37`). Use an identity that survives deletion and recreation.
- **STILL OPEN if round-2 builds used durable state — incompatible v42.** `c99dd9d4` already created schema version 42 with the old schedule uniqueness rule and no draft revision. The new build skips migration for version 42: draft reads fail with `no such column: revision`, and same-second runs still conflict (`crates/server/src/store/store-migrate.rs:55`, `crates/server/src/store/store-migrate-v22-on.rs:106`). Add a new versioned migration that preserves existing operation IDs.
- **STILL OPEN if clients upgrade from round 2 — pending records change format.** A structured resend record is migrated as literal JSON text, losing its rewind and send ID; an unanswered Run-now ID under the old key is ignored and replaced. Both failures reproduced in branch-code probes (`apps/web/src/retry-edit/resend-unsent-store.ts:75`, `apps/web/src/schedule/schedule-run-operation.ts:23`).

For a **v41-to-v42 upgrade**, the in-memory check found the same columns and indexes as fresh creation, preserved existing rows, and found no foreign-key errors. The test-only undo helper keeps only one of three same-second runs because it uses `INSERT OR IGNORE`; it cannot exercise a lossless rollback of that v42 case (`crates/server/tests/support/test-schema-undo-schedule-operation.rs:22`).

Confidence: **90%** in the source-level verdict, supported by in-memory SQL and branch-code probes plus an isolated fake-process retry.

🟡 No builds, project suites, browser races, or full server recovery checks were run.

