# Markhor benchmark: switch-find-20ms-after-quick

Run 2026-10-27T16:30:03.525Z on commit `dee9cb40+dirty` with `pnpm bench --quick --group phase`. 9 of 62 gates failed, 1 warned.

- Chromium: 156.0.8078.4 (Playwright, headless)
- WebKit: Playwright WebKit 27.2 (build v2370), headless, on macOS 26.5.1 (Darwin 25.5.0); not Safari, not WKWebView

Quick run: 50,000 messages per seeded chat, 20 warm switches, 500 blocks scrolled in 10 s, 5 chats streaming at 80 tokens/s for 60 s, 10 switch and reconnect cycles, 15 s offline at 20 s, 3 cold opens, 14 preloaded switches across 7 chats of 2,000 messages (300 ms hover).

## Gates

| Scenario | Gate | Class | Target | Chrome | WebKit | Ratio | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S1 | Warm switch p95 | Shared | ≤ 20 ms | 18.6 ms | 22.0 ms ✗ | 1.18× | **FAIL**: WebKit misses the absolute target |
| S1 | First page blocks | Shared | ≤ 100 | 100 | 100 | 1.00× | pass |
| S1 | First page size | Shared | ≤ 256 KiB | 199.4 KiB | 199.4 KiB | 1.00× | pass |
| S2 | Scroll FPS, average | Shared | ≥ 55 | 60.1 | 60.0 | — | pass |
| S2 | Long tasks > 50 ms, steady state | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S3 | Event → paint p95, client A | Shared | ≤ 20 ms | 16.7 ms (821 samples) | 19.0 ms (816 samples) | 1.14× | pass |
| S3 | Event → paint p95, client B | Shared | ≤ 50 ms | 28.3 ms (819 samples) | 30.0 ms (825 samples) | 1.06× | pass |
| S3 | Server RSS, max | Shared | ≤ 250 MiB | 28.7 MiB | 27.1 MiB | — | pass |
| S3 | Client A heap growth | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +17.1 MiB (16 MiB cache cap + 15%) | 7.2 → 12.0 MiB (+4.8) | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S3 | Client A heap | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ 250 MiB | 12.0 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S3 | Client B heap growth | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +17.1 MiB (16 MiB cache cap + 15%) | 7.3 → 10.7 MiB (+3.5) | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S3 | Client B heap | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ 250 MiB | 10.7 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S4 | After 1 warm-up cycles heap growth | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +17.2 MiB (16 MiB cache cap + 15%) | 7.8 → 9.3 MiB (+1.5) | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S4 | After 1 warm-up cycles heap | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ 250 MiB | 9.3 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S4 | Switch and reconnect cycles done during S3 | Shared | 10 | 10 | 10 | — | pass |
| S5 | Bytes on reconnect after 15 s offline | Shared | ≤ 2 × missed event bytes + 16 KiB | 521.5 KiB for 506.8 KiB missed (1.03×) | 526.0 KiB for 511.1 KiB missed (1.03×) | — | pass |
| S6 | Cold open → first painted rows, with snapshot | Shared | ≤ 400 ms | 66.4 ms (median of 3) | 62.0 ms (median of 3) | 0.93× | pass |
| S6 | Cold open → first painted rows, without snapshot | Shared | ≤ 800 ms | 94.2 ms (median of 3) | 117.0 ms (median of 3) | 1.24× | pass |
| S7 | Warm switch p95, click at frame start → painted | Shared | ≤ 16 ms | 9.4 ms (20 switches) | 18.0 ms (20 switches) ✗ | 1.91× | **FAIL**: WebKit misses the absolute target |
| S7 | Preloaded switch p95 (hover 300 ms, then click) | Shared | ≤ 50 ms | 22.7 ms (14 switches) | 33.0 ms (14 switches) | 1.45× | pass |
| S8 | Probe self-check: sees a scroll set in a later observer pass | Shared | ≥ 90% of ≥ 30 frames | 60 of 60 | 53 of 53 | — | pass |
| S8 | Frames off the bottom right after send (last layout pass) | Shared | 0 | 0 of 90 (worst 0 px) | 0 of 90 (worst 0 px) | — | pass |
| S8 | Frames off the bottom while following a stream (last layout pass) | Shared | 0 | 0 of 240 (worst 0 px) | 0 of 240 (worst 0 px) | — | pass |
| S8 | Every row rewraps at once while following: stays at the bottom | Shared | 0 frames off, gap ≤ 2 px after | 0 of 90 off (worst 0 px), gap after 0 px | 0 of 90 off (worst 0 px), gap after 0 px | — | pass |
| S8 | Newest row and Working line on screen, not overlapping, while streaming | Shared | 0 overlapping, 0 missing | 0 overlapping of 240 valid, 0 missing | 0 overlapping of 240 valid, 0 missing | — | pass |
| S8 | Scrolled up during a stream: a visible row holds its screen position | Shared | ≤ 1 px drift over 1 s | 0 px | 0 px | — | pass |
| S8 | Scrolled up during a stream: stays away from the bottom | Shared | gap ≥ 250 px after 1 s | 1526 px | 1526 px | — | pass |
| S17 | Chat column with the panel open, 1400 to 700 px | Shared | ≥ 480 px beside a column, else a sheet | 0 of 21 squeezed, 0 without a panel, narrowest beside a column 484 px | 0 of 21 squeezed, 0 without a panel, narrowest beside a column 484 px | — | pass |
| S17 | Frames off the bottom while following a stream through the sweep | Shared | 0, gap ≤ 2 px after | 0 of 377 (worst 0 px), gap after 0 px | 378 of 378 (worst 6750 px), gap after 7938 px ✗ | — | **FAIL**: WebKit misses the absolute target |
| S17 | Pinned and idle, the window gets shorter: stays at the bottom | Shared | worst gap ≤ 2 px | 0 px | 9248 px ✗ | — | **FAIL**: WebKit misses the absolute target |
| S17 | Scrolled up, widening 700 to 1400 px: a visible row holds its place | Shared | ≤ 1 px drift, not pulled back to the bottom | 0 px over 275 frames, gap after 131 px | 0 px over 276 frames, gap after 9108 px | — | pass |
| S17 | Shell boxes settle in the frame of each resize | Shared | longest run of moving frames ≤ 1 | 1 (378 frames) | 1 (379 frames) | — | pass |
| S17 | Main-thread task through the sweep (Chromium trace) | Engine-specific (Chrome: trace tasks; WebKit: worst rAF gap − 1 frame) | ≤ 16 ms | worst 5.8 ms, 0 over of 5640 | worst 5.3 ms, 0 over of 378 | — | pass |
| S17 | Panel open to first paint | Shared | ≤ 100 ms | worst 18.5 ms of 2 | worst 20.0 ms of 2 | 1.08× | pass |
| S13 | Typing stops → count painted ("turn 2", 5817/6111) | Shared | ≤ 150 ms | 297.7 ms (8 samples) ✗ | 357.0 ms (8 samples) ✗ | 1.20× | **FAIL**: Chrome misses the target |
| S13 | Same, 3-letter word ("seq", 22200/22464) | Shared | ≤ 150 ms | 218.9 ms (8 samples) ✗ | 359.0 ms (8 samples) ✗ | 1.64× | **FAIL**: Chrome misses the target |
| S13 | First find reply on the wire | Shared | < 64 KiB | 24.2 KiB | 24.2 KiB | — | pass |
| S13 | Enter → match painted, loaded | Shared | ≤ 20 ms | 17.1 ms (20 samples) | 31.0 ms (20 samples) ✗ | 1.81× | **FAIL**: WebKit misses the absolute target |
| S13 | Enter → match painted, page load | Shared | ≤ 250 ms | 54.9 ms (8 samples) | 68.0 ms (8 samples) | 1.24× | pass |
| S13 | DOM nodes touched per step (not row mounting) | Shared | ≤ 40 | 2 | 3 | — | pass |
| S13 | Long tasks > 50 ms over the Enter run | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S13 | Scroll FPS with highlights on | Shared | ≥ 55 | 60.1 | 59.4 | — | pass |
| S13 | Long tasks while scrolling with highlights | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | 1, longest 55.0 ms ✗ | — | **FAIL**: WebKit misses the absolute target |
| S14 | Chat ready → strip painted | Shared | ≤ 50 ms | 457.2 ms (4 samples) ✗ | 590.0 ms (4 samples) ✗ | 1.29× | **FAIL**: Chrome misses the target |
| S14 | Strip DOM nodes (89 marks, pitch ≥ 6.0 px) | Shared | ≤ 400, pitch ≥ 6 px | 90 | 90 | — | pass |
| S14 | Heap with strip vs without | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +1 MiB | -0.25 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S14 | Click → turn painted, loaded | Shared | ≤ 100 ms | 25.7 ms (4 samples) | 18.0 ms (4 samples) | 0.70× | pass |
| S14 | Click → turn painted, page load | Shared | ≤ 250 ms | 43.2 ms (4 samples) | 88.0 ms (4 samples) | 2.04× | **WARN**: ratio above 1.5× |
| S14 | Strip renders per streamed token (10 s stream) | Shared | 0 renders that change no mark | 0 idle of 0 renders | 0 idle of 0 renders | — | pass |
| S21 | Bookmark click → strip mark painted | Shared | ≤ 100 ms | 43.8 ms (4 samples) | 51.0 ms (4 samples) | 1.16× | pass |
| S21 | Message-row renders per streamed token (10 s stream) | Shared | 0 renders that change no time label | 0 idle of 1 renders | 0 idle of 1 renders | — | pass |
| S13 | Event → paint p95 with find open on a matching stream | Shared | ≤ 50 ms | 16.5 ms (134 samples) | 20.0 ms (132 samples) | 1.21× | pass |
| S13 | Streamed matches counted; view kept following | Shared | total grows, at bottom | 4 → 15, at bottom | 4 → 15, at bottom | — | pass |
| S14 | Long tasks while streaming with find and strip | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S4 | Proxy cut → connected again p95, under load | Shared | ≤ 30000 ms | 1296.0 ms (10 cycles) | 1347.0 ms (10 cycles) | 1.04× | pass |
| S6 | Reopens whose first paint was the IndexedDB snapshot | Engine-specific (one-time WebKit check) | ≥ 1 of the runs | WebKit only | 3 of 3 (phases: syncing, syncing, syncing) | — | pass |
| S3 | Client A WebContent footprint, warm-up and end of 5 streams | Engine-specific (WebContent process footprint, stands in for JS heap) | ≤ 700 MiB | WebKit only | 304.8 MiB (137.0 MiB → 304.8 MiB) | — | pass |
| S3 | Client B WebContent footprint, warm-up and end of 5 streams | Engine-specific (WebContent process footprint, stands in for JS heap) | ≤ 700 MiB | WebKit only | 259.8 MiB (140.3 MiB → 259.8 MiB) | — | pass |
| S4 | WebContent footprint growth after 10 cycles | Engine-specific (WebContent process footprint, stands in for JS heap) | ≤ +35 MiB | WebKit only | 143.1 MiB → 155.4 MiB (+12.3 MiB) | — | pass |
| B8 | Platform features: color-mix, :has(), dvh, module worker, IndexedDB, ResizeObserver | Engine-specific (one-time WebKit check) | all present | WebKit only | 6 of 6 | — | pass |
| B8 | WebContent killed mid-stream: the reopen paints and reconnects | Engine-specific (one-time WebKit check) | ≤ 400 ms, connected | WebKit only | 115.0 ms (ready), connected | — | pass |
| B8 | Chrome A and WebKit B on one chat: both paint the stream, same text | Engine-specific (one-time WebKit check) | both paint, same text | WebKit only | 49 / 49 paints, same text | — | pass |

