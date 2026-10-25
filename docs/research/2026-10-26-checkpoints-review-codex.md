**NO-GO for enabling restore or relying on the retention cap at `65cb87d`.** The merge has paths that can overwrite unrelated files, lose user edits, and leave a partially restored repository marked recovered.

Reviewed `git diff 65cb87d^1 65cb87d` against the checkpoint spec. Findings below are ranked most severe first.

1. **[P1] Restore’s temporary file can overwrite unrelated files or `.git`.**  
   [checkpoint-restore-files.rs:147](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore-files.rs:147)

   **Failure:** Restoring `foo` overwrites `foo.zenro-restore`, then renames it over `foo`. An existing user file at that sibling name is destroyed despite being unselected. If the sibling is a symlink or hard link to `.git/config` or an external file, `write` and `set_permissions` modify that destination. Restoring a symlink unconditionally removes the sibling.

   **Fix:** Create a unique temporary file exclusively, with no-follow semantics; retain its open handle and clean up only files this operation created.

2. **[P1] Parent-directory checks do not prevent writes escaping the checkout.**  
   [checkpoint-restore-files.rs:21](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore-files.rs:21), [checkpoint-restore-files.rs:138](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore-files.rs:138)

   **Failure:** `safe_target` checks parents for symlinks, then later operations reuse the pathname. Another process can replace a checked directory—or the checkout root—with a symlink between validation and deletion, creation, or rename. Mutation then reaches outside the intended repository.

   **Fix:** Open and validate the checkout root once; traverse and mutate relative to directory descriptors using no-follow operations. Canonicalizing a string alone does not close this race.

3. **[P1] Projects opened inside a repository restore into the wrong directory.**  
   [checkpoint-snapshot.rs:49](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-snapshot.rs:49), [checkpoint-restore-plan.rs:41](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore-plan.rs:41)

   **Failure:** Capture uses Git’s top-level directory, but restore uses the chat’s cwd. Opening `/repo/pkg` and changing `/repo/pkg/lib.rs` records `pkg/lib.rs`; restore targets `/repo/pkg/pkg/lib.rs`. It can overwrite an unrelated nested file while leaving the intended file unchanged. Opening arbitrary existing subdirectories is permitted.

   **Fix:** Persist and validate the capture’s repository root, with one consistent path coordinate system. Either scope snapshots to cwd or deliberately restore top-level-relative paths at the recorded top level.

4. **[P1] Restore and undo do not exclude newly starting runs or other restores.**  
   [checkpoint-restore.rs:40](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore.rs:40), [checkpoint-restore-steps.rs:75](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore-steps.rs:75), [dispatch-scheduler.rs:74](/Users/zainzafar/projects/fun/zenro/crates/server/src/dispatch/dispatch-scheduler.rs:74)

   **Failure:** Busy queries only observe one instant. Neither operation holds the scheduler’s folder guard. A run can start after the final check, and two chats sharing a folder can restore simultaneously because their mutexes differ.

   Worse, a run starting during safety capture can make the second check reject **after** inserting a durable `started` restore. Boot later applies that abandoned safety snapshot over the run’s newer edits, although the original restore was refused.

   **Fix:** Acquire an overlap-aware folder guard before checking activity; hold it through capture, mutation, rollback, and settlement. Claims, restores, undo, and existing Git actions must conflict across identical, parent, and child folders.

5. **[P1] A safety snapshot can omit the user bytes restore is about to overwrite.**  
   [checkpoint-restore.rs:43](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore.rs:43), [checkpoint-restore-steps.rs:131](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore-steps.rs:131)

   **Failure:** Restore accepts a successful but partial safety capture without checking its skips. Suppose a turn deleted `asset.bin`, and the user recreated it as a 20 MiB untracked file. Safety capture skips it; restore overwrites it; undo interprets its absence from the safety tree as “delete.” The user’s bytes are unrecoverable.

   **Fix:** Capture every selected current path exactly, independently of ordinary untracked limits. Refuse mutation unless each selected path is saved or conclusively absent.

6. **[P1] Files skipped at the target checkpoint can incorrectly become restore deletions.**  
   [checkpoint-restore-rows.rs:116](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore-rows.rs:116), [checkpoint-restore-plan.rs:86](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore-plan.rs:86)

   **Failure:** An existing untracked file exceeds 8 MiB at turn start and is skipped. The agent shrinks it; the end snapshot saves it as an addition. Restore finds no start-tree entry and offers deletion, although the file existed before the turn. Skips are returned separately and never disqualify selectable paths.

   **Fix:** Treat skipped paths and descendants of skipped directories as unavailable throughout summary and restore planning. Preserve uncertainty when either snapshot omitted a path.

