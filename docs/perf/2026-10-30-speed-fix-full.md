# Markhor benchmark: speed-fix-full

Run 2026-10-30T12:45:25.909Z on commit `4dfc9fed+dirty` with `pnpm bench --quick --group phase --group import --group composer`. 8 of 72 gates failed, 3 warned.

- Chromium: 156.0.8078.4 (Playwright, headless)
- WebKit: Playwright WebKit 27.2 (build v2370), headless, on macOS 26.5.1 (Darwin 25.5.0); not Safari, not WKWebView
- Load average at start: 4.00 on 14 cores
- Not measured, a run group failed: Chrome: page.waitForFunction: Timeout 30000ms exceeded.
- Not measured, a run group failed: WebKit: page.waitForFunction: Timeout 30000ms exceeded.

Quick run: 50,000 messages per seeded chat, 20 warm switches, 500 blocks scrolled in 10 s, 5 chats streaming at 80 tokens/s for 60 s, 10 switch and reconnect cycles, 15 s offline at 20 s, 3 cold opens, 14 preloaded switches across 7 chats of 2,000 messages (300 ms hover).

## Gates

| Scenario | Gate | Class | Target | Chrome | WebKit | Ratio | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S1 | Warm switch p95 | Shared | ≤ 20 ms | 16.4 ms | 23.0 ms ✗ | 1.40× | **FAIL**: WebKit misses the absolute target |
| S1 | First page blocks | Shared | ≤ 100 | 100 | 100 | 1.00× | pass |
| S1 | First page size | Shared | ≤ 256 KiB | 195.8 KiB | 195.8 KiB | 1.00× | pass |
| S2 | Scroll FPS, average | Shared | ≥ 55 | 60.1 | 60.0 | — | pass |
| S2 | Long tasks > 50 ms, steady state | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S3 | Event → paint p95, client A | Shared | ≤ 20 ms | 21.6 ms (810 samples) ✗ | 18.0 ms (815 samples) | 0.83× | **FAIL**: Chrome misses the target |
| S3 | Event → paint p95, client B | Shared | ≤ 20 ms | 27.0 ms (820 samples) ✗ | 24.0 ms (827 samples) ✗ | 0.89× | **FAIL**: Chrome misses the target |
| S3 | Server RSS, max | Shared | ≤ 250 MiB | 32.2 MiB | 32.5 MiB | — | pass |
| S3 | Client A heap growth | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +17.2 MiB (16 MiB cache cap + 15%) | 8.1 → 13.1 MiB (+4.9) | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S3 | Client A heap | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ 250 MiB | 13.1 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S3 | Client B heap growth | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +17.2 MiB (16 MiB cache cap + 15%) | 8.1 → 11.5 MiB (+3.4) | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S3 | Client B heap | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ 250 MiB | 11.5 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S4 | After 1 warm-up cycles heap growth | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +17.3 MiB (16 MiB cache cap + 15%) | 8.7 → 10.3 MiB (+1.6) | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S4 | After 1 warm-up cycles heap | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ 250 MiB | 10.3 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S4 | Switch and reconnect cycles done during S3 | Shared | 10 | 10 | 10 | — | pass |
| S5 | Bytes on reconnect after 15 s offline | Shared | ≤ 2 × missed event bytes + 16 KiB | 520.2 KiB for 504.3 KiB missed (1.03×) | 522.5 KiB for 505.3 KiB missed (1.03×) | — | pass |
| S6 | Cold open → first painted rows, with snapshot | Shared | ≤ 400 ms | 71.4 ms (median of 3) | 97.0 ms (median of 3) | 1.36× | pass |
| S6 | Cold open → first painted rows, without snapshot | Shared | ≤ 800 ms | 113.1 ms (median of 3) | 168.0 ms (median of 3) | 1.49× | pass |
| S7 | Warm switch p95, click at frame start → painted | Shared | ≤ 16 ms | 10.3 ms (20 switches) | 19.0 ms (20 switches) ✗ | 1.84× | **FAIL**: WebKit misses the absolute target |
| S7 | Preloaded switch p95 (hover 300 ms, then click) | Shared | ≤ 50 ms | 19.9 ms (14 switches) | 31.0 ms (14 switches) | 1.56× | **WARN**: ratio above 1.5× |
| S8 | Probe self-check: sees a scroll set in a later observer pass | Shared | ≥ 90% of ≥ 30 frames | 60 of 60 | 52 of 52 | — | pass |
| S8 | Frames off the bottom right after send (last layout pass) | Shared | 0 | 0 of 90 (worst 0 px) | 0 of 90 (worst 0 px) | — | pass |
| S8 | Frames off the bottom while following a stream (last layout pass) | Shared | 0 | 0 of 240 (worst 0 px) | 0 of 240 (worst 0 px) | — | pass |
| S8 | Every row rewraps at once while following: stays at the bottom | Shared | 0 frames off, gap ≤ 2 px after | 0 of 90 off (worst 0 px), gap after 0 px | 0 of 90 off (worst 0 px), gap after 0 px | — | pass |
| S8 | Newest row and Working line on screen, not overlapping, while streaming | Shared | 0 overlapping, 0 missing | 0 overlapping of 240 valid, 0 missing | 0 overlapping of 240 valid, 0 missing | — | pass |
| S8 | Scrolled up during a stream: a visible row holds its screen position | Shared | ≤ 1 px drift over 1 s | 0 px | 0 px | — | pass |
| S8 | Scrolled up during a stream: stays away from the bottom | Shared | gap ≥ 250 px after 1 s | 1474 px | 1490 px | — | pass |
| S17 | Chat column with the panel open, 1400 to 700 px | Shared | a column from 1120 px up with the chat ≥ 480 px, else a sheet | 0 of 21 squeezed, 0 with no usable chat, 0 in the wrong mode, narrowest beside a column 488 px | 0 of 21 squeezed, 0 with no usable chat, 0 in the wrong mode, narrowest beside a column 488 px | — | pass |
| S17 | Frames off the bottom while following a stream through the sweep | Shared | 0, gap ≤ 2 px after | 0 of 378 (worst 0 px), gap after 0 px | 0 of 377 (worst 0 px), gap after 0 px | — | pass |
| S17 | Pinned and idle, the window gets shorter: stays at the bottom | Shared | worst gap ≤ 2 px | 0 px | 0 px | — | pass |
| S17 | Scrolled up, widening 700 to 1400 px: a visible row holds its place | Shared | ≤ 1 px drift, not pulled back to the bottom | 0 px over 276 frames, gap after 281 px | 0 px over 260 frames, gap after 266 px | — | pass |
| S17 | Shell boxes settle in the frame of each resize | Shared | longest run of moving frames ≤ 1 | 1 (379 frames) | 1 (378 frames) | — | pass |
| S17 | Main-thread task through the sweep (Chromium trace) | Engine-specific (Chrome: trace tasks; WebKit: worst rAF gap − 1 frame) | ≤ 16 ms | worst 15.3 ms, 0 over of 6117 | worst 23.3 ms, 2 over of 377 ✗ | — | **FAIL**: WebKit misses the absolute target |
| S17 | Panel open to first paint | Shared | ≤ 100 ms | worst 18.7 ms of 2 | worst 25.0 ms of 2 | 1.34× | pass |
| S13 | Typing stops → count painted ("turn 2", 5842/6111) | Shared | ≤ 150 ms | 448.8 ms (8 samples) ✗ | 538.0 ms (8 samples) ✗ | 1.20× | **FAIL**: Chrome misses the target |
| S13 | Same, 3-letter word ("seq", 22188/22433) | Shared | ≤ 150 ms | 308.4 ms (8 samples) ✗ | 117.0 ms (8 samples) | 0.38× | **FAIL**: Chrome misses the target |
| S13 | First find reply on the wire | Shared | < 64 KiB | 24.2 KiB | 24.2 KiB | — | pass |
| S13 | Enter → match painted, loaded | Shared | ≤ 20 ms | 17.3 ms (20 samples) | 21.0 ms (20 samples) ✗ | 1.21× | **FAIL**: WebKit misses the absolute target |
| S13 | Enter → match painted, page load | Shared | ≤ 250 ms | 55.3 ms (8 samples) | 109.0 ms (8 samples) | 1.97× | **WARN**: ratio above 1.5× |
| S13 | DOM nodes touched per step (not row mounting) | Shared | ≤ 40 | 2 | 2 | — | pass |
| S13 | Long tasks > 50 ms over the Enter run | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S13 | Scroll FPS with highlights on | Shared | ≥ 55 | 59.8 | 59.5 | — | pass |
| S13 | Long tasks while scrolling with highlights | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S14 | Chat ready → strip painted | Shared | ≤ 50 ms | 31.1 ms (4 samples) | 49.0 ms (4 samples) | 1.58× | **WARN**: ratio above 1.5× |
| S14 | Strip DOM nodes (75 marks, pitch ≥ 6.0 px) | Shared | ≤ 400, pitch ≥ 6 px | 76 | 76 | — | pass |
| S14 | Heap with strip vs without | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +1 MiB | -0.21 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S14 | Click → turn painted, loaded | Shared | ≤ 100 ms | 17.6 ms (4 samples) | 19.0 ms (4 samples) | 1.08× | pass |
| S14 | Click → turn painted, page load | Shared | ≤ 250 ms | 59.6 ms (4 samples) | 86.0 ms (4 samples) | 1.44× | pass |
| S14 | Strip renders per streamed token (10 s stream) | Shared | 0 renders that change no mark | 0 idle of 0 renders | 0 idle of 0 renders | — | pass |
| S21 | Bookmark click → strip mark painted | Shared | ≤ 100 ms | 17.9 ms (4 samples) | 20.0 ms (4 samples) | 1.12× | pass |
| S21 | Message-row renders per streamed token (10 s stream) | Shared | 0 renders that change no time label | 0 idle of 1 renders | 0 idle of 1 renders | — | pass |
| S13 | Event → paint p95 with find open on a matching stream | Shared | ≤ 50 ms | 18.1 ms (132 samples) | 18.0 ms (132 samples) | 0.99× | pass |
| S13 | Streamed matches counted; view kept following | Shared | total grows, at bottom | 4 → 15, at bottom | 4 → 15, at bottom | — | pass |
| S14 | Long tasks while streaming with find and strip | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S4 | Proxy cut → connected again p95, under load | Shared | ≤ 30000 ms | 1294.0 ms (10 cycles) | 1337.0 ms (10 cycles) | 1.03× | pass |
| S1 | Main chunk, gzip (the entry file) | Shared | ≤ 250.0 KiB | 241.1 KiB | 241.1 KiB | — | pass |
| S6 | Reopens whose first paint was the IndexedDB snapshot | Engine-specific (one-time WebKit check) | ≥ 1 of the runs | WebKit only | 3 of 3 (phases: syncing, syncing, syncing) | — | pass |
| S3 | Client A WebContent footprint, warm-up and end of 5 streams | Engine-specific (WebContent process footprint, stands in for JS heap) | ≤ 700 MiB | WebKit only | 281.0 MiB (124.3 MiB → 281.0 MiB) | — | pass |
| S3 | Client B WebContent footprint, warm-up and end of 5 streams | Engine-specific (WebContent process footprint, stands in for JS heap) | ≤ 700 MiB | WebKit only | 261.9 MiB (126.6 MiB → 261.9 MiB) | — | pass |
| S4 | WebContent footprint growth after 10 cycles | Engine-specific (WebContent process footprint, stands in for JS heap) | ≤ +35 MiB | WebKit only | 127.9 MiB → 162.6 MiB (+34.6 MiB) | — | pass |
| B8 | Platform features: color-mix, :has(), dvh, module worker, IndexedDB, ResizeObserver | Engine-specific (one-time WebKit check) | all present | WebKit only | 6 of 6 | — | pass |
| B8 | WebContent killed mid-stream: the reopen paints and reconnects | Engine-specific (one-time WebKit check) | ≤ 400 ms, connected | WebKit only | 183.0 ms (ready), connected | — | pass |
| B8 | Chrome A and WebKit B on one chat: both paint the stream, same text | Engine-specific (one-time WebKit check) | both paint, same text | WebKit only | 50 / 50 paints, same text | — | pass |
| S11 | Keystroke → paint p95, menu closed, frame-aligned | Shared | ≤ 16 ms | 2.8 ms (100 samples) | 3.0 ms (100 samples) | 1.07× | pass |
| S11 | `/` → menu rows painted p95, cached list | Shared | ≤ 50 ms | 7.3 ms (20 samples) | 9.0 ms (20 samples) | 1.23× | pass |
| S11 | ArrowUp → recalled prompt painted p95, frame-aligned | Shared | ≤ 16 ms | 3.2 ms (50 samples) | 3.0 ms (50 samples) | 0.95× | pass |
| S11 | Stash save → box cleared p95, local server | Shared | ≤ 300 ms | 29.8 ms (10 samples) | 12.0 ms (10 samples) | 0.40× | pass |
| S12 | `@` query → rows p95, 100k-file repo, warm | Shared | ≤ 100 ms | 13.2 ms (50 samples) | 13.0 ms (50 samples) | 0.98× | pass |
| S12 | `@` first query → rows, cold index, worst run | Shared | ≤ 500 ms | 425.9 ms (3 runs) | 418.0 ms (3 runs) | 0.98× | pass |
| S12 | File-list requests during warm queries | Shared | 0 | 0 | 0 | — | pass |
| S12 | Cut results say so | Shared | a note | No match in the first 25,000 files only | No match in the first 25,000 files only | — | pass |
| S12 | Server RSS with an `@` listing | Shared | ≤ 250 MiB | 26.6 MiB | 25.0 MiB | — | pass |

