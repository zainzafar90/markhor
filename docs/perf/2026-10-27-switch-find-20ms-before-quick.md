# Markhor benchmark: base-main

Run 2026-10-27T13:39:10.939Z on commit `97c4381f+dirty` with `pnpm bench --quick --group phase`. 7 of 62 gates failed, 2 warned.

- Chromium: 156.0.8078.4 (Playwright, headless)
- WebKit: Playwright WebKit 27.2 (build v2370), headless, on macOS 26.5.1 (Darwin 25.5.0); not Safari, not WKWebView

Quick run: 50,000 messages per seeded chat, 20 warm switches, 500 blocks scrolled in 10 s, 5 chats streaming at 80 tokens/s for 60 s, 10 switch and reconnect cycles, 15 s offline at 20 s, 3 cold opens, 14 preloaded switches across 7 chats of 2,000 messages (300 ms hover).

## Gates

| Scenario | Gate | Class | Target | Chrome | WebKit | Ratio | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S1 | Warm switch p95 | Shared | ≤ 100 ms | 40.7 ms | 71.0 ms | 1.74× | **WARN**: ratio above 1.5× |
| S1 | First page blocks | Shared | ≤ 100 | 100 | 100 | 1.00× | pass |
| S1 | First page size | Shared | ≤ 256 KiB | 197.0 KiB | 197.0 KiB | 1.00× | pass |
| S2 | Scroll FPS, average | Shared | ≥ 55 | 60.1 | 60.1 | — | pass |
| S2 | Long tasks > 50 ms, steady state | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S3 | Event → paint p95, client A | Shared | ≤ 50 ms | 16.6 ms (817 samples) | 18.0 ms (812 samples) | 1.08× | pass |
| S3 | Event → paint p95, client B | Shared | ≤ 50 ms | 26.6 ms (820 samples) | 17.0 ms (825 samples) | 0.64× | pass |
| S3 | Server RSS, max | Shared | ≤ 250 MiB | 28.4 MiB | 28.8 MiB | — | pass |
| S3 | Client A heap growth | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +17.1 MiB (16 MiB cache cap + 15%) | 7.2 → 12.1 MiB (+4.9) | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S3 | Client A heap | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ 250 MiB | 12.1 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S3 | Client B heap growth | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +17.1 MiB (16 MiB cache cap + 15%) | 7.3 → 10.7 MiB (+3.4) | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S3 | Client B heap | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ 250 MiB | 10.7 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S4 | After 1 warm-up cycles heap growth | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +17.2 MiB (16 MiB cache cap + 15%) | 7.9 → 9.4 MiB (+1.5) | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S4 | After 1 warm-up cycles heap | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ 250 MiB | 9.4 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S4 | Switch and reconnect cycles done during S3 | Shared | 10 | 10 | 10 | — | pass |
| S5 | Bytes on reconnect after 15 s offline | Shared | ≤ 2 × missed event bytes + 16 KiB | 524.6 KiB for 506.2 KiB missed (1.04×) | 528.7 KiB for 506.4 KiB missed (1.04×) | — | pass |
| S6 | Cold open → first painted rows, with snapshot | Shared | ≤ 400 ms | 71.3 ms (median of 3) | 83.0 ms (median of 3) | 1.16× | pass |
| S6 | Cold open → first painted rows, without snapshot | Shared | ≤ 800 ms | 108.6 ms (median of 3) | 128.0 ms (median of 3) | 1.18× | pass |
| S7 | Warm switch p95, click at frame start → painted | Shared | ≤ 16 ms | 18.5 ms (20 switches) ✗ | 61.0 ms (20 switches) ✗ | 3.30× | **FAIL**: Chrome misses the target |
| S7 | Preloaded switch p95 (hover 300 ms, then click) | Shared | ≤ 50 ms | 32.8 ms (14 switches) | 52.0 ms (14 switches) ✗ | 1.59× | **FAIL**: WebKit misses the absolute target |
| S8 | Probe self-check: sees a scroll set in a later observer pass | Shared | ≥ 90% of ≥ 30 frames | 60 of 60 | 52 of 52 | — | pass |
| S8 | Frames off the bottom right after send (last layout pass) | Shared | 0 | 0 of 90 (worst 0 px) | 0 of 90 (worst 0 px) | — | pass |
| S8 | Frames off the bottom while following a stream (last layout pass) | Shared | 0 | 0 of 240 (worst 0 px) | 0 of 240 (worst 0 px) | — | pass |
| S8 | Every row rewraps at once while following: stays at the bottom | Shared | 0 frames off, gap ≤ 2 px after | 0 of 90 off (worst 0 px), gap after 0 px | 0 of 90 off (worst 0 px), gap after 0 px | — | pass |
| S8 | Newest row and Working line on screen, not overlapping, while streaming | Shared | 0 overlapping, 0 missing | 0 overlapping of 240 valid, 0 missing | 0 overlapping of 240 valid, 0 missing | — | pass |
| S8 | Scrolled up during a stream: a visible row holds its screen position | Shared | ≤ 1 px drift over 1 s | 0 px | 0 px | — | pass |
| S8 | Scrolled up during a stream: stays away from the bottom | Shared | gap ≥ 250 px after 1 s | 1504 px | 1526 px | — | pass |
| S17 | Chat column with the panel open, 1400 to 700 px | Shared | ≥ 480 px beside a column, else a sheet | 0 of 21 squeezed, 0 without a panel, narrowest beside a column 484 px | 0 of 21 squeezed, 0 without a panel, narrowest beside a column 484 px | — | pass |
| S17 | Frames off the bottom while following a stream through the sweep | Shared | 0, gap ≤ 2 px after | 0 of 379 (worst 0 px), gap after 0 px | 378 of 378 (worst 6750 px), gap after 7916 px ✗ | — | **FAIL**: WebKit misses the absolute target |
| S17 | Pinned and idle, the window gets shorter: stays at the bottom | Shared | worst gap ≤ 2 px | 0 px | 9248 px ✗ | — | **FAIL**: WebKit misses the absolute target |
| S17 | Scrolled up, widening 700 to 1400 px: a visible row holds its place | Shared | ≤ 1 px drift, not pulled back to the bottom | 0 px over 275 frames, gap after 131 px | 0 px over 275 frames, gap after 9108 px | — | pass |
| S17 | Shell boxes settle in the frame of each resize | Shared | longest run of moving frames ≤ 1 | 1 (380 frames) | 1 (380 frames) | — | pass |
| S17 | Main-thread task through the sweep (Chromium trace) | Engine-specific (Chrome: trace tasks; WebKit: worst rAF gap − 1 frame) | ≤ 16 ms | worst 5.6 ms, 0 over of 5619 | worst 6.3 ms, 0 over of 379 | — | pass |
| S17 | Panel open to first paint | Shared | ≤ 100 ms | worst 16.7 ms of 2 | worst 17.0 ms of 2 | 1.02× | pass |
| S13 | Typing stops → count painted ("turn 2", 5817/6111) | Shared | ≤ 150 ms | 732.2 ms (8 samples) ✗ | 127.0 ms (8 samples) | 0.17× | **FAIL**: Chrome misses the target |
| S13 | Same, 3-letter word ("seq", 22167/22435) | Shared | ≤ 150 ms | 609.5 ms (8 samples) ✗ | 494.0 ms (8 samples) ✗ | 0.81× | **FAIL**: Chrome misses the target |
| S13 | First find reply on the wire | Shared | < 64 KiB | 24.2 KiB | 24.2 KiB | — | pass |
| S13 | Enter → match painted, loaded | Shared | ≤ 100 ms | 33.8 ms (20 samples) | 38.0 ms (20 samples) | 1.12× | pass |
| S13 | Enter → match painted, page load | Shared | ≤ 250 ms | 59.4 ms (8 samples) | 74.0 ms (8 samples) | 1.25× | pass |
| S13 | DOM nodes touched per step (not row mounting) | Shared | ≤ 40 | 2 | 3 | — | pass |
| S13 | Long tasks > 50 ms over the Enter run | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S13 | Scroll FPS with highlights on | Shared | ≥ 55 | 60.1 | 59.4 | — | pass |
| S13 | Long tasks while scrolling with highlights | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S14 | Chat ready → strip painted | Shared | ≤ 50 ms | 518.3 ms (4 samples) ✗ | 526.0 ms (4 samples) ✗ | 1.01× | **FAIL**: Chrome misses the target |
| S14 | Strip DOM nodes (89 marks, pitch ≥ 6.0 px) | Shared | ≤ 400, pitch ≥ 6 px | 90 | 90 | — | pass |
| S14 | Heap with strip vs without | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +1 MiB | +0.41 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S14 | Click → turn painted, loaded | Shared | ≤ 100 ms | 17.3 ms (4 samples) | 18.0 ms (4 samples) | 1.04× | pass |
| S14 | Click → turn painted, page load | Shared | ≤ 250 ms | 45.4 ms (4 samples) | 96.0 ms (4 samples) | 2.11× | **WARN**: ratio above 1.5× |
| S14 | Strip renders per streamed token (10 s stream) | Shared | 0 renders that change no mark | 0 idle of 0 renders | 0 idle of 0 renders | — | pass |
| S21 | Bookmark click → strip mark painted | Shared | ≤ 100 ms | 44.8 ms (4 samples) | 67.0 ms (4 samples) | 1.50× | pass |
| S21 | Message-row renders per streamed token (10 s stream) | Shared | 0 renders that change no time label | 0 idle of 1 renders | 0 idle of 1 renders | — | pass |
| S13 | Event → paint p95 with find open on a matching stream | Shared | ≤ 50 ms | 16.2 ms (134 samples) | 18.0 ms (132 samples) | 1.11× | pass |
| S13 | Streamed matches counted; view kept following | Shared | total grows, at bottom | 4 → 15, at bottom | 4 → 15, at bottom | — | pass |
| S14 | Long tasks while streaming with find and strip | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S4 | Proxy cut → connected again p95, under load | Shared | ≤ 30000 ms | 1309.0 ms (10 cycles) | 1338.0 ms (10 cycles) | 1.02× | pass |
| S6 | Reopens whose first paint was the IndexedDB snapshot | Engine-specific (one-time WebKit check) | ≥ 1 of the runs | WebKit only | 3 of 3 (phases: syncing, syncing, syncing) | — | pass |
| S3 | Client A WebContent footprint, warm-up and end of 5 streams | Engine-specific (WebContent process footprint, stands in for JS heap) | ≤ 700 MiB | WebKit only | 257.7 MiB (128.7 MiB → 257.7 MiB) | — | pass |
| S3 | Client B WebContent footprint, warm-up and end of 5 streams | Engine-specific (WebContent process footprint, stands in for JS heap) | ≤ 700 MiB | WebKit only | 266.6 MiB (127.9 MiB → 266.6 MiB) | — | pass |
| S4 | WebContent footprint growth after 10 cycles | Engine-specific (WebContent process footprint, stands in for JS heap) | ≤ +35 MiB | WebKit only | 132.1 MiB → 156.5 MiB (+24.3 MiB) | — | pass |
| B8 | Platform features: color-mix, :has(), dvh, module worker, IndexedDB, ResizeObserver | Engine-specific (one-time WebKit check) | all present | WebKit only | 6 of 6 | — | pass |
| B8 | WebContent killed mid-stream: the reopen paints and reconnects | Engine-specific (one-time WebKit check) | ≤ 400 ms, connected | WebKit only | 146.0 ms (ready), connected | — | pass |
| B8 | Chrome A and WebKit B on one chat: both paint the stream, same text | Engine-specific (one-time WebKit check) | both paint, same text | WebKit only | 51 / 51 paints, same text | — | pass |

