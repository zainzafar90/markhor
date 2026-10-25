**NO-GO.** Reviewed `git diff 546914e^1 546914e` against the activity-line spec. No files changed.

Findings are ranked most severe first. Existing gaps are identified explicitly.

1. **P1 — Thought extraction can bypass secret masking.**  
   [activity-text.ts:78](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/activity-text.ts:78), [activity-text.ts:118](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/activity-text.ts:118)  
   **Scenario:** `token=` followed by 4,200 characters is hidden by `withoutSecrets()` on the complete input. The activity code cuts away `token=` first, then displays the credential’s suffix in both the label and panel. Separately, masking panel lines individually exposes `hunter2` from `token=\nhunter2`. Both cases reproduced.  
   **Fix:** Preserve credential context when selecting excerpts. Mask across line boundaries before splitting, and suppress a leading fragment when the scan starts inside an unfinished value. Add regression cases for both paths.

2. **P2 — Reload can hide the entire activity line despite receiving `active_run`.**  
   [transcript-active-run.ts:44](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/transcript-active-run.ts:44), [transcript-active-run.ts:17](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/transcript-active-run.ts:17)  
   **Scenario:** `trackPage()` seeds the clock but does not establish active-run identity. Identity still requires a loaded prompt and a command-to-run mapping from another block. Reload before the first output, or after the prompt falls outside the 100-block/byte-limited page, produces `activeRunId() === null` even with valid timing metadata. Both cases reproduced. The cached-page path also ignores run metadata at [transcript-store.ts:112](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/transcript-store.ts:112).  
   **Fix:** Make snapshot `active_run` authoritative independently of loaded prompt blocks; retire it on terminal events. Restore that state when displaying cached snapshots.

3. **P2 — Clearing activity retains the previous thought’s backing string.**  
   [activity-index.ts:107](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/activity-index.ts:107)  
   **Scenario:** `clear()` resets tracking but leaves `cached` alive. Its short thought excerpts can retain the entire original string through substring references. A forced-GC probe retained approximately 20 MiB after clearing a 20 MiB thought; replacing the cached view released it. Reloading an idle warm chat can therefore retain text removed from its block window.  
   **Fix:** Set `cached = null` during `clear()`. Ensure retained excerpts do not unnecessarily reference the complete source string.

4. **P2 — Per-delta parent rendering remains, while S28 counts only the memoized leaf.**  
   [bench-gates-activity.ts:90](/Users/zainzafar/projects/fun/zenro/tools/bench/src/bench-gates-activity.ts:90), [transcript-tail.tsx:16](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/transcript-tail.tsx:16)  
   **Scenario:** The existing [use-mark-seen.ts:33](/Users/zainzafar/projects/fun/zenro/apps/web/src/shell/use-mark-seen.ts:33) subscription observes the applied sequence on every streamed event. Its conversation component renders `TranscriptView`, `TranscriptTail`, and `RunWorking` again; only `ActivityLine` has the memo boundary. S28 reports “Tail renders” using the `activity-line` counter, hiding this work. A synthetic result containing 100 actual tail renders/second and zero leaf renders passed every gate.  
   **Fix:** Isolate the sequence subscription or memoize the appropriate transcript boundaries. Instrument the complete tail render path. This is an existing rendering path missed by the new gate, rather than newly introduced token derivation.

5. **P2 — Codex reasoning boundaries remain broken between distinct items.**  
   [normalize.rs:63](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/normalize.rs:63), [normalize-items.rs:36](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/normalize-items.rs:36)  
   **Scenario:** The new separator handles increasing `summaryIndex` within one item. A different reasoning item receives no separator, and reasoning item lifecycle events do not close the server’s reasoning block. Consecutive items can become `Old body.**Checking tests**`; that heading no longer occupies its own line. The label probe continued showing the previous heading.  
   **Fix:** Preserve boundaries between consecutive reasoning items as well as summary parts. Test the combined adapter-to-block stream, including consecutive items without an intervening tool.

6. **P2 — Native Codex sub-agent events never reach the label mapper. Existing gap versus T3.**  
   [items.rs:27](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/items.rs:27), [activity-tool-label.ts:78](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/activity-tool-label.ts:78)  
   **Scenario:** The label mapper understands `Task` and `Agent`, but Codex emits `collabAgentToolCall`/`spawnAgent`. `tool_item()` rejects that item type, so the line retains unrelated previous activity instead of reporting delegation. T3 explicitly handles these events at [CodexAdapterV2.ts:5015](/Users/zainzafar/explore/t3code/apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts:5015).  
   **Fix:** Normalize parent sub-agent calls/results into the existing tool lifecycle with a bounded description, then test those actual native event shapes. Adding another frontend alias alone cannot fix dropped events.

