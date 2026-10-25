# Zenro benchmark: webkit-gate

Run 2026-10-25T14:46:57.704Z on commit `793b65a+dirty` with `pnpm bench` --quick. 6 of 69 gates failed, 4 warned.

- Chromium: 156.0.8078.4 (Playwright, headless)
- WebKit: Playwright WebKit 27.2 (build v2370), headless, on macOS 26.5.1 (Darwin 25.5.0); not Safari, not WKWebView

Quick run: 50,000 messages per seeded chat, 20 warm switches, 500 blocks scrolled in 10 s, 5 chats streaming at 80 tokens/s for 60 s, 10 switch and reconnect cycles, 15 s offline at 20 s, 3 cold opens, 14 preloaded switches across 7 chats of 2,000 messages (300 ms hover).

## Gates

| Scenario | Gate | Class | Target | Chrome | WebKit | Ratio | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S1 | Warm switch p95 | Shared | ≤ 100 ms | 28.0 ms | 66.0 ms | 2.36× | **WARN**: ratio above 1.5× |
| S1 | First page blocks | Shared | ≤ 100 | 100 | 100 | 1.00× | pass |
| S1 | First page size | Shared | ≤ 256 KiB | 195.7 KiB | 195.7 KiB | 1.00× | pass |
| S2 | Scroll FPS, average | Shared | ≥ 55 | 60.1 | 59.6 | — | pass |
| S2 | Long tasks > 50 ms, steady state | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S3 | Event → paint p95, client A | Shared | ≤ 50 ms | 17.2 ms (851 samples) | 20.0 ms (848 samples) | 1.16× | pass |
| S3 | Event → paint p95, client B | Shared | ≤ 50 ms | 24.0 ms (852 samples) | 32.0 ms (850 samples) | 1.33× | pass |
| S3 | Server RSS, max | Shared | ≤ 250 MiB | 21.0 MiB | 21.8 MiB | — | pass |
| S3 | Client A heap growth | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +16.9 MiB (16 MiB cache cap + 15%) | 5.8 → 9.5 MiB (+3.7) | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S3 | Client A heap | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ 250 MiB | 9.5 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S3 | Client B heap growth | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +16.9 MiB (16 MiB cache cap + 15%) | 5.7 → 8.5 MiB (+2.8) | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S3 | Client B heap | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ 250 MiB | 8.5 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S4 | After 1 warm-up cycles heap growth | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +16.9 MiB (16 MiB cache cap + 15%) | 6.3 → 7.5 MiB (+1.2) | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S4 | After 1 warm-up cycles heap | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ 250 MiB | 7.5 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S4 | Switch and reconnect cycles done during S3 | Shared | 10 | 10 | 10 | — | pass |
| S5 | Bytes on reconnect after 15 s offline | Shared | ≤ 2 × missed event bytes + 16 KiB | 539.8 KiB for 521.7 KiB missed (1.03×) | 545.6 KiB for 523.7 KiB missed (1.04×) | — | pass |
| S6 | Cold open → first painted rows, with snapshot | Shared | ≤ 400 ms | 50.9 ms (median of 3) | 88.0 ms (median of 3) | 1.73× | **WARN**: ratio above 1.5× |
| S6 | Cold open → first painted rows, without snapshot | Shared | ≤ 800 ms | 96.1 ms (median of 3) | 134.0 ms (median of 3) | 1.39× | pass |
| S7 | Warm switch p95, click at frame start → painted | Shared | ≤ 16 ms | 16.0 ms (20 switches) | 61.0 ms (20 switches) ✗ | 3.81× | **FAIL**: WebKit misses the absolute target |
| S7 | Preloaded switch p95 (hover 300 ms, then click) | Shared | ≤ 50 ms | 14.0 ms (14 switches) | 29.0 ms (14 switches) | 2.07× | **WARN**: ratio above 1.5× |
| S8 | Probe self-check: sees a scroll set in a later observer pass | Shared | ≥ 90% of ≥ 30 frames | 60 of 60 | 52 of 52 | — | pass |
| S8 | Frames off the bottom right after send (last layout pass) | Shared | 0 | 0 of 90 (worst 0 px) | 0 of 90 (worst 0 px) | — | pass |
| S8 | Frames off the bottom while following a stream (last layout pass) | Shared | 0 | 0 of 241 (worst 0 px) | 0 of 240 (worst 0 px) | — | pass |
| S8 | Every row rewraps at once while following: stays at the bottom | Shared | 0 frames off, gap ≤ 2 px after | 0 of 90 off (worst 0 px), gap after 0 px | 0 of 90 off (worst 0 px), gap after 0 px | — | pass |
| S8 | Newest row and Working line on screen, not overlapping, while streaming | Shared | 0 overlapping, 0 missing | 0 overlapping of 241 valid, 0 missing | 0 overlapping of 240 valid, 0 missing | — | pass |
| S8 | Scrolled up during a stream: a visible row holds its screen position | Shared | ≤ 1 px drift over 1 s | 0 px | 0 px | — | pass |
| S8 | Scrolled up during a stream: stays away from the bottom | Shared | gap ≥ 250 px after 1 s | 1502 px | 1502 px | — | pass |
| S17 | Chat column with the panel open, 1400 to 700 px | Shared | ≥ 480 px beside a column, else a sheet | 0 of 21 squeezed, 0 without a panel, narrowest beside a column 484 px | 0 of 21 squeezed, 0 without a panel, narrowest beside a column 484 px | — | pass |
| S17 | Frames off the bottom while following a stream through the sweep | Shared | 0, gap ≤ 2 px after | 0 of 377 (worst 0 px), gap after 0 px | 0 of 378 (worst 0 px), gap after 0 px | — | pass |
| S17 | Pinned and idle, the window gets shorter: stays at the bottom | Shared | worst gap ≤ 2 px | 0 px | 0 px | — | pass |
| S17 | Scrolled up, widening 700 to 1400 px: a visible row holds its place | Shared | ≤ 1 px drift, not pulled back to the bottom | 0 px over 276 frames, gap after 131 px | 0 px over 269 frames, gap after 131 px | — | pass |
| S17 | Shell boxes settle in the frame of each resize | Shared | longest run of moving frames ≤ 1 | 1 (378 frames) | 1 (379 frames) | — | pass |
| S17 | Main-thread task through the sweep (Chromium trace) | Engine-specific (Chrome: trace tasks; WebKit: worst rAF gap − 1 frame) | ≤ 16 ms | worst 6.3 ms, 0 over of 5968 | worst 9.3 ms, 0 over of 378 | — | pass |
| S17 | Panel open to first paint | Shared | ≤ 100 ms | worst 16.0 ms of 2 | worst 15.0 ms of 2 | 0.94× | pass |
| S13 | Typing stops → count painted ("turn 2", 5817/6111) | Shared | < 150 ms | 146.3 ms (8 samples) | 141.0 ms (8 samples) | 0.96× | pass |
| S13 | Same, 3-letter word ("seq", 22182/22445) | Shared | < 150 ms | 88.4 ms (8 samples) | 133.0 ms (8 samples) | 1.50× | **WARN**: ratio above 1.5× |
| S13 | First find reply on the wire | Shared | < 64 KiB | 24.2 KiB | 24.2 KiB | — | pass |
| S13 | Enter → match painted, loaded | Shared | < 100 ms | 32.4 ms (20 samples) | 35.0 ms (20 samples) | 1.08× | pass |
| S13 | Enter → match painted, page load | Shared | < 250 ms | 57.3 ms (8 samples) | 74.0 ms (8 samples) | 1.29× | pass |
| S13 | DOM nodes touched per step (not row mounting) | Shared | ≤ 40 | 2 | 3 | — | pass |
| S13 | Long tasks > 50 ms over the Enter run | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S13 | Scroll FPS with highlights on | Shared | ≥ 55 | 60.1 | 59.5 | — | pass |
| S13 | Long tasks while scrolling with highlights | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | 1, longest 51.0 ms ✗ | — | **FAIL**: WebKit misses the absolute target |
| S14 | Chat ready → strip painted | Shared | < 50 ms | 30.0 ms (4 samples) | 105.0 ms (4 samples) ✗ | 3.50× | **FAIL**: WebKit misses the absolute target |
| S14 | Strip DOM nodes (89 marks, pitch ≥ 6.0 px) | Shared | ≤ 400, pitch ≥ 6 px | 90 | 90 | — | pass |
| S14 | Heap with strip vs without | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +1 MiB | -0.01 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S14 | Click → turn painted, loaded | Shared | < 100 ms | 16.9 ms (4 samples) | 19.0 ms (4 samples) | 1.12× | pass |
| S14 | Click → turn painted, page load | Shared | < 250 ms | 44.3 ms (4 samples) | 131.0 ms (4 samples) | 2.96× | **FAIL**: ratio above 2.5× |
| S14 | Strip renders per streamed token (10 s stream) | Shared | 0 renders that change no mark | 0 idle of 1 renders | 0 idle of 0 renders | — | pass |
| S13 | Event → paint p95 with find open on a matching stream | Shared | ≤ 50 ms | 17.2 ms (136 samples) | 19.0 ms (137 samples) | 1.10× | pass |
| S13 | Streamed matches counted; view kept following | Shared | total grows, at bottom | 4 → 15, at bottom | 4 → 15, left bottom ✗ | — | **FAIL**: WebKit misses the absolute target |
| S14 | Long tasks while streaming with find and strip | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S4 | Proxy cut → connected again p95, under load | Shared | ≤ 30000 ms | 1309.0 ms (10 cycles) | 1327.0 ms (10 cycles) | 1.01× | pass |
| S6 | Reopens whose first paint was the IndexedDB snapshot | Engine-specific (one-time WebKit check) | ≥ 1 of the runs | WebKit only | 0 of 3 (phases: ready, ready, ready) ✗ | — | **FAIL**: WebKit misses the absolute target |
| S3 | Client A WebContent footprint, warm-up and end of 5 streams | Engine-specific (WebContent process footprint, stands in for JS heap) | ≤ 700 MiB | WebKit only | 238.7 MiB (116.0 MiB → 238.7 MiB) | — | pass |
| S3 | Client B WebContent footprint, warm-up and end of 5 streams | Engine-specific (WebContent process footprint, stands in for JS heap) | ≤ 700 MiB | WebKit only | 234.4 MiB (116.1 MiB → 234.4 MiB) | — | pass |
| S4 | WebContent footprint growth after 10 cycles | Engine-specific (WebContent process footprint, stands in for JS heap) | ≤ +35 MiB | WebKit only | 119.3 MiB → 131.3 MiB (+12.0 MiB) | — | pass |
| B8 | Platform features: color-mix, :has(), dvh, module worker, IndexedDB, ResizeObserver | Engine-specific (one-time WebKit check) | all present | WebKit only | 6 of 6 | — | pass |
| B8 | WebContent killed mid-stream: the reopen paints and reconnects | Engine-specific (one-time WebKit check) | ≤ 400 ms, connected | WebKit only | 108.0 ms (ready), connected | — | pass |
| B8 | Chrome A and WebKit B on one chat: both paint the stream, same text | Engine-specific (one-time WebKit check) | both paint, same text | WebKit only | 51 / 51 paints, same text | — | pass |
| S11 | Keystroke → paint p95, menu closed, frame-aligned | Shared | ≤ 16 ms | 3.1 ms (100 samples) | 3.0 ms (100 samples) | 0.97× | pass |
| S11 | `/` → menu rows painted p95, cached list | Shared | ≤ 50 ms | 12.8 ms (20 samples) | 14.0 ms (20 samples) | 1.09× | pass |
| S11 | ArrowUp → recalled prompt painted p95, frame-aligned | Shared | ≤ 16 ms | 3.1 ms (50 samples) | 2.0 ms (50 samples) | 0.65× | pass |
| S11 | Stash save → box cleared p95, local server | Shared | ≤ 300 ms | 30.4 ms (10 samples) | 14.0 ms (10 samples) | 0.46× | pass |
| S12 | `@` query → rows p95, 100k-file repo, warm | Shared | ≤ 100 ms | 12.0 ms (50 samples) | 13.0 ms (50 samples) | 1.08× | pass |
| S12 | `@` first query → rows, cold index, worst run | Shared | ≤ 500 ms | 360.1 ms (3 runs) | 382.0 ms (3 runs) | 1.06× | pass |
| S12 | File-list requests during warm queries | Shared | 0 | 0 | 0 | — | pass |
| S12 | Cut results say so | Shared | a note | Searching the first 25,000 files only | Searching the first 25,000 files only | — | pass |
| S12 | Server RSS with an `@` listing | Shared | ≤ 250 MiB | 23.9 MiB | 23.0 MiB | — | pass |

