# Markhor benchmark: webkit-gate

Run 2026-10-25T15:04:01.694Z on commit `acf42ae` with `pnpm bench` --quick. 2 of 75 gates failed, 4 warned.

- Chromium: 156.0.8078.4 (Playwright, headless)
- WebKit: Playwright WebKit 27.2 (build v2370), headless, on macOS 26.5.1 (Darwin 25.5.0); not Safari, not WKWebView

Quick run: 50,000 messages per seeded chat, 20 warm switches, 500 blocks scrolled in 10 s, 5 chats streaming at 80 tokens/s for 60 s, 10 switch and reconnect cycles, 15 s offline at 20 s, 3 cold opens, 14 preloaded switches across 7 chats of 2,000 messages (300 ms hover).

## Gates

| Scenario | Gate | Class | Target | Chrome | WebKit | Ratio | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S1 | Warm switch p95 | Shared | ≤ 100 ms | 27.2 ms | 44.0 ms | 1.62× | **WARN**: ratio above 1.5× |
| S1 | First page blocks | Shared | ≤ 100 | 100 | 100 | 1.00× | pass |
| S1 | First page size | Shared | ≤ 256 KiB | 194.5 KiB | 194.5 KiB | 1.00× | pass |
| S2 | Scroll FPS, average | Shared | ≥ 55 | 60.1 | 60.0 | — | pass |
| S2 | Long tasks > 50 ms, steady state | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S3 | Event → paint p95, client A | Shared | ≤ 50 ms | 17.0 ms (829 samples) | 19.0 ms (831 samples) | 1.12× | pass |
| S3 | Event → paint p95, client B | Shared | ≤ 50 ms | 30.1 ms (836 samples) | 19.0 ms (826 samples) | 0.63× | pass |
| S3 | Server RSS, max | Shared | ≤ 250 MiB | 22.0 MiB | 21.6 MiB | — | pass |
| S3 | Client A heap growth | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +16.9 MiB (16 MiB cache cap + 15%) | 5.8 → 9.6 MiB (+3.8) | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S3 | Client A heap | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ 250 MiB | 9.6 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S3 | Client B heap growth | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +16.9 MiB (16 MiB cache cap + 15%) | 5.8 → 8.5 MiB (+2.8) | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S3 | Client B heap | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ 250 MiB | 8.5 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S4 | After 1 warm-up cycles heap growth | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +16.9 MiB (16 MiB cache cap + 15%) | 6.3 → 7.5 MiB (+1.2) | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S4 | After 1 warm-up cycles heap | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ 250 MiB | 7.5 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S4 | Switch and reconnect cycles done during S3 | Shared | 10 | 10 | 10 | — | pass |
| S5 | Bytes on reconnect after 15 s offline | Shared | ≤ 2 × missed event bytes + 16 KiB | 531.6 KiB for 513.3 KiB missed (1.04×) | 535.1 KiB for 513.0 KiB missed (1.04×) | — | pass |
| S6 | Cold open → first painted rows, with snapshot | Shared | ≤ 400 ms | 39.6 ms (median of 3) | 70.0 ms (median of 3) | 1.77× | **WARN**: ratio above 1.5× |
| S6 | Cold open → first painted rows, without snapshot | Shared | ≤ 800 ms | 87.0 ms (median of 3) | 114.0 ms (median of 3) | 1.31× | pass |
| S7 | Warm switch p95, click at frame start → painted | Shared | ≤ 16 ms | 13.3 ms (20 switches) | 42.0 ms (20 switches) ✗ | 3.16× | **FAIL**: WebKit misses the absolute target |
| S7 | Preloaded switch p95 (hover 300 ms, then click) | Shared | ≤ 50 ms | 14.6 ms (14 switches) | 27.0 ms (14 switches) | 1.85× | **WARN**: ratio above 1.5× |
| S8 | Probe self-check: sees a scroll set in a later observer pass | Shared | ≥ 90% of ≥ 30 frames | 60 of 60 | 50 of 50 | — | pass |
| S8 | Frames off the bottom right after send (last layout pass) | Shared | 0 | 0 of 90 (worst 0 px) | 0 of 90 (worst 0 px) | — | pass |
| S8 | Frames off the bottom while following a stream (last layout pass) | Shared | 0 | 0 of 240 (worst 0 px) | 0 of 240 (worst 0 px) | — | pass |
| S8 | Every row rewraps at once while following: stays at the bottom | Shared | 0 frames off, gap ≤ 2 px after | 0 of 90 off (worst 0 px), gap after 0 px | 0 of 90 off (worst 0 px), gap after 0 px | — | pass |
| S8 | Newest row and Working line on screen, not overlapping, while streaming | Shared | 0 overlapping, 0 missing | 0 overlapping of 240 valid, 0 missing | 0 overlapping of 240 valid, 0 missing | — | pass |
| S8 | Scrolled up during a stream: a visible row holds its screen position | Shared | ≤ 1 px drift over 1 s | 0 px | 0 px | — | pass |
| S8 | Scrolled up during a stream: stays away from the bottom | Shared | gap ≥ 250 px after 1 s | 1502 px | 1502 px | — | pass |
| S17 | Chat column with the panel open, 1400 to 700 px | Shared | ≥ 480 px beside a column, else a sheet | 0 of 21 squeezed, 0 without a panel, narrowest beside a column 484 px | 0 of 21 squeezed, 0 without a panel, narrowest beside a column 484 px | — | pass |
| S17 | Frames off the bottom while following a stream through the sweep | Shared | 0, gap ≤ 2 px after | 0 of 376 (worst 0 px), gap after 0 px | 0 of 378 (worst 0 px), gap after 0 px | — | pass |
| S17 | Pinned and idle, the window gets shorter: stays at the bottom | Shared | worst gap ≤ 2 px | 0 px | 0 px | — | pass |
| S17 | Scrolled up, widening 700 to 1400 px: a visible row holds its place | Shared | ≤ 1 px drift, not pulled back to the bottom | 0 px over 275 frames, gap after 131 px | 0 px over 267 frames, gap after 131 px | — | pass |
| S17 | Shell boxes settle in the frame of each resize | Shared | longest run of moving frames ≤ 1 | 1 (377 frames) | 1 (379 frames) | — | pass |
| S17 | Main-thread task through the sweep (Chromium trace) | Engine-specific (Chrome: trace tasks; WebKit: worst rAF gap − 1 frame) | ≤ 16 ms | worst 5.0 ms, 0 over of 5893 | worst 13.3 ms, 0 over of 379 | — | pass |
| S17 | Panel open to first paint | Shared | ≤ 100 ms | worst 18.0 ms of 2 | worst 17.0 ms of 2 | 0.94× | pass |
| S13 | Typing stops → count painted ("turn 2", 5817/6111) | Shared | < 150 ms | 111.7 ms (8 samples) | 107.0 ms (8 samples) | 0.96× | pass |
| S13 | Same, 3-letter word ("seq", 22167/22434) | Shared | < 150 ms | 77.2 ms (8 samples) | 90.0 ms (8 samples) | 1.17× | pass |
| S13 | First find reply on the wire | Shared | < 64 KiB | 24.2 KiB | 24.2 KiB | — | pass |
| S13 | Enter → match painted, loaded | Shared | < 100 ms | 32.5 ms (20 samples) | 39.0 ms (20 samples) | 1.20× | pass |
| S13 | Enter → match painted, page load | Shared | < 250 ms | 62.0 ms (8 samples) | 88.0 ms (8 samples) | 1.42× | pass |
| S13 | DOM nodes touched per step (not row mounting) | Shared | ≤ 40 | 2 | 2 | — | pass |
| S13 | Long tasks > 50 ms over the Enter run | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S13 | Scroll FPS with highlights on | Shared | ≥ 55 | 60.1 | 59.9 | — | pass |
| S13 | Long tasks while scrolling with highlights | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S14 | Chat ready → strip painted | Shared | < 50 ms | 29.4 ms (4 samples) | 35.0 ms (4 samples) | 1.19× | pass |
| S14 | Strip DOM nodes (89 marks, pitch ≥ 6.0 px) | Shared | ≤ 400, pitch ≥ 6 px | 90 | 90 | — | pass |
| S14 | Heap with strip vs without | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +1 MiB | +0.32 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S14 | Click → turn painted, loaded | Shared | < 100 ms | 17.3 ms (4 samples) | 19.0 ms (4 samples) | 1.10× | pass |
| S14 | Click → turn painted, page load | Shared | < 250 ms | 44.1 ms (4 samples) | 68.0 ms (4 samples) | 1.54× | **WARN**: ratio above 1.5× |
| S14 | Strip renders per streamed token (10 s stream) | Shared | 0 renders that change no mark | 0 idle of 0 renders | 0 idle of 0 renders | — | pass |
| S13 | Event → paint p95 with find open on a matching stream | Shared | ≤ 50 ms | 16.9 ms (135 samples) | 18.0 ms (135 samples) | 1.07× | pass |
| S13 | Streamed matches counted; view kept following | Shared | total grows, at bottom | 4 → 15, at bottom | 4 → 15, at bottom | — | pass |
| S14 | Long tasks while streaming with find and strip | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S4 | Proxy cut → connected again p95, under load | Shared | ≤ 30000 ms | 1292.0 ms (10 cycles) | 1398.0 ms (10 cycles) | 1.08× | pass |
| S6 | Reopens whose first paint was the IndexedDB snapshot | Engine-specific (one-time WebKit check) | ≥ 1 of the runs | WebKit only | 0 of 3 (phases: ready, ready, ready) ✗ | — | **FAIL**: WebKit misses the absolute target |
| S3 | Client A WebContent footprint, warm-up and end of 5 streams | Engine-specific (WebContent process footprint, stands in for JS heap) | ≤ 700 MiB | WebKit only | 269.0 MiB (114.4 MiB → 269.0 MiB) | — | pass |
| S3 | Client B WebContent footprint, warm-up and end of 5 streams | Engine-specific (WebContent process footprint, stands in for JS heap) | ≤ 700 MiB | WebKit only | 239.5 MiB (116.8 MiB → 239.5 MiB) | — | pass |
| S4 | WebContent footprint growth after 10 cycles | Engine-specific (WebContent process footprint, stands in for JS heap) | ≤ +35 MiB | WebKit only | 125.4 MiB → 133.3 MiB (+7.9 MiB) | — | pass |
| B8 | Platform features: color-mix, :has(), dvh, module worker, IndexedDB, ResizeObserver | Engine-specific (one-time WebKit check) | all present | WebKit only | 6 of 6 | — | pass |
| B8 | WebContent killed mid-stream: the reopen paints and reconnects | Engine-specific (one-time WebKit check) | ≤ 400 ms, connected | WebKit only | 103.0 ms (ready), connected | — | pass |
| B8 | Chrome A and WebKit B on one chat: both paint the stream, same text | Engine-specific (one-time WebKit check) | both paint, same text | WebKit only | 51 / 51 paints, same text | — | pass |
| S15 | First page, Claude, 5000 + one 100 MB (50 rows) | Shared | ≤ 300 ms, every run | 15.0 ms worst of 5 | 15.0 ms worst of 5 | — | pass |
| S15 | First page, Codex, 5000 rollouts (50 rows) | Shared | ≤ 300 ms, every run | 37.2 ms worst of 5 | 37.2 ms worst of 5 | — | pass |
| S15 | Import the 100 MB session | Shared | ≤ 1500 ms | 76.2 ms | 76.2 ms | — | pass |
| S15 | Server RSS growth during that import | Shared | ≤ 64 MiB | 0.5 MiB | 0.5 MiB | — | pass |
| S16 | Snapshot applied, 100 rows open (p95 of the 50 heaviest tasks) | Engine-specific (Chrome: trace tasks; WebKit: rAF gaps − 1 frame) | ≤ 8 ms | 2.2 ms, worst 3.3 ms | 3.3 ms, worst 10.3 ms | — | pass |
| S16 | Long tasks > 50 ms while 50 snapshots land | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S11 | Keystroke → paint p95, menu closed, frame-aligned | Shared | ≤ 16 ms | 3.3 ms (100 samples) | 3.0 ms (100 samples) | 0.91× | pass |
| S11 | `/` → menu rows painted p95, cached list | Shared | ≤ 50 ms | 14.1 ms (20 samples) | 12.0 ms (20 samples) | 0.85× | pass |
| S11 | ArrowUp → recalled prompt painted p95, frame-aligned | Shared | ≤ 16 ms | 3.5 ms (50 samples) | 3.0 ms (50 samples) | 0.86× | pass |
| S11 | Stash save → box cleared p95, local server | Shared | ≤ 300 ms | 31.4 ms (10 samples) | 13.0 ms (10 samples) | 0.41× | pass |
| S12 | `@` query → rows p95, 100k-file repo, warm | Shared | ≤ 100 ms | 13.1 ms (50 samples) | 14.0 ms (50 samples) | 1.07× | pass |
| S12 | `@` first query → rows, cold index, worst run | Shared | ≤ 500 ms | 326.3 ms (3 runs) | 306.0 ms (3 runs) | 0.94× | pass |
| S12 | File-list requests during warm queries | Shared | 0 | 0 | 0 | — | pass |
| S12 | Cut results say so | Shared | a note | Searching the first 25,000 files only | Searching the first 25,000 files only | — | pass |
| S12 | Server RSS with an `@` listing | Shared | ≤ 250 MiB | 22.9 MiB | 23.0 MiB | — | pass |