## Other numbers

| Scenario | What | Chrome | WebKit |
| --- | --- | --- | --- |
| S1 | Cold open (navigation → painted) | 212.1 ms | 190.0 ms |
| S1 | Cold switch to the second chat | 16.7 ms | 30.0 ms |
| S1 | Warm switch p50 / max | 15.9 ms / 20.2 ms (20 switches) | 17.0 ms / 22.0 ms (20 switches) |
| S2 | Scroll run | 596 blocks of 600 loaded, 10.0 s, 14144 px/s, 602 frames | 596 blocks of 600 loaded, 10.0 s, 14469 px/s, 601 frames |
| S3 | Event → paint p50 / max, A and B | 8.5 ms / 48.6 ms; 13.0 ms / 28.3 ms | 10.0 ms / 46.0 ms; 15.0 ms / 31.0 ms |
| S3 | Server RSS mean / samples | 27.1 MiB / 60 | 25.5 MiB / 60 |
| S3 | JS heap A, B (after warm-up → end) | 7.2 MiB → 12.0 MiB; 7.3 MiB → 10.7 MiB | 137.0 MiB → 304.8 MiB; 140.3 MiB → 259.8 MiB (WebContent footprint) |
| S4 | Switch p95 / reconnect p95 under load | 25.8 ms / 1296.0 ms | 30.0 ms / 1347.0 ms |
| S4 | JS heap A (after warm-up → end) | 7.8 MiB → 9.3 MiB | 143.1 MiB → 155.4 MiB (WebContent footprint) |
| S5 | Missed events / catch-up time / requests | 1226 / 103.0 ms / /v1/peers, /v1/projects, /v1/worktrees, /v1/chat-groups, /v1/conversations/01a17e36-1673-7a12-a99b-ec83fc7818b9/import, /v1/conversations/01a17e36-1673-7a12-a99b-ec83fc7818b9/usage, /v1/events | 1237 / 137.0 ms / /v1/conversations/01a17e37-97f5-74ce-9e3e-9b0fb1498ea7/import, /v1/projects, /v1/conversations/01a17e37-97f5-74ce-9e3e-9b0fb1498ea7/usage, /v1/peers, /v1/events, /v1/worktrees, /v1/chat-groups |
| S6 | Cold open runs, ms (without / with snapshot) | 105, 93, 94 / 60, 69, 66 | 126, 111, 117 / 62, 69, 60 |
| S6 | Reopens whose first paint was the snapshot | 3 of 3 (phases: syncing, syncing, syncing) | 3 of 3 (phases: syncing, syncing, syncing) |
| S7 | Warm switch, frame start → painted, p50 / max | 8.7 ms / 9.4 ms | 15.0 ms / 21.0 ms |
| S7 | Preloaded switch p50 / max | 16.4 ms / 22.7 ms | 27.0 ms / 33.0 ms |
| S7 | Hovers that started the target's page load | 14 of 14 | 14 of 14 |
| S7 | Cold switch without hover, p50 / p95 (for comparison) | 18.0 ms / 19.5 ms (14 switches) | 16.0 ms / 18.0 ms (14 switches) |
| S8 | Painted frames where the transcript shrank | 0 of 240 (worst 0 px) | 0 of 240 (worst 0 px) |
| S13 | Count runs (ms) | 129, 129, 112, 127, 129, 127, 298, 261 | 134, 117, 203, 123, 119, 120, 121, 357 |
| S13 | Loaded-rows count runs (ms) | 14, 14, 14, 14, 14, 13, 15, 14 | 35, 34, 35, 37, 36, 38, 36, 38 |
| S13 | Enter samples loaded / page load; old-match steps without a load | 20 / 8; 0 | 20 / 8; 0 |
| S14 | Strip first paint runs (ms) | 457, 150, 150, 63 | 590, 154, 135, 151 |
| S14 | Click samples loaded / page load | 4 / 4 | 4 / 4 |
| S14 | Heap with / without strip | 6.3 / 6.6 MiB | 153.9 / 153.9 MiB (WebContent footprint) |
| S13 | Find while streaming: matches before → after | 4 → 15 | 4 → 15 |
| S5 | Reconnect bytes, CDP body count (cross-check of the proxy) | 511.5 KiB | n/a on webkit |

