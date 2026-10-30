# Markhor benchmark: import-todo-quick

Run 2026-10-25T14:42:11.288Z on commit `afc840d+dirty` with `pnpm bench` --quick. 0 of 67 gates failed.

Quick run: 50,000 messages per seeded chat, 20 warm switches, 500 blocks scrolled in 10 s, 5 chats streaming at 80 tokens/s for 60 s, 10 switch and reconnect cycles, 15 s offline at 20 s, 3 cold opens, 14 preloaded switches across 7 chats of 2,000 messages (300 ms hover).

## Gates

| Scenario | Gate | Target | Measured | Result |
| --- | --- | --- | --- | --- |
| S1 | Warm switch p95 | ≤ 100 ms | 28.5 ms | pass |
| S1 | First page blocks | ≤ 100 | 100 | pass |
| S1 | First page size | ≤ 256 KiB | 198.4 KiB | pass |
| S2 | Scroll FPS, average | ≥ 55 | 59.8 | pass |
| S2 | Long tasks > 50 ms, steady state | none | none | pass |
| S3 | Event → paint p95, client A | ≤ 50 ms | 16.8 ms (860 samples) | pass |
| S3 | Event → paint p95, client B | ≤ 50 ms | 34.1 ms (857 samples) | pass |
| S3 | Server RSS, max | ≤ 250 MiB | 20.4 MiB | pass |
| S3 | Client A heap growth | ≤ +16.9 MiB (16 MiB cache cap + 15%) | 5.8 → 9.6 MiB (+3.9) | pass |
| S3 | Client A heap | ≤ 250 MiB | 9.6 MiB | pass |
| S3 | Client B heap growth | ≤ +16.9 MiB (16 MiB cache cap + 15%) | 5.8 → 8.6 MiB (+2.8) | pass |
| S3 | Client B heap | ≤ 250 MiB | 8.6 MiB | pass |
| S4 | After 1 warm-up cycles heap growth | ≤ +16.9 MiB (16 MiB cache cap + 15%) | 6.3 → 7.5 MiB (+1.2) | pass |
| S4 | After 1 warm-up cycles heap | ≤ 250 MiB | 7.5 MiB | pass |
| S4 | Switch and reconnect cycles done during S3 | 10 | 10 | pass |
| S5 | Bytes on reconnect after 15 s offline | ≤ 2 × missed event bytes + 16 KiB | 535.2 KiB for 530.4 KiB missed (1.01×) | pass |
| S6 | Cold open → first painted rows, with snapshot | ≤ 400 ms | 56.2 ms (median of 3) | pass |
| S6 | Cold open → first painted rows, without snapshot | ≤ 800 ms | 89.6 ms (median of 3) | pass |
| S7 | Warm switch p95, click at frame start → painted | ≤ 16 ms | 13.3 ms (20 switches) | pass |
| S7 | Preloaded switch p95 (hover 300 ms, then click) | ≤ 50 ms | 18.8 ms (14 switches) | pass |
| S8 | Probe self-check: sees a scroll set in a later observer pass | ≥ 90% of ≥ 30 frames | 60 of 60 | pass |
| S8 | Frames off the bottom right after send (last layout pass) | 0 | 0 of 90 (worst 0 px) | pass |
| S8 | Frames off the bottom while following a stream (last layout pass) | 0 | 0 of 241 (worst 0 px) | pass |
| S8 | Every row rewraps at once while following: stays at the bottom | 0 frames off, gap ≤ 2 px after | 0 of 90 off (worst 0 px), gap after 0 px | pass |
| S8 | Newest row and Working line on screen, not overlapping, while streaming | 0 overlapping, 0 missing | 0 overlapping of 241 valid, 0 missing | pass |
| S8 | Scrolled up during a stream: a visible row holds its screen position | ≤ 1 px drift over 1 s | 0 px | pass |
| S8 | Scrolled up during a stream: stays away from the bottom | gap ≥ 250 px after 1 s | 1525 px | pass |
| S17 | Chat column with the panel open, 1400 to 700 px | ≥ 480 px beside a column, else a sheet | 0 of 21 squeezed, 0 without a panel, narrowest beside a column 484 px | pass |
| S17 | Frames off the bottom while following a stream through the sweep | 0, gap ≤ 2 px after | 0 of 377 (worst 0 px), gap after 0 px | pass |
| S17 | Pinned and idle, the window gets shorter: stays at the bottom | worst gap ≤ 2 px | 0 px | pass |
| S17 | Scrolled up, widening 700 to 1400 px: a visible row holds its place | ≤ 1 px drift, not pulled back to the bottom | 0 px over 277 frames, gap after 131 px | pass |
| S17 | Shell boxes settle in the frame of each resize | longest run of moving frames ≤ 1 | 1 (378 frames) | pass |
| S17 | Main-thread task through the sweep (Chromium trace) | ≤ 16 ms | worst 5.2 ms, 0 over of 5281 | pass |
| S17 | Panel open to first paint | ≤ 100 ms | worst 9.9 ms of 2 | pass |
| S13 | Typing stops → count painted ("turn 2", 5817/6111) | < 150 ms | 97.8 ms (8 samples) | pass |
| S13 | Same, 3-letter word ("seq", 22211/22477) | < 150 ms | 77.9 ms (8 samples) | pass |
| S13 | First find reply on the wire | < 64 KiB | 24.0 KiB | pass |
| S13 | Enter → match painted, loaded | < 100 ms | 32.3 ms (20 samples) | pass |
| S13 | Enter → match painted, page load | < 250 ms | 62.1 ms (8 samples) | pass |
| S13 | DOM nodes touched per step (not row mounting) | ≤ 40 | 2 | pass |
| S13 | Long tasks > 50 ms over the Enter run | none | none | pass |
| S13 | Scroll FPS with highlights on | ≥ 55 | 60.0 | pass |
| S13 | Long tasks while scrolling with highlights | none | none | pass |
| S14 | Chat ready → strip painted | < 50 ms | 33.8 ms (4 samples) | pass |
| S14 | Strip DOM nodes (89 marks, pitch ≥ 6.0 px) | ≤ 400, pitch ≥ 6 px | 90 | pass |
| S14 | Heap with strip vs without | ≤ +1 MiB | +0.81 MiB | pass |
| S14 | Click → turn painted, loaded | < 100 ms | 16.9 ms (4 samples) | pass |
| S14 | Click → turn painted, page load | < 250 ms | 45.8 ms (4 samples) | pass |
| S14 | Strip renders per streamed token (10 s stream) | 0 renders that change no mark | 0 idle of 0 renders | pass |
| S13 | Event → paint p95 with find open on a matching stream | ≤ 50 ms | 17.3 ms (135 samples) | pass |
| S13 | Streamed matches counted; view kept following | total grows, at bottom | 4 → 15, at bottom | pass |
| S14 | Long tasks while streaming with find and strip | none | none | pass |
| S11 | Keystroke → paint p95, menu closed, frame-aligned | ≤ 16 ms | 3.4 ms (100 samples) | pass |
| S11 | `/` → menu rows painted p95, cached list | ≤ 50 ms | 12.7 ms (20 samples) | pass |
| S11 | ArrowUp → recalled prompt painted p95, frame-aligned | ≤ 16 ms | 3.5 ms (50 samples) | pass |
| S11 | Stash save → box cleared p95, local server | ≤ 300 ms | 30.6 ms (10 samples) | pass |
| S12 | `@` query → rows p95, 100k-file repo, warm | ≤ 100 ms | 13.2 ms (50 samples) | pass |
| S12 | `@` first query → rows, cold index, worst run | ≤ 500 ms | 316.7 ms (3 runs) | pass |
| S12 | File-list requests during warm queries | 0 | 0 | pass |
| S12 | Cut results say so | a note | Searching the first 25,000 files only | pass |
| S12 | Server RSS with an `@` listing | ≤ 250 MiB | 22.3 MiB | pass |
| S15 | First page, Claude, 5000 + one 100 MB (50 rows) | ≤ 300 ms, every run | 13.2 ms worst of 5 | pass |
| S15 | First page, Codex, 5000 rollouts (50 rows) | ≤ 300 ms, every run | 27.4 ms worst of 5 | pass |
| S15 | Import the 100 MB session | ≤ 1500 ms | 71.4 ms | pass |
| S15 | Server RSS growth during that import | ≤ 64 MiB | 0.7 MiB | pass |
| S16 | Snapshot applied, 100 rows open (p95 of the 50 heaviest tasks) | ≤ 8 ms | 2.4 ms, worst 3.3 ms | pass |
| S16 | Long tasks > 50 ms while 50 snapshots land | none | none | pass |