## Other numbers

| Scenario | What | Chrome | WebKit |
| --- | --- | --- | --- |
| S1 | Cold open (navigation → painted) | 108.0 ms | 221.0 ms |
| S1 | Cold switch to the second chat | 19.0 ms | 26.0 ms |
| S1 | Warm switch p50 / max | 22.6 ms / 29.4 ms (20 switches) | 42.0 ms / 51.0 ms (20 switches) |
| S2 | Scroll run | 596 blocks of 600 loaded, 10.0 s, 16573 px/s, 602 frames | 529 blocks of 600 loaded, 10.0 s, 15165 px/s, 601 frames |
| S3 | Event → paint p50 / max, A and B | 8.9 ms / 34.0 ms; 13.5 ms / 30.1 ms | 11.0 ms / 39.0 ms; 15.0 ms / 31.0 ms |
| S3 | Server RSS mean / samples | 19.6 MiB / 60 | 19.9 MiB / 60 |
| S3 | JS heap A, B (after warm-up → end) | 5.8 MiB → 9.6 MiB; 5.8 MiB → 8.5 MiB | 114.4 MiB → 269.0 MiB; 116.8 MiB → 239.5 MiB (WebContent footprint) |
| S4 | Switch p95 / reconnect p95 under load | 20.2 ms / 1292.0 ms | 48.0 ms / 1398.0 ms |
| S4 | JS heap A (after warm-up → end) | 6.3 MiB → 7.5 MiB | 125.4 MiB → 133.3 MiB (WebContent footprint) |
| S5 | Missed events / catch-up time / requests | 1243 / 106.0 ms / /v1/peers, /v1/conversations, /v1/projects, /v1/settings/warm-chats, /v1/worktrees, /v1/conversations/01a1739a-708d-7d0d-b40b-e504f94b95ec/import, /v1/conversations/01a1739a-708d-7d0d-b40b-e504f94b95ec/usage, /v1/events | 1242 / 104.0 ms / /v1/peers, /v1/conversations, /v1/settings/warm-chats, /v1/conversations/01a1739b-f460-7fc5-9ca0-65b204495008/import, /v1/projects, /v1/conversations/01a1739b-f460-7fc5-9ca0-65b204495008/usage, /v1/worktrees, /v1/events |
| S6 | Cold open runs, ms (without / with snapshot) | 87, 87, 87 / 35, 40, 51 | 106, 116, 114 / 66, 76, 70 |
| S6 | Reopens whose first paint was the snapshot | 3 of 3 (phases: syncing, syncing, syncing) | 0 of 3 (phases: ready, ready, ready) |
| S7 | Warm switch, frame start → painted, p50 / max | 12.7 ms / 13.4 ms | 23.0 ms / 44.0 ms |
| S7 | Preloaded switch p50 / max | 13.2 ms / 14.6 ms | 24.0 ms / 27.0 ms |
| S7 | Hovers that started the target's page load | 14 of 14 | 14 of 14 |
| S7 | Cold switch without hover, p50 / p95 (for comparison) | 27.1 ms / 27.6 ms (14 switches) | 44.0 ms / 47.0 ms (14 switches) |
| S8 | Painted frames where the transcript shrank | 0 of 240 (worst 0 px) | 0 of 240 (worst 0 px) |
| S13 | Count runs (ms) | 112, 91, 109, 102, 106, 95, 90, 88 | 101, 91, 96, 105, 104, 100, 107, 101 |
| S13 | Enter samples loaded / page load; old-match steps without a load | 20 / 8; 0 | 20 / 8; 0 |
| S14 | Strip first paint runs (ms) | 29, 17, 17, 12 | 35, 29, 28, 35 |
| S14 | Click samples loaded / page load | 4 / 4 | 4 / 4 |
| S14 | Heap with / without strip | 4.9 / 4.6 MiB | 162.1 / 125.7 MiB (WebContent footprint) |
| S13 | Find while streaming: matches before → after | 4 → 15 | 4 → 15 |
| S5 | Reconnect bytes, CDP body count (cross-check of the proxy) | 521.2 KiB | n/a on webkit |
| S15 | Codex, a project with none of 5000 rollouts (reads every head) | 136.0 ms worst | 136.0 ms worst |
| S15 | Fixture: Claude in the project folder, 1 in 10 Codex rollouts | seeded in 1207 ms; files sit in the page cache | seeded in 1207 ms; files sit in the page cache |
| S16 | Counter changes painted for 50 snapshots | 50 | 50 |
| S11 | Blocks loaded in the typing chat | 2100 | 2100 |
| S11 | Keystroke → paint raw p50 / p95 (vsync wait included) | 15.5 ms / 17.5 ms | 15.0 ms / 17.0 ms |
| S11 | ArrowUp recall raw p50 / p95 | 12.6 ms / 14.4 ms | 10.0 ms / 12.0 ms |
| S12 | Repo files / listing bytes | 100000 / 684 KiB | 100000 / 650 KiB |
| S12 | `@` warm p50 / p95 | 12.5 ms / 13.1 ms | 11.0 ms / 14.0 ms |
| S12 | `@` cold runs | 326.3 ms, 265.1 ms, 264.2 ms | 306.0 ms, 258.0 ms, 304.0 ms |

