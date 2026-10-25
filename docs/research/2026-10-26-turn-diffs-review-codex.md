**NO-GO for `407fa5d`.** Reviewed `git diff 407fa5d^1 407fa5d` against the turn-diffs spec. The reference checkouts match its pins: T3 `e9d61252`, Zeron `4443e6b`. No files were changed.

1. **[P1] “So far” reads accumulate objects in the durable checkpoint store.**  
   [checkpoint-turn-diff.rs:133](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-turn-diff.rs:133)

   **Failure:** Every `to=now` request calls full snapshot capture, writing blobs, trees and the persistent index. These intermediate snapshots have no request-lifetime cleanup or storage admission check. Changing files between repeated requests grows the store; pruning runs through `run_settled`, at most daily, and skips active folders. Reads after the last run can accumulate objects without another pruning trigger.

   **Fix:** Give live reads a bounded scratch-object lifetime, separate from durable checkpoints. Zeron’s [snapshot-store destructor](/Users/zainzafar/explore/comet/crates/engine/src/diff_sync/turn_snapshot.rs:172) provides the relevant cleanup pattern.

2. **[P2] Repeated live captures bypass the untracked-file admission caps.**  
   [checkpoint-turn-diff.rs:133](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-turn-diff.rs:133), [checkpoint-snapshot.rs:95](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-snapshot.rs:95)

   **Failure:** An accepted untracked file enters the private index. Subsequent captures treat it as tracked through `git add -u`, so it disappears from untracked admission checks. Accepting successive batches can exceed 10,000 files or 256 MiB; an initially small file can grow beyond 8 MiB without being skipped. The new repeated-read path inherits this checkpoint defect.

   **Fix:** Classify untracked paths against the checkout’s actual tracked set and apply admission limits to the complete untracked snapshot, including previously admitted paths.

3. **[P2] Filename normalization can attach patches to the wrong file.**  
   [git-diff-section.rs:43](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-diff-section.rs:43), [git-diff-section.rs:55](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-diff-section.rs:55)

   **Failure:** Rename `old` to `"report "` while modifying `"report"`. `trim_end()` removes the rename target’s trailing space. Section merging and the path join then combine or assign its hunks to `report`; the actual renamed path loses its patch. Separately, [lossy filename decoding](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-diff-header.rs:71) aliases distinct non-UTF-8 Unix names.

   **Fix:** Remove only the record terminator, preserve filename bytes through matching, and explicitly reject unsupported names instead of normalizing them into another path. Add real-git attribution tests for both cases.

4. **[P2] Automatic “So far” refresh is unreachable.**  
   [session-host.tsx:73](/Users/zainzafar/projects/fun/zenro/apps/web/src/app/session-host.tsx:73), [sync-session.ts:73](/Users/zainzafar/projects/fun/zenro/apps/web/src/sync/sync-session.ts:73)

   **Failure:** The refresher is attached to `onConversationsChanged`, but `run.tool_result` belongs to `DELTA_TYPES`, which that callback excludes. A probe through `createSyncSession` emitted a tool result and produced **zero refreshes**. The throttle tests bypass this wiring.

   **Fix:** Add a dedicated tool-result notification before the delta filter. Preserve the general conversation filter and two-second throttle. Also filter for successful file-changing tools: the refresher currently accepts every tool result, including reads and failures, so simply exposing all results would cause unnecessary full captures.

5. **[P2] Patch limits do not bound memory while reading.**  
   [git-diff-stream.rs:93](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-diff-stream.rs:93), [checkpoint-turn-diff.rs:69](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-turn-diff.rs:69)

   **Failure:** The new route reuses a reader that allocates an entire newline-free line before checking the per-file limit. It also retains up to 500 near-256-KiB sections—about **125 MiB**—before applying the 2-MiB total budget. Metadata subprocess output is collected in full too. Large tracked generated files or concurrent opens can exhaust a small server.

   **Fix:** Read bounded chunks, discard oversized content incrementally, and apply the shared retention budget during collection. Bound metadata output independently.