## Other numbers

| Scenario | What | Value |
| --- | --- | --- |
| S1 | Cold open (navigation → painted) | 239.0 ms |
| S1 | Cold switch to the second chat | 16.2 ms |
| S1 | Warm switch p50 / max | 24.1 ms / 29.0 ms (20 switches) |
| S2 | Scroll run | 596 blocks of 600 loaded, 10.0 s, 16581 px/s, 599 frames |
| S3 | Event → paint p50 / max, A and B | 8.9 ms / 46.3 ms; 13.3 ms / 34.1 ms |
| S3 | Server RSS mean / samples | 18.4 MiB / 60 |
| S3 | JS heap A, B (after warm-up → end) | 5.8 MiB → 9.6 MiB; 5.8 MiB → 8.6 MiB |
| S4 | Switch p95 / reconnect p95 under load | 24.1 ms / 1298.0 ms |
| S4 | JS heap A (after warm-up → end) | 6.3 MiB → 7.5 MiB |
| S5 | Missed events / catch-up time / requests | 1288 / 118.0 ms / /v1/settings/warm-chats, /v1/events, /v1/projects, /v1/worktrees, /v1/conversations/01a17385-265a-7185-b16c-ab46371455ff/usage, /v1/conversations/01a17385-265a-7185-b16c-ab46371455ff/import |
| S6 | Cold open runs, ms (without / with snapshot) | 90, 94, 90 / 63, 46, 56 |
| S6 | Reopens whose first paint was the snapshot | 3 of 3 (phases: syncing, syncing, syncing) |
| S7 | Warm switch, frame start → painted, p50 / max | 12.5 ms / 13.6 ms |
| S7 | Preloaded switch p50 / max | 12.6 ms / 18.8 ms |
| S7 | Hovers that started the target's page load | 14 of 14 |
| S7 | Cold switch without hover, p50 / p95 (for comparison) | 27.6 ms / 35.7 ms (14 switches) |
| S8 | Painted frames where the transcript shrank | 0 of 241 (worst 0 px) |
| S13 | Count runs (ms) | 98, 90, 91, 94, 93, 94, 92, 91 |
| S13 | Enter samples loaded / page load; old-match steps without a load | 20 / 8; 0 |
| S14 | Strip first paint runs (ms) | 30, 20, 17, 34 |
| S14 | Click samples loaded / page load | 4 / 4 |
| S14 | Heap with / without strip | 5.4 / 4.6 MiB |
| S13 | Find while streaming: matches before → after | 4 → 15 |
| S11 | Blocks loaded in the typing chat | 2100 |
| S11 | Keystroke → paint raw p50 / p95 (vsync wait included) | 15.5 ms / 15.7 ms |
| S11 | ArrowUp recall raw p50 / p95 | 12.8 ms / 13.1 ms |
| S12 | Repo files / listing bytes | 100000 / 682 KiB |
| S12 | `@` warm p50 / p95 | 12.2 ms / 13.2 ms |
| S12 | `@` cold runs | 316.7 ms, 311.1 ms, 277.5 ms |
| S15 | Codex, a project with none of 5000 rollouts (reads every head) | 93.5 ms worst |
| S15 | Fixture: Claude in the project folder, 1 in 10 Codex rollouts | seeded in 976 ms; files sit in the page cache |
| S16 | Counter changes painted for 50 snapshots | 50 |