7. **[P1] Failed rollback is reported and durably recorded as successful recovery.**  
   [checkpoint-restore.rs:66](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore.rs:66), [checkpoint-restore-steps.rs:103](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore-steps.rs:103)

   **Failure:** After deletes, disk-full, permission, or missing-object errors can prevent both apply and rollback. Both live and boot recovery merely log `put_back` failure, then mark the operation `recovered`. The API even says files were put back. Future boots stop retrying.

   Separately, database errors after successful apply escape through `?`, leaving changed files and a `started` row. A subsequent boot can overwrite edits made after that error.

   **Fix:** Close recovery only after successful repair. Preserve a retryable failed/unknown state otherwise. Handle final database failures under the folder guard, attempt immediate rollback, and report the actual outcome.

8. **[P1] Undo has no crash-recovery state.**  
   [checkpoint-restore-steps.rs:67](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore-steps.rs:67)

   **Failure:** Undo deletes and writes files while its row remains `done`. A crash halfway through leaves a partial checkout, but boot only repairs `started` rows.

   **Fix:** Durably transition to `undoing` before mutation. Boot must idempotently complete or repair that operation before marking it `undone`.

9. **[P1] Startup exposes the repository before interrupted restores are repaired.**  
   [server-start.rs:138](/Users/zainzafar/projects/fun/zenro/crates/server/src/server-start.rs:138)

   **Failure:** HTTP serving and worktree reconciliation start before `checkpoints.recover()`. Reconnecting clients can issue Git actions or another restore while recovery changes files. Worktree cleanup can also run concurrently.

   **Fix:** Complete checkpoint recovery before serving requests or starting mutating reconciliation and scheduling tasks.

10. **[P1] Content restore widens file permissions.**  
    [checkpoint-restore-files.rs:160](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore-files.rs:160)

    **Failure:** Every regular file becomes `0644` or `0755`. A user’s `0600` configuration file becomes readable by other local users, regardless of its prior permissions or restrictive umask. Git trees cannot preserve the original full mode, so undo repeats the damage.

    **Fix:** Preserve existing access permissions during content replacement. Record exact safety metadata for paths undo may recreate; create temporary files restrictively.

11. **[P1] Confirmation is not bound to the preview the user approved.**  
    [checkpoint-restore-guard.rs:39](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore-guard.rs:39), [checkpoint.rs:113](/Users/zainzafar/projects/fun/zenro/crates/contract/src/checkpoint.rs:113)

    **Failure:** A file previews as clean, then the user or another chat edits it before confirmation. Restore recomputes its state as `ChangedSince`, but `pick` accepts that state without showing the new warning. The request carries no expected content identity or preview token.

    **Fix:** Return and require selected-path identities or an opaque preview token. Under the mutation guard, reject drift and require a fresh preview.

12. **[P1] Inherited Git environment can redirect private-store writes into the user’s `.git`.**  
    [checkpoint-git.rs:62](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-git.rs:62)

    **Failure:** Commands override `GIT_DIR`, worktree, and index, but inherit `GIT_OBJECT_DIRECTORY`, `GIT_COMMON_DIR`, and configuration overrides. A wrapper or Git-hook launch carrying those variables can redirect object or ref writes into the checkout.

    **Fix:** Sanitize repository-local Git overrides per subprocess. Explicitly select the private object database and intended alternates; sanitize discovery commands separately.

13. **[P1] Lossy decoding can turn a saved pathname into a different file.**  
    [checkpoint-summary.rs:111](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-summary.rs:111), [checkpoint-restore-tree.rs:37](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore-tree.rs:37), [checkpoint-restore-files.rs:155](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore-files.rs:155)

    **Failure:** A tracked non-UTF-8 filename is converted to a replacement-character name. If the user later creates that genuine UTF-8 pathname, restore can address or delete it instead of the original. Symlink targets are also lossy-decoded and can silently change destination.

    **Fix:** Preserve filesystem bytes internally and use a reversible display/transport encoding. If unsupported, reject those paths as unavailable before mutation.