## Machine

- Chip: Apple M4 Pro, 14 cores
- RAM: 24 GiB
- OS: macOS 26.5.1 (Darwin 25.5.0)
- Node: v22.23.1

## Method

- **Long tasks:** `PerformanceObserver('longtask')` in the page, counted inside the S2 scroll window.
- **FPS:** `requestAnimationFrame` frames during a scripted upward scroll (`scrollTop` per frame) that crosses every preloaded block in a fixed time.
- **Event → paint:** the app exposes no SSE hook outside mock mode, so the bench wraps `fetch` for `/v1/events`, tees the body and timestamps each `run.text` chunk for the viewed chat on receipt; a `MutationObserver` on `.assistant-text` then waits one `requestAnimationFrame` plus a `MessageChannel` turn for the paint. Clients reach the server through a loopback TCP proxy.
- **Client memory:** CDP `HeapProfiler.collectGarbage`, then `Performance.getMetrics` `JSHeapUsedSize`.
- **Server RSS:** `ps -o rss=` on the `markhor` process every second.
- **Reconnect bytes:** CDP `Network.dataReceived` body bytes from going online until the client has seen the journal head; missed bytes come from an always-online reference SSE reader over the offline window. Offline = Chromium offline mode plus the proxy cutting open sockets (offline mode alone keeps streams open).
- **Cold open (S6):** a fresh browser context opens `/?c=<chat>` straight from the server (no proxy); an init script's `MutationObserver` waits for the first `.transcript-row`, then one `requestAnimationFrame` plus a `MessageChannel` turn; the time is `performance.now()` from navigation start. The same context then waits for `data-phase="ready"`, 500 ms for the IndexedDB snapshot write, and reloads: that reload is the run with a snapshot. The gate takes the median run. Whether the reopen painted from the snapshot is checked in separate runs through the loopback proxy with 80 ms added to each request, a phone's round trip: on bare localhost the network answers before WebKit's IndexedDB read and always paints first.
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
