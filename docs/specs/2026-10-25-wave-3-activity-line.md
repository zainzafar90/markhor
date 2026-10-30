# Wave 3: Live activity line

2026-10-25. Behaviour spec. Sources: Claude desktop app screenshot (Zain, 2026-10-25), T3 Code @e9d61252, Zeron
@4443e6b, Markhor main @18460f7.

## Goal
While a turn runs, its tail shows one live line saying what the agent is doing right now, for example "Writing out full SVG path commands…" or "Running `pnpm test`". The line also shows elapsed time and a ▸ to see a little more. Today the tail says only "Working" and the time (`apps/web/src/transcript/transcript-tail.tsx:8-61`).

## Behaviours

B1 (Must). The label comes from the newest block of the active run, checked in this order:
1. A running tool (`is_error === null`) gives a verb and a target: "Running `pnpm test`", "Editing src/app.tsx", "Reading 3 files", "Searching for `foo`", "Fetching example.com", "Updating the to-do list". The verb comes from the existing tool-name map (`apps/web/src/transcript/tool-summary.ts:7-32`). The target comes from known input fields (`command`, `file_path`/`filePath`/`path`, `pattern`, `url`) in the input preview.
2. Streaming thinking gives the latest thought: the last `**heading**` line in the thinking text if there is one, otherwise the first sentence of its last paragraph.
3. A streaming reply gives "Writing the reply".
4. Anything else gives "Working".

The label is cut to 120 characters with "…".
Source: T3 `liveWorkEntryLabel` picks a reasoning detail, then the tool name, then the command program (`t3code/apps/web/src/components/chat/MessagesTimeline.logic.ts:236-270`). `liveThoughtLine` takes the first heading or first sentence (`t3code/packages/client-runtime/src/work-log/presentation.ts:639-651`). We use the latest paragraph so the line moves on as the agent does.

B2 (Must). Elapsed time works after a reload and on a second device. The server gives the active run's start time with the chat snapshot. Today only runs seen live have a time (`apps/web/src/transcript/transcript-run-clock.ts:5`), so after a reload there is no elapsed time. The format stays `formatElapsed` (`transcript-run-clock.ts:41-56`).

B3 (Must). The line is calm:
- One line, fixed height, ellipsis. No layout shift.
- The label changes at most 4 times a second.
- Elapsed ticks once a second by writing the text node, with no React render of the tail or transcript.
- The spinner stays off under reduced motion, as today.

Source: T3 updates the timer through `textContent` once a second (`t3code/apps/web/src/components/chat/TimelineWorkGroupRows.tsx:111-130`). Markhor uses `useState` per second (`transcript-tail.tsx:8-61`).

B4 (Must). ▸ expands a small panel under the line. It shows the last 5 activity items (thought headings and tool labels, each done or running) and the last 6 lines of the current thought. Expanding never moves the scroll position when the user has scrolled up. With follow-bottom on, the bottom stays pinned (S8 rules). The choice is remembered per chat while the app is open.
Source: Claude app ▸. T3 clicks the live row to expand its work group (`TimelineWorkGroupRows.tsx:500-532`). Zeron shows the live thought's last 24 lines in the group (`comet/crates/ui/src/transcript.rs:708-748`).

B5 (Must). While the run waits on an approval or a question, the line stays hidden, as today (`transcript-tail.tsx:72-74`). The card there already says what is needed.

B6 (Must). The label is plain text taken only from the agent's own output. It is never rendered as Markdown or links. It goes through the same secret masking as the rest of the transcript.

B7 (Must). Fallbacks:
- Empty or redacted thinking, or thinking that has just started, gives the tool label or "Thinking".
- A sub-agent tool (Task) gives "Running a sub-agent: <description>".
- A tool with an unknown name gives "Using <name>".

B8 (Should). Codex reasoning summary parts reach Markhor as one stream with no break between parts (`crates/adapter-codex/src/normalize.rs:93-98`). The adapter should add a paragraph break between summary parts, so headings start on their own line.

B9 (Should). The same label shows in the browser tab title while the chat is open and the tab is hidden: "Running pnpm test · Markhor".

B10 (Later). The same label is derived on the server for sidebar rows and the attention inbox (ideas 1 and 2 in [ux ideas](../research/2026-10-25-ux-ideas-from-usage.md)), plus a short "catch me up".

