**NO-GO — fix the P1 findings before deploying this feature.**

Reviewed `9666acf` against the spec, T3 `e9d61252`, and Zeron `4443e6b`. Main advanced to `9eaaca9` during the review; the find and timeline modules remained unchanged. No files were edited.

Findings are ranked most severe first.

1. **P1 — Superseded searches keep running and can exhaust server resources.**  
   [find-store.ts:93](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/find-store.ts:93), [find-fetch.ts:80](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/find-fetch.ts:80), [store-handle.rs:139](/Users/zainzafar/projects/fun/zenro/crates/server/src/store/store-handle.rs:139)  
   **Scenario:** Typing through expensive prefixes starts overlapping searches. Changing the query or closing find only ignores their results; requests, SQLite work, and retries continue. The ten-second timeout stops awaiting `spawn_blocking`, without stopping its work. The reader pool limits idle connections, not concurrent reads. A probe confirmed a retry after disposal.  
   **Fix:** Pass cancellation through fetch and retry delays, interrupt cancelled or expired SQLite reads, and bound concurrent find operations.

2. **P1 — A late jump completion removes a valid match.**  
   [use-find-reveal.ts:44](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/use-find-reveal.ts:44)  
   **Scenario:** Jump A starts loading; the user advances to B; B finishes first. When A’s superseded load resolves, its callback sees B’s ready page, cannot find A there, and calls `find.drop(A)`. The hook probe reproduced this deletion.  
   **Fix:** Fence the callback by query generation and target token, and distinguish an applied page load from a superseded one.

3. **P1 — A page-size cutoff is mistaken for server deletion.**  
   [use-find-reveal.ts:47](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/use-find-reveal.ts:47), [block-page.rs:87](/Users/zainzafar/projects/fun/zenro/crates/server/src/history/block-page.rs:87)  
   **Scenario:** `loadAround(target)` requests a page ending fifty ordinals later. Large intervening messages exhaust the 256 KiB budget before the target is included. Find then deletes the valid hit and reduces the count.  
   **Fix:** Continue paging until reaching the target, or fetch a page guaranteed to contain it. Drop a hit only after an authoritative absence check.

4. **P1 — The first jump into a folded or unmounted tool leaves its body closed.**  
   [tool-block.tsx:55](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/tool-block.tsx:55), [use-find-reveal.ts:56](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/use-find-reveal.ts:56)  
   **Scenario:** Revealing the group mounts `ToolBlock` with a nonzero `stepped` token. `seen` initializes to that same token, while `open` initializes false. The opening branch never executes, so the counted match remains hidden.  
   **Fix:** Initialize the tool body’s open state from the existing find target and preserve its expansion after stepping away.

5. **P1 — Streaming count changes restart a completed scroll.**  
   [use-find-paint.ts:71](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/use-find-paint.ts:71), [use-find-paint.ts:91](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/use-find-paint.ts:91)  
   **Scenario:** Centering finishes by setting `centring = null`. The next count publication sees the unchanged target token differ from null and starts centering again. A user who scrolled elsewhere is pulled back. The hook probe reproduced a scroll from a count-only notification.  
   **Fix:** Track the last handled target token separately from whether centering is currently active.

6. **P1 — The first streamed match cannot be selected.**  
   [find-store.ts:76](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/find-store.ts:76), [find-store.ts:170](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/find-store.ts:170)  
   **Scenario:** Search initially returns zero matches. Streaming adds one, but recount updates only `list`; `current` and `index` remain null. The bar shows `0/1`, and Enter returns without selecting anything. Reproduced with the actual store.  
   **Fix:** Rebase the current reference when recount changes the list, including transitions from zero matches and removal of the current match.

7. **P2 — Find scrolls the transcript but cannot reveal matches inside nested scrollers.**  
   [use-find-paint.ts:69](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/use-find-paint.ts:69), [tool.css:96](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/tool.css:96)  
   **Scenario:** A matching tool-output line lies below its 320px internal viewport, or code lies horizontally outside a `<pre>`. Moving the outer transcript cannot expose that clipped text. Centering retries twelve times and stops.  
   **Fix:** Reveal the range inside each clipping ancestor, in both axes, before centering the outer transcript. T3 explicitly handles horizontal code scrolling.