6. **[P2] UTF-8 replacement can bypass the actual text-byte caps.**  
   [git-diff-section.rs:88](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-diff-section.rs:88), [git-diff-parse.rs:85](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-diff-parse.rs:85)

   **Failure:** Budget accounting uses raw git-output bytes, while `String::from_utf8_lossy` can expand invalid UTF-8 bytes into three-byte replacement characters. A Git text patch can therefore exceed the promised 256-KiB per-file and 2-MiB total retained-text limits while passing budget settlement.

   **Fix:** Enforce limits against the decoded text’s UTF-8 byte length, ideally with bounded incremental decoding.

7. **[P2] The first response violates the 64-KiB list requirement.**  
   [checkpoint-turn-diff.rs:62](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-turn-diff.rs:62), [turn-diff-routes.rs:65](/Users/zainzafar/projects/fun/zenro/crates/server/src/http/turn-diff-routes.rs:65)

   **Failure:** Every response generates and includes all retained patches before returning the file list. A schema-valid 500-file example, within both patch caps, serialized to **2,109,435 bytes**. Collapsing files in React does not reduce that transfer. There is no patch-on-demand operation.

   **Fix:** Return a byte-bounded file index first, then load patches on demand under the existing patch limits. Long filenames also require a metadata byte budget or pagination.

8. **[P2] User git formatting settings can break both diff scopes.**  
   [checkpoint-turn-diff.rs:157](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-turn-diff.rs:157), [git-diff-header.rs:9](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-diff-header.rs:9)

   **Failure:** The parser requires `a/` and `b/`, but patch commands do not force those prefixes. With `diff.noprefix=true`, git emits prefix-free headers and the new parser rejects ordinary files. A read-only git probe confirmed that output.

   **Fix:** Pin `--src-prefix=a/` and `--dst-prefix=b/` in both patch commands. Disable text conversion explicitly too, as T3’s [checkpoint diff command does](/Users/zainzafar/explore/t3code/apps/server/src/vcs/GitVcsDriver.ts:1284).

9. **[P2] Retention can remove trees during a diff read.**  
   [checkpoint-turn-diff.rs:53](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-turn-diff.rs:53)

   **Failure:** Saved tree IDs are loaded without retaining or pinning them for the subsequent git operations. Concurrent retention can drop those checkpoint rows and run `gc --prune=now` while the request still uses their IDs. The result becomes a git failure rather than a stable diff or an honest “No longer kept” response. The live-read lock ends before patch generation as well.

   **Fix:** Coordinate with pruning and pin the requested trees for the complete read lifetime.

10. **[P2] Addition/deletion totals silently stop at 10,000 changed files.**  
    [checkpoint-turn-diff.rs:66](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-turn-diff.rs:66)

    **Failure:** Totals are summed from `summary.changes`, which [stops at `MAX_SUMMARY_FILES`](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-summary.rs:94). A formatter changing 15,000 tracked files reports all 15,000 files but counts lines from only the first 10,000. This contradicts the reply’s claim that totals cover every changed file.

    **Fix:** Aggregate full totals before truncating retained per-file details, then carry those totals through checkpoint summaries and replies.

11. **[P2] Skipped-file totals are reconstructed from incomplete samples.**  
    [checkpoint-turn-span.rs:134](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-turn-span.rs:134), [checkpoint-turn-diff.rs:152](/Users/zainzafar/projects/fun/zenro/crates/server/src/checkpoint/checkpoint-turn-diff.rs:152)

    **Failure:** `COUNT(DISTINCT path)` counts `checkpoint_skips`, although capture retains only 200 sample paths. An endpoint that skipped 300 loose files can report 200. For “now”, taking `max(start_count, current_count)` also undercounts disjoint sets: two listed paths can accompany a total of one.

    **Fix:** Preserve totals separately from sampled paths. Compute the union when known; otherwise expose an explicitly incomplete or lower-bound count.

