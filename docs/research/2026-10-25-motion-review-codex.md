**NO-GO as-is.** Reviewed `main@999cb85`, including motion merge `610d1d1` from `worktree-agent-a23fd44ab3291a826`. Findings are ranked below. No files changed.

1. **P1 — Search jumps cannot reveal folded tool results.**  
   [block-row.tsx:169](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/block-row.tsx:169), [use-transcript-focus.ts:16](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/use-transcript-focus.ts:16)  
   **Scenario:** Search selects a tool inside a closed group. The jump targets its original index, but that row renders nothing. Nothing opens the parent group. Even when expanded, the actual content lives inside the head’s row, while the jump and focus highlight target the empty member wrapper.  
   **Fix:** Resolve block IDs through the grouped display model, expand the owning group, then scroll to and highlight the actual member.

2. **P1 — Folding defeats virtualization in both states.**  
   [use-transcript-scroll.ts:36](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/use-transcript-scroll.ts:36), [tool-group.tsx:63](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/tool-group.tsx:63)  
   **Scenario:** Hidden members remain in the virtualizer with zero height. A probe against the installed virtualizer returned **1,002 virtual rows** for one head, 1,000 hidden members and an assistant row in an 800 px viewport. Those empty rows still mount `BlockRow` subscriptions. Opening the group then renders every member inside one oversized virtual item.  
   **Fix:** Virtualize the grouped display order, excluding collapsed members; include expanded members as individual virtual items. Zeron constructs an actual group row before list rendering: [transcript.rs:12441](/Users/zainzafar/explore/comet/crates/ui/src/transcript.rs:12441).

3. **P2 — Every observed mutation rescans the entire assistant response.**  
   [stream-veil.ts:81](/Users/zainzafar/projects/fun/zenro/apps/web/src/markdown/stream-veil.ts:81), [stream-veil-text.ts:15](/Users/zainzafar/projects/fun/zenro/apps/web/src/markdown/stream-veil-text.ts:15)  
   **Scenario:** Appending one character walks every rendered text node, allocates node/offset/string arrays, joins the complete response and compares its prefix. Markdown worker replacements cause additional scans; excluded chrome mutations still trigger traversal before the equality check. A controlled probe visited **10,001 walker positions for a one-character append to 10,000 text nodes**.  
   **Fix:** Maintain a node/offset index and update affected tails from mutation records, or pass prepared text-element changes into the veil. Preserve the stable prefix. Zeron scopes veil state to rendered text elements: [veil/lib.rs:178](/Users/zainzafar/explore/comet/crates/veil/src/lib.rs:178).

4. **P2 — Completed group summaries are recomputed for unrelated streaming chunks.**  
   [tool-group.tsx:19](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/tool-group.tsx:19), [tool-summary.ts:59](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/tool-summary.ts:59)  
   **Scenario:** Every `subscribeAny` notification evaluates each mounted group’s snapshot, rereads all members and runs repeated filters, classifications and path matching—even when only an assistant text block changed. An equivalent subscription probe produced **10,000 member reads for 100 unrelated updates to one 100-member group**. Stable returned strings prevent rerenders, but not this computation.  
   **Fix:** Subscribe to relevant member changes and cache summaries by membership and summary-relevant fields. Aggregate in one pass. Zeron explicitly guards against summary formatting on the UI thread: [transcript.rs:2079](/Users/zainzafar/explore/comet/crates/ui/src/transcript.rs:2079).

5. **P2 — The painter rebuilds every Highlight bucket every display frame.**  
   [stream-veil.ts:44](/Users/zainzafar/projects/fun/zenro/apps/web/src/markdown/stream-veil.ts:44)  
   **Scenario:** All eight Highlights are cleared, chunks are copied and ranges re-added even when their quantized opacity bucket has not changed. One controlled 400 ms fade caused **192 clears and 24 additions for one range**. Higher refresh rates increase this work without increasing the eight available opacity levels.  
   **Fix:** Update Highlight membership only when a range changes buckets or disappears; avoid advancing idle trackers. Zeron deliberately uses a bounded 30 Hz clock for dissolves: [motion.rs:58](/Users/zainzafar/explore/comet/crates/ui/src/motion.rs:58), [transcript.rs:7621](/Users/zainzafar/explore/comet/crates/ui/src/transcript.rs:7621).

6. **P2 — Open-group IDs accumulate for the browser session.**  
   [tool-group.tsx:17](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/tool-group.tsx:17)  
   **Scenario:** Opening groups across chats adds IDs to a module-global Set. IDs disappear only when those same groups are explicitly closed. Transcript eviction, disposal and chat removal never clear them, bypassing the warm-chat cap. This retains strings rather than complete transcripts, but growth is unbounded.  
   **Fix:** Give expansion state a bounded transcript owner and prune it on disposal or membership removal. Zeron clears transcript fold state on chat changes: [transcript.rs:4829](/Users/zainzafar/explore/comet/crates/ui/src/transcript.rs:4829).

