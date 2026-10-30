# Wave 2: Find in chat and timeline minimap

2026-10-25. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @999cb85.

## Goal
Cmd+F inside the open chat finds every match in the whole history, even rows that are not on screen, and steps through them. A thin strip beside the transcript shows the chat's turns and jumps to one on click.

## Behaviours

### Find
B1 (Must). Cmd+F (Ctrl+F elsewhere) opens a find bar in the open chat and takes focus. It replaces the browser's own find while a chat is open. Esc closes it and returns focus to the composer. A second Cmd+F selects the text in the bar.
Source: T3 has command `chat.find` (`t3code/packages/contracts/src/keybindings.ts:105`) and a palette action "Find in current thread" (`t3code/apps/web/src/components/CommandPalette.tsx:1258-1268`, `:2414`). Zeron: not found in code (its Cmd+F at `comet/crates/ui/src/pickers.rs:9850` is the picker). Markhor: none.

B2 (Must). The bar shows "3/17" (current/total) and "0/0" when nothing matches. Enter or the next button goes to the next match, Shift+Enter or prev goes back. Both wrap around.
Source: `t3code/apps/web/src/components/chat/threadFind.ts:13-25` (step with wrap, "n/total").

B3 (Must). Search covers the whole chat, not only the loaded rows. A match in a row that is not loaded makes the transcript load around it and scroll to it. This is the main reason the browser's Cmd+F is not enough.
Source: T3 does it on the server: `OrchestrationV2SearchThreadInput` has thread id, query (max 200), index and a start position (`t3code/packages/contracts/src/orchestrationV2.ts:3700-3716`). Markhor already has jump-to-block: `apps/web/src/transcript/transcript-store.ts:150-158`, `transcript-phase.ts:16-19`.

B4 (Must). Matches are highlighted in every visible row; the current match has a stronger highlight and is centred in view. Highlight must not change text, layout or selection.
Source: `t3code/apps/web/src/components/chat/threadFindHighlights.ts:17-45` (DOM Ranges per match).

B5 (Must). A match inside a folded tool group opens that group, then scrolls to the match. Moving on does not close it again (the group stays open, like a user click).
Source: `t3code/apps/web/src/components/chat/threadFindHighlights.ts:77-100` (reveals hidden folds). Markhor folds: `apps/web/src/transcript/tool-group.tsx:16-17,39-52` (an `openGroups` set that survives scroll-out).

B6 (Must). Matches are in order of position in the chat, top to bottom. Next from the start goes to the first match at or after the viewport, not always to number 1.
Source: T3 passes a start position (`t3code/packages/contracts/src/orchestrationV2.ts:3712-3714`, `t3code/apps/web/src/components/chat/threadFind.ts:3`). Markhor: the server FTS list is newest first (`crates/server/src/search/search-read.rs:12`); find needs oldest-first order and a count.

B7 (Must). While the agent streams, the find keeps working: new text that matches adds to the total, the current match does not jump away, and the view does not scroll by itself because of find. Follow-the-bottom rules from the transcript still apply when the bar is closed.
Source: T3 re-scans on DOM changes (`t3code/apps/web/src/components/chat/threadFindHighlights.ts:100-110`, `affectsSearchableText`). Markhor scroll rules: `docs/perf/2026-10-25-full.md` S8 (docs).

B8 (Should). Matching ignores case. A bar query is plain text, never a pattern. Spaces between words mean the words appear next to each other in that order (a phrase), unlike the palette's prefix-AND match.
Source: Markhor palette match is word-prefix AND (`crates/server/src/search/search-query.rs:42-48`). Phrase vs. prefix is a Markhor choice.

B9 (Should). Find searches what the user can read: user text, assistant text, and tool input/output. Thinking text and hidden metadata are not searched unless shown.
Source: Markhor index covers `user_text`, `assistant_text`, `tool` (`crates/server/src/store/store-schema.rs:137-145`).

B10 (Should). Switching chat closes the bar and clears highlights. Returning to a chat does not restore the old query.
Source: Markhor; neither reference does more (not found in code).

B11 (Later). Whole-word and case-sensitive toggles. Find across all chats stays in the palette.