8. **P2 — Updates below the snapshot’s newest ordinal never change counts.**  
   [find-local.ts:42](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/find-local.ts:42)  
   **Scenario:** Two tools are running when search takes its snapshot. The earlier tool subsequently receives matching output, but its ordinal is below `server.floor`, so recount ignores it permanently. The same problem affects edits to earlier queued prompts and interleaved text blocks. Reproduced: an expected count of two remained one.  
   **Fix:** Recount changed blocks regardless of ordinal, using block identity and revision rather than assuming everything below the newest ordinal is immutable.

9. **P2 — Moving a queued prompt double-counts it.**  
   [find-matches.ts:112](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/find-matches.ts:112), [block-write.rs:145](/Users/zainzafar/projects/fun/zenro/crates/server/src/history/block-write.rs:145)  
   **Scenario:** Search records a queued prompt at ordinal 10. When it starts, the same block moves to ordinal 21. The merged list retains the server hit at 10 and adds the local hit at 21. The probe counted one prompt twice.  
   **Fix:** Track snapshot matches by stable block ID, or explicitly remove their previous ordinal when a block moves.

10. **P2 — Paging changes the total even when the conversation has not changed.**  
    [find-store.ts:74](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/find-store.ts:74), [find-matches.ts:104](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/find-matches.ts:104), [transcript-store.ts:183](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/transcript-store.ts:183)  
    **Scenario:** New matches arrive after the server snapshot and are counted locally. Loading an older window replaces those blocks; recount discards their counts. Reproduced: total two became one. While that history window is open, live events are also ignored, so other-device matches stop updating.  
    **Fix:** Keep count state independent of the loaded page and refresh it from conversation revisions/events while browsing history.

11. **P2 — Server occurrences and painted occurrences describe different text.**  
    [find-text.rs:11](/Users/zainzafar/projects/fun/zenro/crates/server/src/find/find-text.rs:11), [find-paint.ts:71](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/find-paint.ts:71), [find-paint.ts:132](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/find-paint.ts:132)  
    **Scenario:** Markdown `[hit](https://hit) hit` contributes hidden URL occurrences to the server count. The DOM has fewer occurrences, and painting clamps nonexistent occurrences to the last visible range. Tool input/output are concatenated for counting but searched as separate DOM roots, creating another mismatch for phrases crossing their boundary.  
    **Fix:** Count and paint the same searchable text segments with consistent occurrence identities. Do not silently substitute the last visible range for an occurrence that cannot be found.

12. **P2 — Unicode normalization changes counts between server and browser.**  
    [find-vocab.rs:18](/Users/zainzafar/projects/fun/zenro/crates/server/src/find/find-vocab.rs:18), [find-match.ts:43](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/find-match.ts:43)  
    **Scenario:** SQLite counts ASCII `cafe` against `café`; the browser regex counts zero and paints nothing. For a locally overridden block, merely loading it can therefore change the total. Combining marks also disagree with token boundaries. Both discrepancies were reproduced.  
    **Fix:** Use one normalization and boundary contract for indexed counts, local counts, and DOM spans, with offset mapping back to the original text.

13. **P2 — Editing the query retains and navigates the previous query’s target.**  
    [find-store.ts:104](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/find-store.ts:104), [find-bar.tsx:65](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/find-bar.tsx:65)  
    **Scenario:** After stepping through a result, type another query and press Enter before its response arrives. The old list remains actionable, and the old target survives. The probe produced a new navigation token for an old-query hit while status was `searching`. Retaining that target also permits later query publications to restart centering.  
    **Fix:** Clear the target and navigation state on query changes, and disable stepping until results for the current query are ready.

14. **P2 — Matches in collapsed code fences cannot be revealed.**  
    [use-find-reveal.ts:56](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/use-find-reveal.ts:56), [markdown-code-view.tsx:89](/Users/zainzafar/projects/fun/zenro/apps/web/src/markdown/markdown-code-view.tsx:89)  
    **Scenario:** A code fence exceeds 400 lines and contains the match after line 400. The server counts it, but those lines are absent from the DOM. Reveal opens tool groups only; it never expands the code fence.  
    **Fix:** Connect code-fence expansion to find navigation and wait for the target occurrence to mount before painting or centering it.