## Machine

- Chip: Apple M4 Pro, 14 cores
- RAM: 24 GiB
- OS: macOS 26.5.1 (Darwin 25.5.0)
- Chromium: 156.0.8078.4 (Playwright, headless)
- Node: v22.23.1

## Method

- **Long tasks:** `PerformanceObserver('longtask')` in the page, counted inside the S2 scroll window.
- **FPS:** `requestAnimationFrame` frames during a scripted upward scroll (`scrollTop` per frame) that crosses every preloaded block in a fixed time.
- **Event → paint:** the app exposes no SSE hook outside mock mode, so the bench wraps `fetch` for `/v1/events`, tees the body and timestamps each `run.text` chunk for the viewed chat on receipt; a `MutationObserver` on `.assistant-text` then waits one `requestAnimationFrame` plus a `MessageChannel` turn for the paint. Clients reach the server through a loopback TCP proxy.
- **Client memory:** CDP `HeapProfiler.collectGarbage`, then `Performance.getMetrics` `JSHeapUsedSize`.
- **Server RSS:** `ps -o rss=` on the `markhor` process every second.
- **Reconnect bytes:** CDP `Network.dataReceived` body bytes from going online until the client has seen the journal head; missed bytes come from an always-online reference SSE reader over the offline window. Offline = Chromium offline mode plus the proxy cutting open sockets (offline mode alone keeps streams open).
- **Cold open (S6):** a fresh browser context opens `/?c=<chat>` straight from the server (no proxy); an init script's `MutationObserver` waits for the first `.transcript-row`, then one `requestAnimationFrame` plus a `MessageChannel` turn; the time is `performance.now()` from navigation start. The same context then waits for `data-phase="ready"`, 500 ms for the IndexedDB snapshot write, and reloads: that reload is the run with a snapshot. The gate takes the median run.
- **Frame-aligned switch (S7):** the click runs inside a `requestAnimationFrame` callback (Chrome delivers input at a frame's start), then a `MessageChannel` turn waits for that frame's paint; if the chat is not painted yet (`data-phase="ready"` with rows), it waits for the next frames. This leaves out the 0–16.7 ms wait for the next vsync that the S1 click-anytime switch includes.
- **Preloaded switch (S7):** a separate server with 7 chats (more than the 5 the client keeps warm) and full 100-block newest pages. Each switch targets the least recently used chat, so it is cold: the pointer hovers its sidebar row (Playwright mouse), rests for the dwell time, then the frame-aligned click above. The same number of switches without a hover gives the cold comparison.
- **Composer keys (S11):** a capture `keydown` listener notes the dispatch time, a `MessageChannel` turn posted there marks the end of the key's handlers and render, then `requestAnimationFrame` plus a `MessageChannel` turn marks the paint. Frame-aligned = (render done − dispatch) + (paint − that frame's start), the S3 start (when JS receives the input) without the vsync wait, as S7 does. Raw runs from `event.timeStamp`: headless Chromium dispatches keys about one frame after it, on `main` too. The chat has every seeded page loaded first.
- **`@` files (S12):** a git repo of 100k tracked files; cold = a fresh server and browser, `@` to the first painted rows; warm = 50 queries, last key to rows whose listbox `data-query` matches.