14. **[P1] Immediate GC can race capture and corrupt saved checkpoints.**  
    [checkpoint-prune.rs:67](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-prune.rs:67), [checkpoint-prune.rs:136](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-prune.rs:136)

    **Failure:** Prune checks activity, then locks a snapshot of existing chats. A newly created chat has no mutex in that set and can write objects during `gc --prune=now`. Those new objects were absent from the pinned root set. Existing chats can also start runs while prune holds their capture mutexes, causing checkpoint timeouts. Git explicitly documents concurrent writing as a corruption risk with [`--prune=now`](https://git-scm.com/docs/git-gc).

    **Fix:** Serialize maintenance per project store against all captures, including future chats. Acquire folder exclusion before the activity check and hold it through maintenance.

15. **[P2] Safety snapshots do not preserve original working-tree bytes.**  
    [checkpoint-snapshot.rs:77](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-snapshot.rs:77), [checkpoint-restore-files.rs:80](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore-files.rs:80)

    **Failure:** Capture applies Git normalization and configured clean filters, while restore writes raw canonical blobs without checkout conversion. CRLF files return as LF; filtered content can return in its clean representation. Undo cannot recover the original bytes because safety capture uses the same pipeline. Configured clean filters can also execute commands during automatic capture.

    **Fix:** Save selected safety files as opaque raw bytes. Define an equally explicit representation for ordinary snapshots and materialization. The existing EOL/LFS debt does not establish reversible safety.

16. **[P2] The 1 GiB setting is best-effort cleanup, not a disk cap.**  
    [checkpoint-prune.rs:41](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-prune.rs:41), [checkpoint-prune.rs:92](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-prune.rs:92), [checkpoint-store.rs:89](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-store.rs:89)

    **Failure:** New stores wait a day before cleanup. Prune stops after four drop rounds and refreshes the daily marker even when still oversized. Tracked-file churn has no admission bound. Size accounting sums file lengths rather than allocated blocks, substantially undercounting loose-object disk consumption.

    **Fix:** Apply admission/backpressure when capacity is exhausted, measure allocated storage, reclaim until within budget or no eligible roots remain, and keep failed reclamation due.

17. **[P2] Expired undo snapshots remain permanent GC roots.**  
    [checkpoint-prune-rows.rs:40](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-prune-rows.rs:40)

    **Failure:** Every `done` restore safety tree remains pinned forever. Undo expires after a later checkpoint, but retention never expires that root. Repeated restore/turn cycles retain unique data that checkpoint eviction cannot reclaim.

    **Fix:** Retain only active recovery operations and still-eligible undo snapshots. Expire old undo roots when the next turn starts.

18. **[P2] A crash during prune can leave permanent temporary refs.**  
    [checkpoint-prune-pin.rs:39](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-prune-pin.rs:39), [checkpoint-prune.rs:132](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-prune.rs:132)

    **Failure:** A crash after pinning leaves `refs/keep/0..N`. A later sweep with fewer roots only updates/deletes its smaller range; higher stale refs survive indefinitely and protect dropped objects.

    **Fix:** Reconcile the complete temporary-ref namespace under the project maintenance lock, including boot cleanup and failure paths.

19. **[P2] Untracked limits stop applying after first admission.**  
    [checkpoint-snapshot.rs:77](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-snapshot.rs:77), [checkpoint-untracked-list.rs:84](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-untracked-list.rs:84)

    **Failure:** Accepted untracked files enter the persistent private index. Later listings no longer classify them as untracked, and `add -u` saves them even after they exceed 8 MiB or become ignored. Newly tracked ignored files can conversely remain invisible because the real tracked set is never reconciled.

    **Fix:** Derive tracked/untracked membership from the checkout’s current index on every capture. Reapply admission to private-only entries while retaining stat caching for genuinely tracked files.

20. **[P2] Timed-out captures accumulate obsolete background work.**  
    [checkpoint-attempt.rs:49](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-attempt.rs:49), [checkpoint-attempt.rs:116](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-attempt.rs:116)

    **Failure:** Timeout detaches the task rather than cancelling it. Each queued task receives a fresh 30-second budget only after obtaining the chat mutex. Repeated slow turns accumulate obsolete jobs that later snapshot newer state and write discarded objects.

    **Fix:** Coalesce background warm-up per chat, include mutex waiting in an absolute deadline, discard expired jobs, and cancel obsolete end captures.

21. **[P2] Snapshot and restore memory are not bounded by the stated budgets.**  
    [checkpoint-untracked-list.rs:37](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-untracked-list.rs:37), [checkpoint-summary.rs:25](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-summary.rs:25), [checkpoint-restore-files.rs:130](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore-files.rs:130)

    **Failure:** Listing limits count paths, not bytes; long names can exceed 32 MiB before copies. Each read rescans the accumulated buffer, adding quadratic work. Summary buffers two complete outputs and parses all paths before keeping 10,000. Restore’s “streamed” blob reader actually loads each whole blob into a growable vector; `FIRST_ALLOCATION` limits only the initial allocation.

    **Fix:** Stream bounded records, enforce byte limits, retain only bounded summary detail while counting totals, and stream regular blobs directly into owned temporary files.

22. **[P2] Filesystem work blocks Tokio workers, and maintenance lacks one total deadline.**  
    [checkpoint-prune.rs:95](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-prune.rs:95), [checkpoint-prune-pin.rs:14](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-prune-pin.rs:14), [checkpoint-restore-files.rs:160](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore-files.rs:160)

    **Failure:** Recursive store sizing and restore filesystem operations run synchronously inside async tasks. Large loose-object stores or slow mounts stall unrelated requests. Each index also gets a fresh 600-second maintenance budget, so total lock holding can be much longer.

    **Fix:** Move blocking filesystem operations to bounded blocking workers and carry one absolute deadline through the complete maintenance operation. Git subprocesses themselves correctly use `tokio::process`; I found no Git work inside `store.write`.

23. **[P2] Skip metadata grows forever outside the store cap.**  
    [checkpoint-rows.rs:90](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-rows.rs:90), [checkpoint-prune-rows.rs:15](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-prune-rows.rs:15)

    **Failure:** Each turn can retain 400 skip-path rows. Dropping turns only clears their tree IDs; skip rows remain indefinitely in SQLite, outside the Git-store cap. The per-snapshot 200-path limit does not bound lifetime storage.

    **Fix:** Delete skip details transactionally when their checkpoints are dropped, retaining aggregate status/counts.

24. **[P2] Borrowed-index initialization can silently omit files or fail permanently.**  
    [checkpoint-snapshot.rs:117](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-snapshot.rs:117), [checkpoint-snapshot.rs:155](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-snapshot.rs:155)

    **Failure:** Copied `assume-unchanged` and manual `skip-worktree` flags can hide agent edits while checkpoints report ready. The copy also lacks explicit protection for Git’s racy timestamp semantics. Split-index fallback calls `read-tree HEAD` in the private store, whose symbolic HEAD has no corresponding branch ref, so reseeding fails repeatedly.

    **Fix:** Normalize private-index flags while preserving legitimate sparse-checkout behavior and safe timestamps. Seed fallback from the captured `at.head` object ID, not private `HEAD`.

25. **[P2] Failed crash-turn summarization becomes “ready, zero changes.”**  
    [checkpoint-attempt.rs:94](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-attempt.rs:94)

    **Failure:** `summary.ok()` discards summarization errors for stand-in end checkpoints. `build` receives a successful tree and records ready with zero files. Restore accepts that end checkpoint and silently omits everything the crashed turn changed.

    **Fix:** Record an unusable error/missing end when summarization fails and make range restore refuse it.

26. **[P2] Concurrent first captures race on shared setup temporary files.**  
    [checkpoint-store.rs:78](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-store.rs:78)

    **Failure:** Different chat mutexes permit simultaneous project preparation. Both writers use the same `config.part`, `alternates.part`, and exclude temporary paths. One rename removes the other writer’s source, causing spurious checkpoint failures.

    **Fix:** Serialize project preparation or use uniquely owned temporary files.

27. **[P2] The two-second limit and S19 latency measurement exclude database waiting.**  
    [checkpoint-service.rs:60](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-service.rs:60), [checkpoint-service.rs:118](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-service.rs:118)

    **Failure:** Project lookup and checkpoint persistence sit outside the timed capture attempt. Writer contention can delay dispatch past two seconds. The benchmark log is emitted before checkpoint/event persistence, although the report describes timing through row creation.

    **Fix:** Measure actual claim-to-adapter-start and end-to-journal latency. Apply the intended deadline to the complete hook and define truthful behavior when persistence cannot finish within it.

28. **[P2] System-crash durability is weaker than the durable restore row implies.**  
    [checkpoint-store.rs:7](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-store.rs:7), [checkpoint-restore-files.rs:160](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore-files.rs:160)

    **Failure:** Safety objects, restored files, and parent-directory renames are not explicitly synced before SQLite records durable progress/completion. A system crash can preserve the operation row while losing the safety data or file replacement. The existing process-kill test does not prove this guarantee. Git documents that unsynced components can be lost during an [unclean system shutdown](https://git-scm.com/docs/git-config#Documentation/git-config.txt-corefsync).

    **Fix:** Establish explicit ordering for durable safety objects, operation rows, file contents, directory entries, and completion. This is a remaining risk even though the spec deliberately deferred fsync work.

29. **[P2] Restore request IDs are not validated or replayed atomically.**  
    [checkpoint-restore.rs:28](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore.rs:28)

    **Failure:** Concurrent retries can both miss the lookup; one later fails the primary-key insert instead of replaying. Reusing an existing ID with another chat, run, or path set returns the previous result without validating the operation’s identity.

    **Fix:** Claim/recheck the ID under serialization and bind it to a fingerprint of chat, run, and selected paths. Replay identical requests; reject conflicting bodies.

30. **[P2] Pre-agent terminal outcomes receive neither checkpoint.**  
    [dispatch-run.rs:57](/Users/zainzafar/projects/fun/zenro/crates/server/src/dispatch/dispatch-run.rs:57), [checkpoint-service.rs:99](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-service.rs:99)

    **Failure:** Immediate interruption, compact rejection, or input preparation failure finishes before `capture_start`. `capture_end` then returns because no live capture exists. These failed/stopped outcomes miss B1.

    **Fix:** Establish checkpoint state before those terminal branches, or explicitly record an unchanged terminal pair when no agent ran.

31. **[P2] The “no writes to `.git`” gate misses alternate-object metadata writes.**  
    [checkpoint-snapshot.rs:98](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-snapshot.rs:98), [test-checkpoint-read.rs:97](/Users/zainzafar/projects/fun/zenro/crates/server/tests/support/test-checkpoint-read.rs:97)

    **Failure:** Git can freshen reused loose alternate objects’ mtimes. Existing tests hash names/content, and S19 compares sizes/counts, so both pass despite those writes. This limitation is already acknowledged in the debt register and Zeron’s implementation comments.

    **Fix:** Either enforce read-only access to checkout objects during capture or explicitly revise the guarantee. Include metadata in verification of a literal no-write requirement.

32. **[P2, spec-level gap] Whole-folder snapshots cannot identify which edits belonged to the agent.**  
    [checkpoint-summary.rs:25](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-summary.rs:25), [checkpoint-restore-plan.rs:122](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore-plan.rs:122)

    **Failure:** A user creates an unrelated file during an agent turn. The whole-tree diff attributes it to that turn; later preview marks it clean because it matches the end snapshot and offers deletion. The after-turn drift check cannot distinguish edits made during the turn.

    **Fix:** Treat provenance as unknown in shared folders and require explicit acknowledgement, restrict destructive restore to isolated worktrees, or obtain reliable agent-touch evidence. This follows the current snapshot-based spec but weakens its user-edit protection.

33. **[P3] Required checkpoint and recovery feedback is missing.**  
    [transcript-fold.ts:166](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/transcript-fold.ts:166), [checkpoint-restore-steps.rs:116](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore-steps.rs:116), [checkpoint-restore-guard.rs:71](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-restore-guard.rs:71)

    **Failure:** The UI discards checkpoint events instead of showing B15’s saved/missing marker. Recovery changes row state without journaling the promised interruption notice. Busy refusal returns no conflicting chat identity, contrary to B10.

    **Fix:** Persist/render checkpoint status, journal recovery outcomes, and return the conflicting chat’s ID/title.

The reference comparison supports several of these findings:

- **T3** restores whole checkouts, cleans untracked files, and resets index state—behavior Zenro correctly attempts to avoid. Its [restore isolation checks](/Users/zainzafar/explore/t3code/apps/server/src/orchestration-v2/CheckpointRestoreSafety.ts:32), [borrowed-index handling](/Users/zainzafar/explore/t3code/apps/server/src/vcs/GitVcsDriver.ts:875), and [durable-write configuration](/Users/zainzafar/explore/t3code/apps/server/src/vcs/GitVcsDriver.ts:800) expose protections missing here.
- **Zeron** explicitly sets the [private object directory](/Users/zainzafar/explore/comet/crates/engine/src/diff_sync/turn_snapshot.rs:166), bounds listing output by [bytes](/Users/zainzafar/explore/comet/crates/engine/src/diff_sync/turn_snapshot.rs:51), and carries [skipped paths across both snapshots](/Users/zainzafar/explore/comet/crates/engine/src/diff_sync/turn_snapshot.rs:293). Its restart-limited snapshot lifetime is not a model for Zenro’s durable restore.
- I found no basis to claim that ordinary `git gc` necessarily copies all alternate objects into the private store.

**Verification:** `git diff --check` passed. In-memory execution of the production retention SQL confirmed retained skip rows for dropped turns and an expired safety tree remaining pinned. Builds, integration tests, crash injections, and performance runs were **not run** in this read-only workspace. Existing tests cover ordinary selective restore, sequential undo/replay, an already-active run, and one interrupted initial restore; they do not prove the failure cases above. No files or reference repositories were changed.

**Confidence: 95% in the source-level review. No fixes were implemented or validated.**

🟢 Review complete; deployment remains NO-GO.