## Other numbers

| Scenario | What | Chrome | WebKit |
| --- | --- | --- | --- |
| S1 | Cold open (navigation → painted) | 537.0 ms | 360.0 ms |
| S1 | Cold switch to the second chat | 35.4 ms | 50.0 ms |
| S1 | Warm switch p50 / max | 23.4 ms / 29.8 ms (20 switches) | 57.0 ms / 70.0 ms (20 switches) |
| S2 | Scroll run | 596 blocks of 600 loaded, 10.0 s, 16273 px/s, 602 frames | 596 blocks of 600 loaded, 10.0 s, 16471 px/s, 598 frames |
| S3 | Event → paint p50 / max, A and B | 10.0 ms / 45.1 ms; 13.2 ms / 26.8 ms | 12.0 ms / 57.0 ms; 14.0 ms / 32.0 ms |
| S3 | Server RSS mean / samples | 19.7 MiB / 60 | 20.8 MiB / 60 |
| S3 | JS heap A, B (after warm-up → end) | 5.8 MiB → 9.5 MiB; 5.7 MiB → 8.5 MiB | 116.0 MiB → 238.7 MiB; 116.1 MiB → 234.4 MiB (WebContent footprint) |
| S4 | Switch p95 / reconnect p95 under load | 28.0 ms / 1309.0 ms | 21.0 ms / 1327.0 ms |
| S4 | JS heap A (after warm-up → end) | 6.3 MiB → 7.5 MiB | 119.3 MiB → 131.3 MiB (WebContent footprint) |
| S5 | Missed events / catch-up time / requests | 1265 / 105.0 ms / /v1/peers, /v1/conversations, /v1/projects, /v1/worktrees, /v1/settings/warm-chats, /v1/conversations/01a1738b-6b36-7266-9487-b749a3973ba6/usage, /v1/events | 1270 / 112.0 ms / /v1/peers, /v1/conversations, /v1/projects, /v1/worktrees, /v1/conversations/01a1738c-ed21-727d-b1e9-bba45aea10c9/usage, /v1/events, /v1/settings/warm-chats |
| S6 | Cold open runs, ms (without / with snapshot) | 109, 96, 96 / 51, 42, 53 | 141, 134, 133 / 93, 87, 88 |
| S6 | Reopens whose first paint was the snapshot | 3 of 3 (phases: syncing, syncing, syncing) | 0 of 3 (phases: ready, ready, ready) |
| S7 | Warm switch, frame start → painted, p50 / max | 13.2 ms / 18.7 ms | 55.0 ms / 66.0 ms |
| S7 | Preloaded switch p50 / max | 12.4 ms / 14.0 ms | 20.0 ms / 29.0 ms |
| S7 | Hovers that started the target's page load | 14 of 14 | 14 of 14 |
| S7 | Cold switch without hover, p50 / p95 (for comparison) | 25.9 ms / 28.2 ms (14 switches) | 23.0 ms / 42.0 ms (14 switches) |
| S8 | Painted frames where the transcript shrank | 0 of 241 (worst 0 px) | 0 of 240 (worst 0 px) |
| S13 | Count runs (ms) | 146, 111, 107, 115, 110, 96, 115, 114 | 130, 141, 134, 111, 120, 114, 126, 135 |
| S13 | Enter samples loaded / page load; old-match steps without a load | 20 / 8; 0 | 20 / 8; 0 |
| S14 | Strip first paint runs (ms) | 30, 24, 6, 25 | 105, 31, 35, 31 |
| S14 | Click samples loaded / page load | 4 / 4 | 4 / 4 |
| S14 | Heap with / without strip | 5.3 / 5.3 MiB | 167.1 / 121.3 MiB (WebContent footprint) |
| S13 | Find while streaming: matches before → after | 4 → 15 | 4 → 15 |
| S5 | Reconnect bytes, CDP body count (cross-check of the proxy) | 529.5 KiB | n/a on webkit |
| S11 | Blocks loaded in the typing chat | 2100 | 2100 |
| S11 | Keystroke → paint raw p50 / p95 (vsync wait included) | 15.7 ms / 16.4 ms | 15.0 ms / 17.0 ms |
| S11 | ArrowUp recall raw p50 / p95 | 13.1 ms / 13.5 ms | 12.0 ms / 14.0 ms |
| S12 | Repo files / listing bytes | 100000 / 684 KiB | 100000 / 650 KiB |
| S12 | `@` warm p50 / p95 | 9.2 ms / 12.0 ms | 10.0 ms / 13.0 ms |
| S12 | `@` cold runs | 327.2 ms, 324.8 ms, 360.1 ms | 382.0 ms, 303.0 ms, 321.0 ms |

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
- **Server RSS:** `ps -o rss=` on the `zenro` process every second.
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
- **WebKit build:** Playwright's WebKit (MiniBrowser), headless. Not Safari, not WKWebView; no iOS memory limits, touch momentum or on-screen keyboard.