12. **[P2] Skipped-only turns falsely report that nothing changed.**  
    [turn-diff-body.tsx:76](/Users/zainzafar/projects/fun/zenro/apps/web/src/git/turn-diff-body.tsx:76), [turn-diff-text.ts:81](/Users/zainzafar/projects/fun/zenro/apps/web/src/git/turn-diff-text.ts:81)

    **Failure:** Create only an oversized untracked file during a turn. The saved trees match, but a path was skipped. The transcript suppresses the row because `files === 0`; opening the scope says “No changes” and “Nothing in the folder changed”. B5 explicitly forbids treating skipped content as unchanged.

    **Fix:** Show a partial/unknown result whenever skipped content exists, including a transcript warning row.

13. **[P2] Valid ranges are disabled when the first turn’s own end is missing.**  
    [turn-scope-body.tsx:20](/Users/zainzafar/projects/fun/zenro/apps/web/src/git/turn-scope-body.tsx:20)

    **Failure:** Turn 3 has a valid start but a failed end capture; turn 5 has a valid end. The server can compare start-of-3 with end-of-5, but the UI evaluates turn 3’s whole-turn availability and disables the range query.

    **Fix:** Apply that shortcut only to `until.kind === "end"`. For ranges, validate the actual endpoints through the server or expose endpoint-specific availability.

14. **[P2] S22 tests different behavior and weaker gates than the acceptance criteria.**  
    [scenario-turn-diffs.ts:88](/Users/zainzafar/projects/fun/zenro/tools/bench/src/scenario-turn-diffs.ts:88), [bench-gates-turn-diffs.ts:7](/Users/zainzafar/projects/fun/zenro/tools/bench/src/bench-gates-turn-diffs.ts:7)

    **Failure:** The benchmark reads `to=now` after completed turns, uses 200 files for the 500-file response requirement, and allows 150 ms where the file-list target is 100 ms. It has no first-patch paint or production refresh-frequency gate. The committed run uses 12 turns, and its [200-file result already fails at 172.8 ms](/Users/zainzafar/projects/fun/zenro/docs/perf/2026-10-26-turn-diffs.md:15).

    **Fix:** Exercise saved end-to-end diffs, the 1,000-turn list, realistic 500-file responses, browser paint, and file-edit events during a running turn. Restore the specified thresholds and run S1–S8 regression gates.

15. **[P3 — spec Should] Per-file restore is absent.**  
    [diff-files.tsx:41](/Users/zainzafar/projects/fun/zenro/apps/web/src/git/diff-files.tsx:41)

    **Failure:** File rows receive only the file and expansion controls. A user cannot select “Restore to before this turn”, as B8 specifies.

    **Fix:** Pass the turn/checkpoint context and connect a one-file restore through the existing preview and confirmation flow.

16. **[P3 — spec Should] Diff-line comments are absent.**  
    [diff-files.tsx:41](/Users/zainzafar/projects/fun/zenro/apps/web/src/git/diff-files.tsx:41), [diff-file-view.tsx:29](/Users/zainzafar/projects/fun/zenro/apps/web/src/git/diff-file-view.tsx:29)

    **Failure:** Patch rows expose line navigation but no comment action or composer-tray integration. B10 is unimplemented.

    **Fix:** Carry the turn, file and line reference into a composer comment action.

The **500-file returned-array cap is enforced**. I found **no synchronous git wait introduced in the production path**; git children use Tokio. The asynchronous resource risks are buffering, parsing and snapshot ownership. There is currently no automatic per-tool refetch storm because the refresh wiring is unreachable; fixing that wiring must preserve throttling and mutation filtering.

**Verification:** 19 focused web tests passed. Production sync/refresher probes, serialization and git-formatting probes were run. Rust checks/builds, browser gates, S22 and S1–S8 regression runs were not run in this read-only sandbox.

**Confidence: 90%** in these findings; the main uncertainty is runtime confirmation of the Rust concurrency and resource-limit cases.