## Other numbers

| Scenario | What | Chrome | WebKit |
| --- | --- | --- | --- |
| S1 | Cold open (navigation → painted) | 248.9 ms | 269.0 ms |
| S1 | Cold switch to the second chat | 17.2 ms | 21.0 ms |
| S1 | Warm switch p50 / max | 15.7 ms / 17.4 ms (20 switches) | 17.0 ms / 27.0 ms (20 switches) |
| S2 | Scroll run | 541 blocks of 600 loaded, 10.0 s, 12050 px/s, 602 frames | 501 blocks of 600 loaded, 10.0 s, 11277 px/s, 600 frames |
| S3 | Event → paint p50 / max, A and B | 9.9 ms / 36.4 ms; 15.8 ms / 32.8 ms | 10.0 ms / 49.0 ms; 13.0 ms / 30.0 ms |
| S3 | Server RSS mean / samples | 30.3 MiB / 60 | 31.2 MiB / 60 |
| S3 | JS heap A, B (after warm-up → end) | 8.1 MiB → 13.1 MiB; 8.1 MiB → 11.5 MiB | 124.3 MiB → 281.0 MiB; 126.6 MiB → 261.9 MiB (WebContent footprint) |
| S4 | Switch p95 / reconnect p95 under load | 27.8 ms / 1294.0 ms | 26.0 ms / 1337.0 ms |
| S4 | JS heap A (after warm-up → end) | 8.7 MiB → 10.3 MiB | 127.9 MiB → 162.6 MiB (WebContent footprint) |
| S5 | Missed events / catch-up time / requests | 1219 / 107.0 ms / /v1/peers, /v1/projects, /v1/conversations/01a18cdb-7e8b-777f-8b25-739f0746ce59/git/status, /v1/chat-groups, /v1/conversations/01a18cdb-7e8c-7757-9447-1e7b2b6b7369/git/status, /v1/conversations/01a18cdb-0979-75fe-be6f-9419d58ae2ab/git/status, /v1/conversations/01a18cdb-7e89-7a4e-aaf8-4865e3b869b0/git/status, /v1/conversations/01a18cdb-1904-7775-8d05-96605c89bccf/git/status, /v1/usage/limits, /v1/conversations/01a18cdb-7e88-74e5-ad60-e82a51835df2/usage, /v1/conversations/01a18cda-f0a5-7bf6-856a-26ddc702ed6d/git/status, /v1/events, /v1/conversations/01a18cdb-7e88-74e5-ad60-e82a51835df2/import, /v1/worktrees | 1222 / 113.0 ms / /v1/peers, /v1/conversations/01a18cdc-88d0-75ee-801a-ea0d4e48bb44/git/status, /v1/projects, /v1/chat-groups, /v1/conversations/01a18cdc-9937-7af1-8559-8f4ec478cda1/git/status, /v1/conversations/01a18cdd-00a4-79a9-8afa-90893b61a04a/usage, /v1/usage/limits, /v1/conversations/01a18cdc-6f5a-7da3-8131-e405b05d35c0/git/status, /v1/conversations/01a18cdb-7e85-7137-9ed4-23d446739141/git/status, /v1/conversations/01a18cdb-7e8c-7757-9447-1e7b2b6b7369/git/status, /v1/conversations/01a18cdb-7e89-7a4e-aaf8-4865e3b869b0/git/status, /v1/conversations/01a18cdd-00a4-79a9-8afa-90893b61a04a/import, /v1/events, /v1/worktrees |
| S6 | Cold open runs, ms (without / with snapshot) | 113, 114, 111 / 79, 71, 67 | 178, 167, 168 / 89, 98, 97 |
| S6 | Reopens whose first paint was the snapshot | 3 of 3 (phases: syncing, syncing, syncing) | 3 of 3 (phases: syncing, syncing, syncing) |
| S7 | Warm switch, frame start → painted, p50 / max | 9.6 ms / 10.7 ms | 15.0 ms / 19.0 ms |
| S7 | Preloaded switch p50 / max | 15.6 ms / 19.9 ms | 23.0 ms / 31.0 ms |
| S7 | Hovers that started the target's page load | 14 of 14 | 14 of 14 |
| S7 | Cold switch without hover, p50 / p95 (for comparison) | 18.4 ms / 18.8 ms (14 switches) | 19.0 ms / 23.0 ms (14 switches) |
| S8 | Painted frames where the transcript shrank | 0 of 240 (worst 0 px) | 0 of 240 (worst 0 px) |
| S13 | Count runs (ms) | 129, 236, 129, 118, 116, 202, 132, 449 | 131, 122, 137, 538, 136, 122, 121, 123 |
| S13 | Loaded-rows count runs (ms) | 19, 20, 18, 20, 18, 19, 18, 19 | 21, 25, 26, 25, 21, 26, 24, 26 |
| S13 | Enter samples loaded / page load; old-match steps without a load | 20 / 8; 0 | 20 / 8; 0 |
| S14 | Strip first paint runs (ms) | 31, 23, 22, 25 | 33, 49, 46, 39 |
| S14 | Click samples loaded / page load | 4 / 4 | 4 / 4 |
| S14 | Heap with / without strip | 7.0 / 7.2 MiB | 165.2 / 172.3 MiB (WebContent footprint) |
| S13 | Find while streaming: matches before → after | 4 → 15 | 4 → 15 |
| S5 | Reconnect bytes, CDP body count (cross-check of the proxy) | 508.6 KiB | n/a on webkit |
| S11 | Blocks loaded in the typing chat | 2100 | 2100 |
| S11 | Keystroke → paint raw p50 / p95 (vsync wait included) | 15.6 ms / 15.9 ms | 15.0 ms / 16.0 ms |
| S11 | ArrowUp recall raw p50 / p95 | 8.9 ms / 10.5 ms | 10.0 ms / 11.0 ms |
| S12 | Repo files / listing bytes | 100000 / 709 KiB | 100000 / 650 KiB |
| S12 | `@` warm p50 / p95 | 12.2 ms / 13.2 ms | 12.0 ms / 13.0 ms |
| S12 | `@` cold runs | 425.9 ms, 359.4 ms, 358.4 ms | 418.0 ms, 355.0 ms, 360.0 ms |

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