## Markhor today
- Tail: a braille spinner, the literal "Working" and `Elapsed` (`transcript-tail.tsx:8-61`), hidden while awaiting (`:72-74`).
- Data already in the browser, with no server work:
  - the active run id
  - the run's blocks in order
  - per tool: `name`, `input_preview` (≤ 4 KiB, `crates/server/src/run/run-tools.rs:13`) and `is_error`
  - streamed thinking text
- Thinking streams as `run.reasoning` events folded into `rsn:` blocks (`apps/web/src/transcript/transcript-fold.ts:52-62,136-138`; `crates/contract/src/block.rs:96-98`). The server flushes every 50 ms or 2 KiB (`crates/server/src/run/run-coalesce.rs:9-10`).
- Per agent: Claude `thinking_delta` (`crates/adapter-claude/src/normalize.rs:123-125`); Codex reasoning text and summary deltas (`normalize.rs:93-98`); OpenCode reasoning parts with dedupe (`crates/adapter-opencode/src/dedupe.rs:10-30`); pi `thinking_delta` (`crates/adapter-pi/src/normalize.rs:93-97`).
- Group summaries already speak this language ("ran 3 commands", "edited 2 files", `tool-summary.ts:70-125`). The live label reuses the same map.
- Missing: the start time after a reload (B2), the label, and the ▸ panel.

## Edge cases
- Reload mid-run: label and time come back from the snapshot (B2). The label is derived from blocks already loaded.
- Two devices: each derives the same label from the same blocks, so both read the same within one flush (50 ms).
- Offline: the line freezes on the last label with the existing offline state. Elapsed keeps counting from the start time.
- Very long thinking (100 KB): only the last paragraph is scanned, never the whole text per update.
- Parallel tools: the newest running one wins. "and 2 more" shows when several run at once.
- A Bash preview is JSON-ish and may be cut at 4 KiB: the parser reads only the known fields and tolerates a cut tail. If it fails, "Running a command".
- Agents with no thinking stream (or thinking off): tool labels and "Writing the reply" still work.
- VPS vs Mac: no difference.

## Performance budget (S28)
| What | Target | How measured |
| --- | --- | --- |
| Tail renders during a stream of 100 deltas/s | ≤ 4 per second | S28: S3 stream with the render counter |
| Label derivation per update | ≤ 0.2 ms (last paragraph only) | Micro-bench in mock mode |
| S3 event to paint | unchanged (p95 ≤ 50 ms) | S3 |
| Collapsed line DOM | ≤ 6 nodes | Node count |
| Long tasks while expanded and streaming | 0 | PerformanceObserver as in S2 |

## Their bugs to avoid
- Zeron's running word is decoration. It rotates 21 flavour words ("Zeroning", "Pondering") every 7 s (`comet/crates/ui/src/transcript.rs:2336-2370`). Lesson: show real activity or plain "Working".
- T3's live-row placement is spread across a 2,400-line logic file with special cases for worktree setup, compaction and failure (`MessagesTimeline.logic.ts:1507-1540,2072-2091`). Lesson: one pure `activity-label.ts` from the last blocks, tested on its own.
- T3's thought line expects Codex-style `**Heading**` first lines (`presentation.ts:639-651`). Claude's raw thinking has none, hence our last-paragraph rule.

## Left out on purpose
Shimmer animations, flavour words, T3's compacting and worktree labels (Markhor has its own notices for those), and a server-side summary model. No extra agent turn or model call is used to make the label.

## Hard constraints
- Client-only, except B2's start time (one field in the snapshot, a contract change through the integrator) and B8 (adapter).
- The tail must not subscribe to every token. It reads the latest block on a throttle.
- Files under 200 lines: `activity-label.ts` (pure, tested per agent's tool names), `activity-line.tsx`, `activity-panel.tsx`.

## Acceptance checklist
- [ ] A running Bash tool shows "Running `<command>`"; Edit shows "Editing <path>" (B1).
- [ ] Streaming thinking shows its latest heading or sentence; the reply shows "Writing the reply" (B1).
- [ ] Elapsed is right after a reload and on a second device (B2).
- [ ] No layout shift; ≤ 4 label changes per second; the timer ticks without tail renders (B3).
- [ ] ▸ shows the last 5 items and the thought tail without moving scroll (B4).
- [ ] Hidden while awaiting (B5). Plain text only (B6). Fallbacks work for each agent (B7).
- [ ] The S28 gates pass; S3 and S8 don't regress.

## Not verified
- Whether Codex sends summary deltas with Markhor's current config, and whether Claude's thinking reaches Markhor redacted for some models.
- The Claude app's exact rule for its line (thinking summary vs tool title). It was inferred from one screenshot.