15. **P2 — Loading full tool output removes existing highlights.**  
    [tool-block.tsx:50](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/tool-block.tsx:50), [tool-block.tsx:90](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/tool-block.tsx:90)  
    **Scenario:** A match is visible in the indexed output preview. Clicking “Load full output” replaces its marked `<pre>` with `FullOutput`, which lacks `data-find-text`. The count remains, but the match disappears from painting.  
    **Fix:** Preserve a searchable DOM scope and occurrence mapping for the indexed output when replacing the preview with full output.

16. **P2 — A dense row can crash the highlight pass.**  
    [find-paint.ts:74](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/find-paint.ts:74), [find-paint.ts:135](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/find-paint.ts:135)  
    **Scenario:** A large mounted assistant/user row contains hundreds of thousands of matches. It allocates a `Range` for every occurrence, then spreads them into `push` and `Highlight`. Passing 200,000 cached ranges through the actual painter threw `RangeError: Maximum call stack size exceeded`. Virtualizing rows does not bound occurrences within one row.  
    **Fix:** Bound painting to visible text within large rows and use iterative highlight insertion instead of unbounded argument spreading.

17. **P2 — Streaming repeatedly rescans unchanged text and rebuilds derived results.**  
    [find-store.ts:147](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/find-store.ts:147), [find-local.ts:34](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/find-local.ts:34), [use-find-hits.ts:37](/Users/zainzafar/projects/fun/zenro/apps/web/src/timeline/use-find-hits.ts:37)  
    **Scenario:** Every block-index notification rescans the entire locally owned suffix. Even an event changing no blocks caused 1,001 block lookups in the probe. Count changes then rebuild/sort the merged match list and recompute minimap hit groups, even when their displayed ticks remain identical. `countMatches` also allocates every span merely to obtain a count.  
    **Fix:** Notify/recount changed searchable blocks, cache by block revision and query, count without span allocation, and update minimap membership only when matching ordinals change.

18. **P2 — SQLite counting walks occurrences from unrelated chats.**  
    [find-vocab.rs:86](/Users/zainzafar/projects/fun/zenro/crates/server/src/find/find-vocab.rs:86), [find-vocab.rs:113](/Users/zainzafar/projects/fun/zenro/crates/server/src/find/find-vocab.rs:113)  
    **Scenario:** Vocabulary queries enumerate matching token instances globally and filter conversation membership afterward in Rust. The SQL probe visited 1,000,001 instances to retain one occurrence in the selected chat. Multiword queries repeat this work per word and retain separate offset maps, including repeated words. The 50,000-result cap applies after that work.  
    **Fix:** Narrow to chat-specific matching documents before occurrence counting, reuse repeated-word lookups, and bound intermediate work and memory.

19. **P2 — Minimap invalidation misses existing changes and queued-prompt moves.**  
    [use-timeline-turns.ts:17](/Users/zainzafar/projects/fun/zenro/apps/web/src/timeline/use-timeline-turns.ts:17), [use-timeline-turns.ts:38](/Users/zainzafar/projects/fun/zenro/apps/web/src/timeline/use-timeline-turns.ts:38), [use-timeline-turns.ts:58](/Users/zainzafar/projects/fun/zenro/apps/web/src/timeline/use-timeline-turns.ts:58)  
    **Scenario:** A warm chat changes while its strip is unmounted. Returning reuses infinitely fresh cached turns and only subscribes to future changes. There is no immediate reconciliation. Additionally, `newestUserOrdinal` returns the last displayed queued prompt rather than the maximum ordinal; the probe returned 20 although a running prompt had moved to 21. Marks can remain attached to vanished positions.  
    **Fix:** Reconcile immediately on mount/result arrival and invalidate on prompt additions and ordinal moves using a conversation revision or stable prompt identity.

20. **P2 — Preview SQL can attach one turn’s reply to another prompt.**  
    [timeline-preview.rs:17](/Users/zainzafar/projects/fun/zenro/crates/server/src/timeline/timeline-preview.rs:17)  
    **Scenario:** Prompt A is running; B is queued before A emits its first assistant block. The next-user-ordinal boundary excludes A’s reply from A’s preview and assigns it to B. Running the actual SQL constants reproduced both wrong results.  
    **Fix:** Associate replies with the prompt’s command/run ID instead of the next user-message ordinal.

