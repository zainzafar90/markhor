**NO-GO.** Reviewed merge `447b52b` against its first parent and current `main`, `1405b03`. The feature code remains unchanged. Checkout preserved.

1. **P1 — Script completion does not guarantee process-group cleanup.** [script-process.rs:103](crates/server/src/scripts/script-process.rs:103), [script-process.rs:118](crates/server/src/scripts/script-process.rs:118)  
   Stop/timeout escalates to SIGKILL only if the shell survives TERM. If the shell exits but a descendant ignores TERM, that descendant survives. Normal completion sends TERM without any escalation. The run then becomes terminal and loses its process ownership record. Isolated shell probes reproduced both cases. **Fix:** supervise the whole group through a bounded TERM grace and KILL cleanup; do not equate leader exit with group exit.

2. **P1 — A committed run can remain “running” without ever launching.** [script-start.rs:123](crates/server/src/scripts/script-start.rs:123), [conversation-project.rs:121](crates/server/src/conversation/conversation-project.rs:121)  
   Both manual execution and automatic setup launch only after awaiting `Store::write`. Its blocking transaction can commit after the caller disappears or the store’s ten-second timeout expires. The launch continuation then never executes. Replaying the ID only returns the stranded row; Stop has no live runner to signal. **Fix:** perform the launch handoff through the existing cancellation-independent `Store::write_then` mechanism, preserving exactly-once admission.

3. **P1 — Graceful shutdown does not wait for script cleanup.** [script-runner.rs:45](crates/server/src/scripts/script-runner.rs:45), [server-running.rs:26](crates/server/src/server-running.rs:26)  
   Script tasks are detached. Shutdown waits for agent runs and warm agents, but scripts have no drain/join path. With no other work keeping shutdown alive, the runtime can disappear before scripts finish their three-second termination grace. `kill_on_drop` covers the shell, leaving descendants outside that guarantee. **Fix:** retain script task ownership and await bounded group cleanup before shutdown returns.

4. **P1 — Boot recovery discards unresolved script-process ownership.** [script-run-row.rs:81](crates/server/src/scripts/script-run-row.rs:81), [process-leftovers.rs:118](crates/server/src/process/process-leftovers.rs:118)  
   Cleanup can report an orphaned group or an error, yet boot subsequently marks every running script unknown and clears its PGID/start marker. Later boots cannot find or retry that cleanup. A crash before `remember_group` persists ownership has an additional unrecorded-process window. **Fix:** retain unresolved cleanup records independently of execution status, and provide parent-death supervision for descendants whose leader disappears. Preserve PID-reuse protection.

5. **P1 — The file-listing limits do not bound enumeration memory or work.** [folder-files-list.rs:26](crates/server/src/files/folder-files-list.rs:26), [folder-files-walk.rs:33](crates/server/src/files/folder-files-walk.rs:33)  
   Git output is collected completely, decoded, split into allocated strings, sorted and deduplicated before truncation to 25,000 files. A sufficiently large repository can exhaust memory before the cap applies. The fallback similarly collects whole directories and can queue arbitrarily many directories without approaching its file cap. **Fix:** enforce byte, entry and directory budgets during enumeration; bound the walk’s duration/cancellation and terminate/reap Git when its budget is reached.

6. **P1 — ⌘K scripts/files and the viewer target the primary server instead of the selected chat’s server.** [palette-host.tsx:18](apps/web/src/shell/palette-host.tsx:18), [app-dialogs.tsx:67](apps/web/src/shell/app-dialogs.tsx:67)  
   These components sit outside `MainContent`’s environment-specific provider and consume the primary session. Selecting a paired-server chat sends script/file requests to the wrong backend. Usually that produces 404s; duplicated IDs across restored environments can target the wrong chat. **Fix:** carry `envKey` through palette actions and file dialogs, then resolve the owning session before fetching or executing.