7. **P2 — The derivation benchmark does not measure either browser engine.**  
   [bench-activity.ts:10](/Users/zainzafar/projects/fun/zenro/tools/bench/src/bench-activity.ts:10), [scenario-activity-derive.ts:38](/Users/zainzafar/projects/fun/zenro/tools/bench/src/scenario-activity-derive.ts:38)  
   **Scenario:** Derivation runs once in Node, selects the lowest p95 of five repeats, and copies that result into both Chromium and WebKit reports. A slower browser implementation or regression in per-event indexing can escape this measurement. `remember()` also sits outside the timed section.  
   **Fix:** Measure derivation inside each browser, report indexing separately, and use a representative aggregate rather than the best repeat. Include long paragraphs and long unbroken values alongside ordinary prose.

8. **P2 — The paint gate silently discards slow or missing transitions.**  
   [bench-gates-activity.ts:59](/Users/zainzafar/projects/fun/zenro/tools/bench/src/bench-gates-activity.ts:59)  
   **Scenario:** Samples survive only when the first subsequent label changes from `Running…` to a label that does not start with `Running`. A delayed transition to another running tool is discarded. A probe with one delayed result and one fast result returned only the fast 15 ms sample. Reading/editing labels are also excluded.  
   **Fix:** Associate events with tool identity and the expected transition. Account explicitly for unmatched or superseded results, and support every activity verb.

9. **P3 — S28 installs observers without disconnecting previous ones.**  
   [page-activity.ts:11](/Users/zainzafar/projects/fun/zenro/tools/bench/src/page-activity.ts:11)  
   **Scenario:** Collapsed and expanded passes each install a body-wide `MutationObserver`. The previous observer retains its state, records subsequent labels, and schedules additional paint probes until navigation. Two installations reproduced two active observers and writes into both result arrays. This contaminates the performance measurement; it is a benchmark leak.  
   **Fix:** Retain and disconnect the observer before rearming, with explicit teardown after each pass.

10. **P3 — Parallel-tool labels exceed the 120-character limit.**  
    [activity-label.ts:6](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/activity-label.ts:6)  
    **Scenario:** The tool label is clamped before appending `and N more`. Two tools produced a 131-character label, violating B1 despite visual CSS ellipsis.  
    **Fix:** Clamp the final composed label, reserving space for the parallel count if necessary.

11. **P3 — Reduced-motion changes do not stop an existing spinner. Carried-over behavior.**  
    [activity-spinner.tsx:14](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/activity-spinner.tsx:14)  
    **Scenario:** Enable reduced motion during a running turn. The preference is checked only at mount, so the 80 ms interval continues until unmount.  
    **Fix:** Use the existing [use-reduced-motion.ts:23](/Users/zainzafar/projects/fun/zenro/apps/web/src/ui/use-reduced-motion.ts:23) subscription and make the interval effect respond to preference changes.

12. **P3 — Hidden-tab activity titles are absent (B9, Should).**  
    [activity-line.tsx:34](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/activity-line.tsx:34), [index.html:15](/Users/zainzafar/projects/fun/zenro/apps/web/index.html:15)  
    **Scenario:** Hide the tab during a command. Only the label span updates; the title remains `Zenro`.  
    **Fix:** Update the hidden tab’s title from the same throttled, masked label and restore its normal title on visibility changes, completion, and cleanup.

The remaining reference comparison supports several implementation choices:

- **T3 `e9d61252`:** Its timer also writes `textContent` once per second and clears its interval ([TimelineWorkGroupRows.tsx:111](/Users/zainzafar/explore/t3code/apps/web/src/components/chat/TimelineWorkGroupRows.tsx:111)). Zenro follows that approach correctly.
- **Zeron `4443e6b`:** It retains the current thought’s bounded tail ([transcript.rs:713](/Users/zainzafar/explore/comet/crates/ui/src/transcript.rs:713)). Its 21 rotating words are decorative ([transcript.rs:2335](/Users/zainzafar/explore/comet/crates/ui/src/transcript.rs:2335)); Zenro correctly uses actual activity instead.
- **Product cleanup:** The feed unsubscribes and cancels its throttle; elapsed and spinner effects clear their intervals. I found no product timer/listener leak in those paths. Incremental activity bookkeeping retains five recent blocks, and view derivation is throttled; expanding creates a second independently throttled reader.

**Verification:** 106 focused tests passed, plus web typecheck, targeted lint, and diff whitespace checks. The masking, reload, retention, and benchmark counterexamples above reproduced separately. Browser S28/S3/S8, Rust tests, full builds, and live agents were not run. The committed activity reports reference `b39daae+dirty`, not fresh verification of this merge.

**Confidence: 95%.** Strongest findings have executable reproductions; browser rendering and native-agent behavior remain source-traced.

🟢 Read-only review complete; fixes required before approval.