21. **P2 — Previewing a running turn permanently caches an incomplete opening.**  
    [timeline-preview.tsx:16](/Users/zainzafar/projects/fun/zenro/apps/web/src/timeline/timeline-preview.tsx:16)  
    **Scenario:** Hover before the first reply arrives, caching `reply: null`. `staleTime: Infinity` and the absence of invalidation keep subsequent hovers empty while that cache entry exists. The QueryObserver probe confirmed no refresh after a reply became available.  
    **Fix:** Invalidate an unfinished preview when its reply begins or run finishes; retain infinite freshness only for settled content.

22. **P2 — Offline minimap fallback is missing.**  
    [use-timeline-turns.ts:73](/Users/zainzafar/projects/fun/zenro/apps/web/src/timeline/use-timeline-turns.ts:73), [timeline-strip.tsx:60](/Users/zainzafar/projects/fun/zenro/apps/web/src/timeline/timeline-strip.tsx:60)  
    **Scenario:** An offline chat has loaded/cached transcript rows but no cached turns response. The failed query produces no groups, so the strip disappears instead of navigating loaded turns as specified.  
    **Fix:** Derive grouped turns from loaded user blocks when the server is unavailable and retain the existing offline behavior for unloaded jumps.

23. **P2 — Valid-length queries silently lose everything after word 32.**  
    [find-query.rs:29](/Users/zainzafar/projects/fun/zenro/crates/server/src/find/find-query.rs:29), [find-match.ts:29](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/find-match.ts:29)  
    **Scenario:** A 71-character query containing 32 `a` words followed by `missing` matches text containing only the 32 `a` words. The probe reproduced this false match, without any truncation notice.  
    **Fix:** Honor every word within the advertised 200-character limit, or reject excessive word counts explicitly on both sides.

24. **P2 — Escape stops working after focus leaves the input.**  
    [find-input.tsx:36](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/find-input.tsx:36), [find-bar.tsx:72](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/find-bar.tsx:72)  
    **Scenario:** Open find, click Next, then press Escape. The button has focus, while the close handler exists only on the input. Find stays open and composer focus is not restored, violating B1.  
    **Fix:** Handle Escape for the whole open find surface, respecting composition and active dialogs.

25. **P3 — Temporary vocabulary initialization is repeated for every search.**  
    [find-vocab.rs:107](/Users/zainzafar/projects/fun/zenro/crates/server/src/find/find-vocab.rs:107), [find-read.rs:37](/Users/zainzafar/projects/fun/zenro/crates/server/src/find/find-read.rs:37)  
    **Scenario:** The vocabulary table is created inside a transaction that drops without committing. Rollback removes the temporary table, defeating “per connection” reuse. Two consecutive SQLite probes both ended with no vocabulary table retained.  
    **Fix:** Initialize the temporary vocabulary table outside the read transaction once per connection.

The strongest T3 gaps are rendered-text counting, navigation-token fencing, disabled navigation while searching, and nested code scrolling. Its implementations provide concrete references in [threadFindText.ts:105](/Users/zainzafar/explore/t3code/packages/shared/src/threadFindText.ts:105), [useThreadFindNavigation.ts:170](/Users/zainzafar/explore/t3code/apps/web/src/components/chat/useThreadFindNavigation.ts:170), and [ThreadFindBar.tsx:49](/Users/zainzafar/explore/t3code/apps/web/src/components/chat/ThreadFindBar.tsx:49). Zenro’s capped grouping improves on the long-chat density behavior in both reference rails; Zeron’s [rail.rs:174](/Users/zainzafar/explore/comet/crates/ui/src/rail.rs:174) supports the chosen preview caps.

I found no demonstrated unbounded listener or row-cache leak: row caches use a `WeakMap`, and the inspected observers/listeners have cleanup paths. Dense range allocation and abandoned requests are the confirmed resource problems. This was not a heap-profile run.

Verification: **26 focused web tests passed; typecheck, lint, and formatting passed.** Additional Node/store/hook and in-memory SQLite probes reproduced the cases identified above. Rust integration tests were blocked by read-only access to Cargo’s build lock. Browser, release-build, S13/S14, WebKit, and device checks were not run.

**Confidence: 95% in the findings; proposed fixes are unimplemented and untested.**

🟢 Review complete; no files edited.