7. **P2 — Running setup/scripts do not protect a worktree from removal.** [worktree-remove.rs:101](crates/server/src/worktree/worktree-remove.rs:101)  
   Removal checks active agent commands only. A clean worktree can therefore be removed while setup or a dev script still uses it, leaving a live process with a deleted working directory and potentially deleting its ignored build/dependency files. **Fix:** include running scripts in the removal guard and coordinate script admission with removal.

8. **P2 — Every polling request performs a quadratic history query.** [script-store.rs:111](crates/server/src/scripts/script-store.rs:111)  
   The correlated `MAX(rowid)` subquery runs against each historical row. Using the exact SQL and v17 indexes in an in-memory SQLite probe, 100 runs required approximately 51,000 VM steps; 3,000 required 45 million. Timings rose from about 0.4 ms to 240 ms while returning one result. **Fix:** compute the latest row IDs once with grouping, then join to retrieve those rows.

9. **P2 — Script history and obsolete output grow indefinitely.** [script-store.rs:63](crates/server/src/scripts/script-store.rs:63), [script-store.rs:105](crates/server/src/scripts/script-store.rs:105)  
   Every execution permanently retains its command and output, although the API exposes only the newest execution per name. Ten thousand ASCII output tails alone retain roughly 312 MiB. Renaming scripts also grows the returned “latest” list beyond the current 20-script configuration cap. **Fix:** define retention for heavy historical payloads and bound returned history, while retaining compact replay records so pruning cannot permit duplicate execution.

10. **P2 — One live script causes repeated transfer of every completed script’s full output.** [script-queries.ts:43](apps/web/src/scripts/script-queries.ts:43), [script-routes.rs:97](crates/server/src/http/script-routes.rs:97)  
    A quiet, long-running dev script keeps the complete run-list response polling each second. Twenty populated tails contribute roughly 640 KiB of output per response before JSON overhead, even when nothing changed or outputs are folded. **Fix:** poll lightweight version/status metadata and fetch changed or opened output separately, or publish scoped script updates.

11. **P2 — Database persistence can suspend timeout and Stop supervision.** [script-runner.rs:109](crates/server/src/scripts/script-runner.rs:109), [script-runner.rs:140](crates/server/src/scripts/script-runner.rs:140)  
    The timeout starts after process-marker persistence. Later, awaiting an output save inside the select branch prevents the loop from observing timeout, Stop or shutdown until that write returns. A stalled store can extend a short configured timeout by many seconds. **Fix:** establish an absolute deadline at launch and keep coalesced, bounded persistence work outside the supervision loop.

12. **P2 — A permitted file preview can create over a million React fragments.** [file-viewer-dialog.tsx:35](apps/web/src/files/file-viewer-dialog.tsx:35)  
    The viewer renders every line through `CodeLines`, bypassing the existing collapsed-code behavior. A valid 1 MiB newline-only file produced **1,048,577 lines/fragments** in a focused probe. The byte limit therefore permits substantial browser heap and rendering work. **Fix:** virtualize/cap rendered lines and tokens; render large plain previews as a single text node where practical.

13. **P2 — Partial listings produce false exhaustive-search results.** [folder-files-list.rs:38](crates/server/src/files/folder-files-list.rs:38), [file-note.ts:22](apps/web/src/files/file-note.ts:22)  
    Search only examines the retained first 25,000 paths, so a precise query cannot find files beyond that prefix. When it finds nothing, the UI says “No matching files” before considering `truncated`. The fallback also drops directories at its depth limit without marking the listing truncated. **Fix:** search the complete server-side index with a result limit, or support continuation; always describe incomplete searches accurately.

14. **P2 — Concurrent cache misses duplicate expensive scans.** [folder-files-cache.rs:21](crates/server/src/files/folder-files-cache.rs:21)  
    Freshness lookup and insertion surround an unlocked asynchronous scan. Two browsers opening the same cold/expired folder each start their own Git process or walk. The 32-folder cache cap does not bound in-flight scans. **Fix:** share one in-flight listing per root and bound concurrent scans across roots.

