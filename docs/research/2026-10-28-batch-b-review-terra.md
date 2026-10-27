NEEDS FIX

Reviewed `origin/fix/batch-b-server` at `221bebb695457216df1fc3ffb5536aa537803e38` against merge base `f707ba392dce82bdb1f3d03dba2e84d07b650a9a`. All file and line references below are to the branch head. **Confidence: 90%** in the findings: the execution paths were traced and the database predicates were probed in memory; the application and adapters were not run.

**Older P1 dispositions**

1. **STILL OPEN — unknown steer can execute after “Cancel” or “Mark done.”** `crates/server/src/queue/queue-ready.rs:13`, `crates/server/src/command/command-resolve.rs:63`, `crates/adapter-opencode/src/steer-retract.rs:71`.

   The new predicate blocks queued dispatch while the steer row is `dispatch_unknown`. But resolving it only changes that row’s status and wakes the scheduler; it neither confirms removal of the native inbox item nor retires the session. If OpenCode retained the steer after a failed retraction, clicking **Cancel** can unblock a later message that resumes the same session and executes the supposedly cancelled steer. “Send again” can also produce a second copy.

   **Fix:** Keep the native-session fence until retraction is confirmed, or retire that session before dispatch resumes.

2. **STILL OPEN — committed denials can still be lost.** `crates/server/src/dispatch/active-run-delivery.rs:39`, `:53`, `:71`; `crates/server/src/command/command-decline.rs:38`.

   With a full decision channel and a slow adapter, the five-second send timeout drops the remaining committed denials and terminates the delivery task. For example, OpenCode can spend up to 30 seconds answering one permission while further denials fill its 16-slot channel; a later denial times out even though SQLite already marks it denied. The steer is held, but the native agent can remain blocked and a replay does not restore the lost denial. Successful channel enqueue also acknowledges only handoff to a buffer, not native settlement.

   A separate ordering race remains: an ordinary approval decision commits in `crates/server/src/approval/approval-decide.rs:35` and is delivered after the writer returns, so a subsequent steer can be enqueued first.

   **Fix:** Preserve undelivered decisions durably and serialize all relevant decisions and steers in commit order, with an explicit settlement outcome.

3. **STILL OPEN — the Send-now conflict is detected, but the losing edit can still disappear.** `crates/server/src/queue/queue-steer.rs:67`, `crates/server/src/queue/queue-edit.rs:62`, `apps/web/src/queue/queued-message.tsx:32`, `apps/web/src/transcript/user-message.tsx:131`.

   The server now returns 409 for a different body on the same promoted row and run. However, if tab A promotes while tab B has a different unsaved edit, A’s `command.promoted` event changes the row from `queued`, unmounting B’s component and its local draft. This can happen before B receives the 409; the error and edit then have nowhere to appear. That is the data-loss scenario in the original finding.

   **Fix:** Retain the submitted draft outside the row until its matching success or conflict has been handled.

4. **CLOSED — overlapping recorded shared processes no longer overwrite each other.** `crates/server/src/store/store-schema-shared-owner.rs:3`, `crates/server/src/process/process-shared.rs:13`, `crates/server/src/process/process-leftovers.rs:57`.

   If old server A and replacement B are both recorded before a crash, their distinct `(process_group, start_marker)` keys retain both rows, and boot cleanup enumerates both. An in-memory SQLite check confirmed the composite key and two rows for the same harness.

   The separate previously reported **spawn-to-registration** gap remains: registration is still an unacknowledged note at `crates/server/src/notes/notes-listen.rs:54`. It is not fixed by the table change.

5. **STILL OPEN — scratch avoids durable object accumulation but does not bound scratch storage or lifetime.** `crates/server/src/checkpoint/checkpoint-scratch.rs:10`, `:38`, `:103`; `crates/server/src/checkpoint/checkpoint-prune.rs:23`, `:40`; `crates/server/src/checkpoint/checkpoint-snapshot.rs:123`.

   Live captures now write outside the durable object directory and keep at most eight generations **per chat**. But there is no byte admission limit, the newest two survive age-based trimming on subsequent reads, and there is no timer that expires idle snapshots. For example, eight distinct live versions of a 200 MiB tracked, poorly compressible file can retain roughly 1.6 GiB in one chat; other chats add more. The 1 GiB project cap is checked only by later scheduled pruning, which may not run after the last read. The original disk-exhaustion risk therefore remains, although repeated reads no longer grow the durable store without limit.

   **Fix:** Enforce a project-level scratch byte budget and actual expiry, while retaining snapshots needed by in-flight readers.