## Other numbers

| Scenario | What | Chrome | WebKit |
| --- | --- | --- | --- |
| S1 | Cold open (navigation → painted) | 244.6 ms | 260.0 ms |
| S1 | Cold switch to the second chat | 38.4 ms | 37.0 ms |
| S1 | Warm switch p50 / max | 32.1 ms / 43.2 ms (20 switches) | 55.0 ms / 80.0 ms (20 switches) |
| S2 | Scroll run | 596 blocks of 600 loaded, 10.0 s, 16424 px/s, 602 frames | 502 blocks of 600 loaded, 10.0 s, 15203 px/s, 601 frames |
| S3 | Event → paint p50 / max, A and B | 7.3 ms / 56.5 ms; 12.6 ms / 27.8 ms | 10.0 ms / 31.0 ms; 14.0 ms / 68.0 ms |
| S3 | Server RSS mean / samples | 27.1 MiB / 60 | 27.6 MiB / 60 |
| S3 | JS heap A, B (after warm-up → end) | 7.2 MiB → 12.1 MiB; 7.3 MiB → 10.7 MiB | 128.7 MiB → 257.7 MiB; 127.9 MiB → 266.6 MiB (WebContent footprint) |
| S4 | Switch p95 / reconnect p95 under load | 28.9 ms / 1309.0 ms | 25.0 ms / 1338.0 ms |
| S4 | JS heap A (after warm-up → end) | 7.9 MiB → 9.4 MiB | 132.1 MiB → 156.5 MiB (WebContent footprint) |
| S5 | Missed events / catch-up time / requests | 1224 / 105.0 ms / /v1/peers, /v1/projects, /v1/worktrees, /v1/conversations, /v1/chat-groups, /v1/settings/warm-chats, /v1/conversations/01a17d99-c109-7176-8cc3-40b0ed875981/usage, /v1/conversations/01a17d99-c109-7176-8cc3-40b0ed875981/import, /v1/events | 1225 / 106.0 ms / /v1/peers, /v1/projects, /v1/conversations/01a17d9b-41d3-74a1-bb03-0e1b107e3036/usage, /v1/worktrees, /v1/conversations, /v1/chat-groups, /v1/conversations/01a17d9b-41d3-74a1-bb03-0e1b107e3036/import, /v1/settings/warm-chats, /v1/events |
| S6 | Cold open runs, ms (without / with snapshot) | 116, 109, 107 / 68, 88, 71 | 128, 140, 119 / 73, 83, 97 |
| S6 | Reopens whose first paint was the snapshot | 3 of 3 (phases: syncing, syncing, syncing) | 3 of 3 (phases: syncing, syncing, syncing) |
| S7 | Warm switch, frame start → painted, p50 / max | 16.3 ms / 18.9 ms | 51.0 ms / 78.0 ms |
| S7 | Preloaded switch p50 / max | 24.4 ms / 32.8 ms | 40.0 ms / 52.0 ms |
| S7 | Hovers that started the target's page load | 14 of 14 | 14 of 14 |
| S7 | Cold switch without hover, p50 / p95 (for comparison) | 28.6 ms / 32.1 ms (14 switches) | 49.0 ms / 55.0 ms (14 switches) |
| S8 | Painted frames where the transcript shrank | 0 of 240 (worst 0 px) | 0 of 240 (worst 0 px) |
| S13 | Count runs (ms) | 135, 114, 117, 132, 131, 732, 284, 116 | 123, 121, 122, 124, 125, 127, 126, 125 |
| S13 | Enter samples loaded / page load; old-match steps without a load | 20 / 8; 0 | 20 / 8; 0 |
| S14 | Strip first paint runs (ms) | 518, 145, 191, 161 | 526, 101, 97, 97 |
| S14 | Click samples loaded / page load | 4 / 4 | 4 / 4 |
| S14 | Heap with / without strip | 7.0 / 6.6 MiB | 212.8 / 185.3 MiB (WebContent footprint) |
| S13 | Find while streaming: matches before → after | 4 → 15 | 4 → 15 |
| S5 | Reconnect bytes, CDP body count (cross-check of the proxy) | 514.1 KiB | n/a on webkit |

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