15. **P2 — Removing or renaming a running script hides its Stop control.** [scripts-card.tsx:68](apps/web/src/scripts/scripts-card.tsx:68)  
    Rows come exclusively from the current configuration. Editing that configuration can hide a still-running process, while the cached run continues keeping one-second polling active. The process can remain alive for its configured timeout, up to 24 hours. **Fix:** also render active runs whose definitions were removed, or reject removal until they stop.

16. **P2 — Another device’s script start can remain invisible indefinitely.** [script-queries.ts:48](apps/web/src/scripts/script-queries.ts:48), [script-store.rs:63](crates/server/src/scripts/script-store.rs:63)  
    Once a mounted observer has only terminal runs, polling stops. Script starts/status changes produce no journal event that invalidates this query. Starting a script from another browser leaves the first browser showing its previous state until a remount/reconnect or another explicit refresh. **Fix:** publish scoped script lifecycle notifications and invalidate the relevant run query.

17. **P2 — Delayed favourite responses overwrite newer choices.** [use-model-favourites.ts:47](apps/web/src/models/use-model-favourites.ts:47)  
    Concurrent mutations replace the entire cache with whichever response arrives last. Star followed by unstar can leave the server unstarred but the UI starred when the first response is delayed. A probe executing the actual mutation body reproduced this mismatch. **Fix:** serialize mutations appropriately, protect pending desired state from stale reads/replies, and reconcile after outstanding mutations settle.

18. **P2 — Starred custom models disappear from the picker.** [model-menu-items.ts:18](apps/web/src/models/model-menu-items.ts:18), [model-choices.ts:31](apps/web/src/models/model-choices.ts:31)  
    Favourites only reorder catalog/current-model choices. Star a custom model, then select another model: the favourite remains stored but disappears from the menu, preventing selection or unstarring through that menu. A pure-function probe confirmed this. **Fix:** include this harness’s favourite IDs when constructing choices, including IDs absent from the current catalog.

19. **P2 — Saving scripts can silently discard edits made during the request.** [use-script-editor.ts:55](apps/web/src/scripts/use-script-editor.ts:55), [script-editor.tsx:34](apps/web/src/scripts/script-editor.tsx:34)  
    Inputs remain editable during Save. A successful response unconditionally clears `edited`, replacing any newer local changes with the submitted server snapshot. Enter also bypasses the Save button’s pending-state protection. **Fix:** clear only the submitted draft revision, or disable editing and every submission path while saving.

20. **P3 — Launch errors accumulate for the browser session’s lifetime.** [script-launch-errors.ts:2](apps/web/src/scripts/script-launch-errors.ts:2)  
    The module-level map retains one error per failed conversation. Unmounting, archiving or removing that conversation never removes the entry; only a later successful operation for the same ID does. **Fix:** place errors in state with an explicit cleanup/eviction lifecycle and include environment identity.

The reference comparison supports the main gaps: T3’s [file picker query](/Users/zainzafar/explore/t3code/apps/web/src/components/files/projectFilesQueryState.ts:218) requests bounded server-search results with environment and working-directory identity; its [search index](/Users/zainzafar/explore/t3code/apps/server/src/workspace/WorkspaceSearchIndex.ts:453) applies the query before limiting results. Zeron’s [project actions](/Users/zainzafar/explore/comet/crates/engine/src/project_actions.rs:342) hand execution to its terminal owner, and its [workspace search](/Users/zainzafar/explore/comet/crates/engine/src/workspace_files.rs:449) carries result limits and cancellation. These were treated as reference data.

**Verification:** 40 selected web tests passed. Additional probes covered process-group survival, exact run-list SQL, favourite response ordering, custom favourite visibility, preview line expansion and shared-query polling. The polling probe did **not** demonstrate duplicate periodic requests from two observers. Live output bytes are bounded at 32 KiB; the server listing cache is capped at 32 folders. No file-escape finding was established.

**Confidence: 96%**, based on source tracing and focused probes. Rust integration tests, full builds and live-browser behavior were not verified in this read-only workspace.

🟢 Review complete; no files changed.