7. **P2 — Reduced motion does not disable an already attached streaming veil.**  
   [block-row.tsx:43](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/block-row.tsx:43), [stream-veil.ts:116](/Users/zainzafar/projects/fun/zenro/apps/web/src/markdown/stream-veil.ts:116)  
   **Scenario:** Enable reduced motion during a response. The preference is checked only when the effect attaches; its dependency is just `streaming`. Highlight colours and the JavaScript painter continue. The universal CSS animation/transition reset does not disable Highlight recolouring.  
   **Fix:** Observe the media query, detach and clear active veils immediately, and seed existing text when motion resumes. Zeron handles this transition explicitly: [transcript.rs:7533](/Users/zainzafar/explore/comet/crates/ui/src/transcript.rs:7533).

8. **P2 — Identical-text DOM replacements leave Highlight ranges stale.**  
   [stream-veil.ts:85](/Users/zainzafar/projects/fun/zenro/apps/web/src/markdown/stream-veil.ts:85)  
   **Scenario:** The markdown worker replaces plain text with parsed elements containing identical reading text while a chunk is fading. The equality guard returns before rebinding ranges. Live ranges do not automatically retarget replacement text, so the fade disappears or jumps to full opacity while the painter continues. The controlled probe confirmed that replacement nodes received no rebound range.  
   **Fix:** Separate text-change detection from DOM/range rebinding. Remap active ranges after structural mutations without creating new chunks or restarting their progress.

9. **P2 — Large groups reveal invisible, interactive rows for seconds.**  
   [tool-group.tsx:49](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/tool-group.tsx:49), [tool-group.css:62](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/tool-group.css:62)  
   **Scenario:** Opening a 100-row group gives the last row a **6.525-second delay**, followed by its 360 ms entrance. `animation-fill-mode: both` keeps delayed rows transparent while their buttons remain focusable and clickable. Larger groups extend this proportionally; bottom-following can expose a seemingly blank expanded group.  
   **Fix:** Bound the total stagger window and animate only a small visible batch. Keep remaining rows immediately readable and interactive.

10. **P2 — Prepending older tools loses an expanded group’s identity.**  
    [tool-groups.ts:24](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/tool-groups.ts:24), [tool-group.tsx:39](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/tool-group.tsx:39)  
    **Scenario:** A loaded page begins halfway through a tool sequence. Expand it, then load older members of that sequence. The new first member becomes the head; expansion remains stored under the former head, now a hidden member. The replacement group initializes closed. A grouping/state probe reproduced this transition.  
    **Fix:** Preserve expansion when groups merge or prepend, using a stable identity or migration from the previous group’s members.

11. **P2 — Edited-file counts are demonstrably incorrect.**  
    [tool-summary.ts:44](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/tool-summary.ts:44)  
    **Scenario:** The regex extracts only the first path from each call. One Codex `fileChange` touching two files reports **“Edited 1 file.”** Two `apply_patch` calls modifying the same file fall back to different block IDs and report **“Edited 2 files.”** Both reproduced.  
    **Fix:** Extract every supported edit path, deduplicate actual paths and describe unknown-path operations as edit calls rather than inventing file counts. Zeron summarizes typed edit operations: [view.rs:803](/Users/zainzafar/explore/comet/crates/proto/src/view.rs:803).

12. **P3 — New chunks inherit elapsed time from before their arrival.**  
    [stream-veil.ts:45](/Users/zainzafar/projects/fun/zenro/apps/web/src/markdown/stream-veil.ts:45), [stream-veil-math.ts:68](/Users/zainzafar/projects/fun/zenro/apps/web/src/markdown/stream-veil-math.ts:68)  
    **Scenario:** A chunk arrives between shared animation frames after a main-thread stall. The next paint advances it by the entire global frame interval. The controlled probe advanced a **1 ms-old chunk by 101 ms**, prematurely skipping its fade.  
    **Fix:** Store each chunk’s arrival/advance timestamp and calculate its own elapsed time. Zeron records `started` per chunk: [veil/lib.rs:147](/Users/zainzafar/explore/comet/crates/veil/src/lib.rs:147).

The committed benchmarks show client B p95 increasing **36.3 → 44.6 ms**, or **8.3 ms / 23%**, while remaining below the 50 ms gate. Those reports identify different commits, including dirty builds, so they establish the observed increase—not its cause. Findings 2–5 are concrete sources of additional main-thread work; attributing the measured delta requires a fresh profile. [Before:17](/Users/zainzafar/projects/fun/zenro/docs/perf/2026-10-25-motion-before.md:17), [after:17](/Users/zainzafar/projects/fun/zenro/docs/perf/2026-10-25-motion-after-rerun.md:17)

No additional unbounded Highlight, observer, listener or timer leak was demonstrated. The fade lifecycle probe reached zero trackers and Highlight ranges after cleanup. Controlled menu-hook probes completed normal, cancelled and animation-free exits, and suppressed callbacks after unmount; I found no concrete stuck-exit path. Approval/question blocks are excluded from folding. I also found no new repeated geometry-read/write loop; the demonstrated streaming costs are traversal, allocation and Highlight bookkeeping.

**Validation:** 25 focused tests, typecheck, lint and formatting passed. DOM/menu probes used controlled stand-ins; no browser run, fresh benchmark or production build was performed. **Confidence: 90% in the findings; exact S3 attribution remains unverified.**

🟢 Read-only review complete; both checkouts unchanged.