6. **STILL OPEN — Git search’s file-size bound can be bypassed.** `crates/server/src/project-search/project-search-bounds.rs:47`, `crates/server/src/project-search/project-search-index-list.rs:125`, `crates/server/src/project-search/project-search-run.rs:117`.

   `--threads=2` fixes the worker-count part. The size check, however, runs before Git opens the file and fails open on metadata errors. A file that grows from below 4 MiB to a very large file after the check is still loaded whole by Git. A Unix filename containing non-UTF-8 bytes is omitted from the candidate list altogether, so it is also not excluded from Git’s search.

   **Fix:** Enforce the limit at the actual file read, or fail closed for files that cannot be safely enumerated and bounded.

**New bugs**

1. **P2 — A previously promoted command can falsely fence an ordinary unknown run.** `crates/server/src/run/run-steer.rs:25`, `crates/server/src/queue/queue-claim.rs:105`, `crates/server/src/queue/queue-ready.rs:13`.

   Promote queued message Q as a steer; if it is missed, requeue it. Its old `steer_run_id` is not cleared. When Q subsequently runs as its own turn and that run becomes unknown, the new predicate mistakes Q for an unknown steer. Even after the user explicitly resumes the queue, later work remains blocked until Q itself is resolved. An in-memory SQL probe reproduced this result.

   **Fix:** Distinguish an unknown steer with no independent run from an unknown command that has since been claimed as its own run; clear stale ownership where appropriate.

2. **P2 — A ninth live snapshot can delete one still being read.** `crates/server/src/checkpoint/checkpoint-scratch.rs:91`, `:103`; `crates/server/src/checkpoint/checkpoint-turn-diff.rs:57`, `:137`; `crates/server/src/checkpoint/checkpoint-turn-patch.rs:137`.

   The per-chat lock covers capture, but not the subsequent diff or patch read. Both readers and new captures hold only the project’s shared read lock. Nine rapid captures can therefore make an older generation rank beyond eight and delete it even if a Git diff or patch is still reading its objects; the reader can fail partway through. The 60-second grace does not apply to the hard-cap branch.

   **Fix:** Pin generations while any list or patch uses them, and evict only unpinned generations.

3. **P2 — Cancelled search pre-scans can continue beyond the concurrency limit.** `crates/server/src/project-search/project-search-bounds.rs:41`, `:49`, `:75`; `crates/server/src/project-search/project-search-run.rs:55`.

   The timeout or a dropped request releases the search semaphore, but dropping a `spawn_blocking` handle does not stop its filesystem walk or metadata checks. On a slow filesystem, repeatedly cancelled fallback searches can leave many scans running while admitting replacements, exhausting blocking threads or I/O capacity.

   **Fix:** Make the scans cooperatively cancellable and retain bounded admission until their blocking work has actually stopped.

4. **P2 — A scoped fallback search can be rejected because of unrelated files.** `crates/server/src/project-search/project-search-bounds.rs:21`, `:61`; `crates/server/src/project-search/project-search-args.rs:41`.

   The pre-scan examines the entire root before applying the requested `in:` scope. During fallback, a search limited to a small `src` folder fails with “too many large files” if more than 1,000 oversized files exist elsewhere in the project—even though Git would not search those files.

   **Fix:** Apply the requested scope before counting and bounding candidates.

5. **P2 — The new fence scans command history once per queued row.** `crates/server/src/queue/queue-ready.rs:13`, `:23`; `crates/server/src/store/store-schema.rs:80`.

   There is no applicable index for the correlated `dispatch_unknown` lookup. In a representative in-memory SQLite probe with 100,000 completed commands and 200 queued conversations, the ready query changed from about **0.1 ms to 510 ms**; the query plan showed a full scan of `command_states` for each queued row. Larger histories or queues can delay dispatch and, through the claim path, hold the writer.

   **Fix:** Add an index suited to the unknown-command lookup and verify the query plan on realistic history sizes.

The two edits in `crates/server/tests/steer-unknown-delivery.rs:53` and `:102` are **legitimate behavior changes**: the old expectation that later work runs before resolving the unknown steer conflicts with the intended fence. The second test now checks that later work remains queued. Neither test proves native-session cleanup after resolution, because the fake adapter does not retain a stranded OpenCode inbox item.

The v43 migration and fresh-create path both apply the same composite-key DDL; the in-memory check preserved old rows. The undo helper at `crates/server/tests/support/test-schema-undo-shared-owner.rs:12` correctly constructs the old one-row-per-harness shape for the single-row migration test, but necessarily discards all but one row if given overlapping rows for one harness. It is a test fixture helper, not a lossless rollback.

Read-only checks included source tracing, in-memory SQLite probes, and `git diff --check`; the checkout stayed clean. No builds, Rust or browser suites, live-provider tests, or real process-crash reproductions were run.

🟡 Merge remains blocked on the findings above.