## Machine

- Chip: Apple M4 Pro, 14 cores
- RAM: 24 GiB
- OS: macOS 26.5.1 (Darwin 25.5.0)
- Chromium: 156.0.8078.4 (Playwright, headless)
- WebKit: Playwright WebKit 27.2 (build v2370), headless, on macOS 26.5.1 (Darwin 25.5.0); not Safari, not WKWebView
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
- **Engines:** every group seeds and starts one server, then runs Chromium and then WebKit against it with identical sizes, so WebKit meets a warmer server. Gates pair by position; the ratio is WebKit's gate value over Chrome's (p95 or median, as the gate states). Timing gates (ms targets) warn above 1.5× and fail above 2.5× even when the absolute target holds; functional gates are absolute on both; S1 first-page numbers must be equal. A gate missing on either engine fails.
- **Reconnect and wire bytes:** counted in the loopback proxy (server → browser wire bytes, headers and chunk framing included) on both engines; Chromium's CDP body count is kept as a note.
- **WebKit memory:** `footprint` of the page's WebContent process (no CDP, no `performance.memory`, no forced GC); the JS heap gates are n/a on WebKit (allowlisted) and footprint gates stand in.
- **WebKit long tasks:** no Long Tasks API, so a `requestAnimationFrame` gap over 50 ms counts as one; S17's trace becomes the worst rAF gap minus one frame. WebKit's clock is coarsened to 1 ms.
- **S7 on WebKit:** the click is a script `click()` inside a `requestAnimationFrame` callback on both engines, so the frame-start assumption does not depend on how the engine delivers real input.
- **B8 checks (WebKit rows):** platform features in a routed page, a `SIGKILL` of the page's WebContent process mid-stream then a reopen in the same context, and a Chrome A + WebKit B pair on one chat.
- **WebKit build:** Playwright's WebKit (MiniBrowser), headless. Not Safari, not WKWebView; no iOS memory limits, touch momentum or on-screen keyboard.