### Minimap
B12 (Must). A narrow strip shows one mark per user turn (a turn = the user message and the agent's reply). The mark for the turn in view is highlighted. Click or tap jumps to that turn, loading it if needed (same jump as B3).
Source: T3 `deriveTimelineMinimapItems` marks user messages (`t3code/apps/web/src/components/chat/timelineMinimapItems.ts:15-30`). Zeron `MessageRail`: ticks are user prompts, active tick brightens, click scrolls (`comet/crates/ui/src/rail.rs:1-5`).

B13 (Must). Hover (pointer) or press-and-hold (touch) shows a short preview: the prompt and the opening of the reply, each capped (Zeron caps: 160 and 200 chars).
Source: `comet/crates/ui/src/rail.rs:19-24`; `t3code/apps/web/src/components/chat/TimelineMinimap.tsx:71` (preview for the active item).

B14 (Must). The strip hides when there are fewer than 2 turns, and on narrow containers (under 48rem) where it would cover text. On phone the same jump is reached by find (B1) and the palette, not the strip.
Source: `t3code/apps/web/src/components/chat/MessagesTimeline.logic.ts:285` (min 2 items); `t3code/apps/web/src/components/chat/TimelineMinimap.tsx:123` (fine pointer only); `comet/crates/ui/src/rail.rs:19-21,449-452` (48rem, under 2 marks).

B15 (Must). In a chat with 50,000 messages the strip stays readable: marks are grouped into at most one per 6 px of strip height and each group still jumps to its first turn. It never turns into one solid bar.
Source: bug `pingdotgg/t3code#16248` (marks merge in very long chats).

B16 (Should). When find is open, matches show as small ticks on the strip, so the user sees where in the chat they are. The current match tick is distinct.
Source: Markhor; neither reference does this (not found in code).

B17 (Should). A setting turns the strip off. It is off-pointer-safe: it does not sit over text or catch drags that start in the transcript.
Source: `pingdotgg/t3code#17735` (easy to click by accident, cannot be turned off), `#16447` (preview covers text and blocks selection).

B18 (Should). Streaming adds a mark when a new user turn is sent, nothing else. The strip does not re-render per token.
Source: Markhor; see budget. T3 re-renders the whole timeline per update: `pingdotgg/t3code#24120`.

B19 (Later). Marks for plan, error and approval events, in a different shade.

## Markhor today
- Virtualised transcript: only visible rows plus overscan 6 are in the DOM (`apps/web/src/transcript/use-transcript-scroll.ts:67-73`). Browser Cmd+F misses everything else. Pages load in 100-block chunks, 50,000 messages seeded in bench (`docs/perf/2026-10-25-full.md`, docs).
- Jump exists: `jumpTo({blockId, ordinal})` loads a page around the target (`transcript-store.ts:150-158`, `JUMP_AFTER = 50` in `transcript-phase.ts:19`).
- Server search exists for the palette: FTS5 over user, assistant and tool blocks, prefix match, query up to 200 chars, limit 50, newest first, optional chat filter (`crates/server/src/search/search-query.rs:5-7`, `search-read.rs:12-17`, client `apps/web/src/api/markhor-api.ts:72`).
- Highlight helper for snippets: `apps/web/src/search/search-highlight.ts`.
- Tool groups fold and remember open state in a module set (`tool-group.tsx:16-17`).
- Missing: a find bar, a keybinding, an in-chat match list with order and count, DOM highlighting, auto-open of folds, and any minimap. The server cannot return "all matches in this chat, oldest first, with total" (cap is 50, newest first).

## Edge cases
- Offline: find over loaded rows still works and says "Searching loaded messages only". Bar shows the same note when the server search fails. Minimap works from what is loaded; a jump to an unloaded turn shows the existing offline state, not a blank.
- Server restart: a running find query is retried once; if it fails the bar shows an error and keeps the last result. No crash, no stale count shown as fresh.
- Browser reload: the bar is closed, the query is not restored (B10). Scroll position restore stays as it is.
- Phone: no Cmd+F. Find opens from a button in the chat header and the palette. The bar sits above the keyboard, with large next/prev buttons. The strip is hidden (B14). No hover preview.
- Two devices, one chat: each device has its own query and position. New matches that arrive from the other device's send count in the total (B7). Neither device scrolls the other.
- Large input: 50,000 messages with 2,000 matches shows "1/2000" without freezing. A pasted query over 200 chars is cut and the bar says so. A 1 MB tool output matches without painting 1 MB of highlights (only visible rows are highlighted).
- Match in a row not loaded and deleted/trimmed on the server since: skip it and fix the count.
- Streaming row replaced by its final form: the highlight moves with the text; if text changed so the match is gone, the count drops and the current index clamps.
- Composer has focus and text: Cmd+F still opens find, composer text is untouched. IME composing is ignored (as `t3code/apps/web/src/components/CommandPalette.tsx:2414`).
- Reduced motion: jumps are instant. Screen reader: bar announces "3 of 17" on change.

## Performance budget
Existing gates stay unchanged (S1 warm switch p95 17.8 ms, S2 scroll 60 FPS and no long tasks, S8 scroll rules).

| What | Target | How measured |
| --- | --- | --- |
| New S13 find: first count, 50,000 msg chat, 3-letter common word (about 5,000 hits) | typing stops to count shown p95 under 150 ms; Enter to current match painted p95 under 100 ms when match is loaded, under 250 ms when it needs a page load | New S13 gate: Playwright types the query into the bar, records time to the count text, then Enter x20 |
| S13 find: match list size on the wire | under 64 KiB for the first response (ids and ordinals only, no bodies) | CDP `Network.dataReceived` as in S5 |
| S13 find: highlighting only visible rows | at most 40 DOM nodes touched per step; no long task over 50 ms | `PerformanceObserver('longtask')` as in S2, during 50 Enter presses |
| S13 find: scroll with bar open and highlights on | FPS average 55 or more, no long tasks | S2 scroll run repeated with a query active |
| S13 find: streaming under open find | event to paint p95 still 50 ms or less (S3 gate) with the bar open and a matching word being streamed | S3 run with find open on client A |
| New S14 minimap, 50,000 msg chat | strip first paint under 50 ms after chat ready; at most 400 DOM nodes (marks grouped, B15); heap +1 MiB or less | S14: node count and CDP heap in S1 setup |
| S14 minimap while streaming | zero React renders of the strip per token; extra long tasks 0; S3 p95 unchanged | S3 run with strip visible; render counter exposed in mock mode |
| S14 click to turn painted | p95 under 100 ms loaded, under 250 ms unloaded | Same method as S7 frame-aligned click |
| Idle cost, bar closed and strip hidden | S1 and S6 numbers unchanged within noise (5%) | Existing S1/S6 |

## Their bugs to avoid
- `pingdotgg/t3code#10159`: in-thread find was marked done once, but the patch (#1501) was never merged. Lesson: a checklist item needs a test that opens the bar, not a closed issue.
- `pingdotgg/t3code#22952`: Cmd+F does nothing in T3's embedded browser. Lesson: the key must work in every Markhor shell (Mac Chrome, WebKit, desktop wrapper).
- `pingdotgg/t3code#16248`: minimap becomes a solid bar in long chats. Lesson: B15.
- `pingdotgg/t3code#17735`, `#16447`: minimap is easy to click by accident, cannot be turned off, preview blocks text selection. Lesson: B17.
- `pingdotgg/t3code#24120`: streaming rebuilds the whole timeline about 20 times a second. Lesson: find and strip must not subscribe to every token (B7, B18).
- `pingdotgg/t3code#13706`: timeline jumps far up right after sending in a long thread. Lesson: find state must never move the scroll position on its own.
- T3 find depends on the DOM, so it only sees mounted rows and uses a MutationObserver to stay current (`t3code/apps/web/src/components/chat/threadFindHighlights.ts:100-110`). Lesson: match list comes from data, DOM is only for painting.
- Zeron: no find at all in code, and the rail hides under 48rem, so phone users get no navigation (`comet/crates/ui/src/rail.rs:19-21`). Lesson: give phone find (B1, phone edge case).
- Zeron issues: repo not readable via `gh` (search returned "does not exist or no permission"). Not checked.

## Hard constraints
- Server owns the match list; the browser must not need all 50,000 messages loaded to count matches (S6 and S1 first-page limits stay: 100 blocks, 256 KiB).
- No new runtime dependency over 5 KB gzipped for either feature.
- Search input is treated as text: no pattern syntax reaches SQL or the DOM (see `search-query.rs:42` "never syntax").
- Requests need the same auth as other API calls; a 401 goes through the existing unauthorized path (`useSearch` in `apps/web/src/search/use-search.ts`).
- Highlighting must not alter transcript text, copy output, or the anchor rules in S8.
- Each source file under 200 lines; one component or hook per file; names carry the domain (for example `transcript-find-*`).
- Keybinding must be rebindable like other shortcuts and must not fire inside a text field other than the composer or the bar itself.

## Acceptance checklist
- [ ] Cmd+F opens the bar with focus in a chat; Esc closes it; browser find does not open (B1).
- [ ] Count reads "n/total"; next and prev wrap; 0 matches shows "0/0" (B2).
- [ ] In the 50k-message bench chat, a match older than the loaded page is reached and shown (B3, S13).
- [ ] Highlights show in visible rows; copy and selection are unchanged (B4).
- [ ] A match inside a folded tool group opens the group and stays open (B5).
- [ ] Next starts from the viewport, order is top to bottom (B6).
- [ ] Streaming a matching word updates the total, current match stays, view does not move (B7).
- [ ] Phrase and case rules hold; a query like `"a" OR *` is plain text (B8).
- [ ] Thinking text is not matched (B9); switching chats clears the bar (B10).
- [ ] Strip appears with 2 or more turns, hidden under 48rem and on touch (B12, B14).
- [ ] Hover shows prompt and reply opening with caps (B13).
- [ ] 50k-message chat: strip has at most 400 nodes and is not one solid block (B15, S14).
- [ ] Find ticks appear on the strip (B16); setting turns the strip off (B17).
- [ ] No strip render per token while streaming (B18, S14).
- [ ] Offline, server restart, phone, two-device cases behave as listed (Edge cases).
- [ ] S13 and S14 gates pass and S1 to S8 numbers do not regress (Performance budget).

## Not verified
- Whether T3's server-side thread search returns an ordered full match list or a page of it; only the input schema was read (`t3code/packages/contracts/src/orchestrationV2.ts:3700-3716`), not the handler.
- How T3 sizes marks in long chats (cap logic in `resolveTimelineMinimapHeightStyle` not read).
- Zeron issues, and any Zeron in-chat find: GitHub access failed and nothing found in code; Zeron may have find outside the files searched.
- T3 issue bodies were skimmed only for the first lines; #10159 and #13706 details are from titles.
- S13 and S14 targets are proposals; no run has measured find or the strip on Markhor. Phone (iPhone Safari) numbers need a device run, the bench is desktop Chromium only.
- That the 5,000-hit word and 6 px grouping are the right test values; they are picked, not measured.
