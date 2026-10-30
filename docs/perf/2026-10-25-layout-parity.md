# Markhor benchmark: layout-parity

Run 2026-10-25T12:13:55.383Z on commit `129c845` with `pnpm bench`. 0 of 34 gates failed.

Full run: 50,000 messages per seeded chat, 100 warm switches, 2000 blocks scrolled in 30 s, 5 chats streaming at 80 tokens/s for 300 s, 100 switch and reconnect cycles, 60 s offline at 60 s, 5 cold opens, 50 preloaded switches across 7 chats of 2,000 messages (300 ms hover).

## Gates

| Scenario | Gate | Target | Measured | Result |
| --- | --- | --- | --- | --- |
| S1 | Warm switch p95 | ≤ 100 ms | 27.2 ms | pass |
| S1 | First page blocks | ≤ 100 | 100 | pass |
| S1 | First page size | ≤ 256 KiB | 196.4 KiB | pass |
| S2 | Scroll FPS, average | ≥ 55 | 60.0 | pass |
| S2 | Long tasks > 50 ms, steady state | none | none | pass |
| S3 | Event → paint p95, client A | ≤ 50 ms | 38.4 ms (4700 samples) | pass |
| S3 | Event → paint p95, client B | ≤ 50 ms | 40.4 ms (4716 samples) | pass |
| S3 | Server RSS, max | ≤ 250 MiB | 26.0 MiB | pass |
| S3 | Client A heap growth | ≤ +16.9 MiB (16 MiB cache cap + 15%) | 6.1 → 22.3 MiB (+16.2) | pass |
| S3 | Client A heap | ≤ 250 MiB | 22.3 MiB | pass |
| S3 | Client B heap growth | ≤ +16.9 MiB (16 MiB cache cap + 15%) | 6.1 → 16.2 MiB (+10.0) | pass |
| S3 | Client B heap | ≤ 250 MiB | 16.2 MiB | pass |
| S4 | After 10 warm-up cycles heap growth | ≤ +17.2 MiB (16 MiB cache cap + 15%) | 7.8 → 14.5 MiB (+6.7) | pass |
| S4 | After 10 warm-up cycles heap | ≤ 250 MiB | 14.5 MiB | pass |
| S4 | Switch and reconnect cycles done during S3 | 100 | 100 | pass |
| S5 | Bytes on reconnect after 60 s offline | ≤ 2 × missed event bytes + 16 KiB | 2122.1 KiB for 2082.3 KiB missed (1.02×) | pass |
| S6 | Cold open → first painted rows, with snapshot | ≤ 400 ms | 43.6 ms (median of 5) | pass |
| S6 | Cold open → first painted rows, without snapshot | ≤ 800 ms | 75.8 ms (median of 5) | pass |
| S7 | Warm switch p95, click at frame start → painted | ≤ 16 ms | 13.3 ms (100 switches) | pass |
| S7 | Preloaded switch p95 (hover 300 ms, then click) | ≤ 50 ms | 25.5 ms (50 switches) | pass |
| S8 | Probe self-check: sees a scroll set in a later observer pass | ≥ 90% of ≥ 30 frames | 60 of 60 | pass |
| S8 | Frames off the bottom right after send (last layout pass) | 0 | 0 of 90 (worst 0 px) | pass |
| S8 | Frames off the bottom while following a stream (last layout pass) | 0 | 0 of 240 (worst 0 px) | pass |
| S8 | Every row rewraps at once while following: stays at the bottom | 0 frames off, gap ≤ 2 px after | 0 of 90 off (worst 0 px), gap after 0 px | pass |
| S8 | Newest row and Working line on screen, not overlapping, while streaming | 0 overlapping, 0 missing | 0 overlapping of 240 valid, 0 missing | pass |
| S8 | Scrolled up during a stream: a visible row holds its screen position | ≤ 1 px drift over 1 s | 0 px | pass |
| S8 | Scrolled up during a stream: stays away from the bottom | gap ≥ 250 px after 1 s | 1503 px | pass |
| S17 | Chat column with the panel open, 1400 to 700 px | ≥ 480 px beside a column, else a sheet | 0 of 21 squeezed, 0 without a panel, narrowest beside a column 484 px | pass |
| S17 | Frames off the bottom while following a stream through the sweep | 0, gap ≤ 2 px after | 0 of 374 (worst 0 px), gap after 0 px | pass |
| S17 | Pinned and idle, the window gets shorter: stays at the bottom | worst gap ≤ 2 px | 0 px | pass |
| S17 | Scrolled up, widening 700 to 1400 px: a visible row holds its place | ≤ 1 px drift, not pulled back to the bottom | 0 px over 276 frames, gap after 131 px | pass |
| S17 | Shell boxes settle in the frame of each resize | longest run of moving frames ≤ 1 | 1 (375 frames) | pass |
| S17 | Main-thread task through the sweep (Chromium trace) | ≤ 16 ms | worst 4.7 ms, 0 over of 5251 | pass |
| S17 | Panel open to first paint | ≤ 100 ms | worst 9.7 ms of 2 | pass |

## Other numbers

| Scenario | What | Value |
| --- | --- | --- |
| S1 | Cold open (navigation → painted) | 237.4 ms |
| S1 | Cold switch to the second chat | 17.0 ms |
| S1 | Warm switch p50 / max | 22.2 ms / 29.1 ms (100 switches) |
| S2 | Scroll run | 2004 blocks of 2100 loaded, 30.0 s, 19005 px/s, 1802 frames |
| S3 | Event → paint p50 / max, A and B | 10.3 ms / 78.4 ms; 12.6 ms / 84.6 ms |
| S3 | Server RSS mean / samples | 22.9 MiB / 299 |
| S3 | JS heap A, B (after warm-up → end) | 6.1 MiB → 22.3 MiB; 6.1 MiB → 16.2 MiB |
| S4 | Switch p95 / reconnect p95 under load | 21.2 ms / 1325.0 ms |
| S4 | JS heap A (after warm-up → end) | 7.8 MiB → 14.5 MiB |
| S5 | Missed events / catch-up time / requests | 5045 / 1063.0 ms / /v1/conversations, /v1/projects, /v1/worktrees, /v1/peers, /v1/settings/warm-chats, /v1/conversations/01a172fd-24d6-7ad4-8882-5b41dc736762/usage, /v1/events |
| S6 | Cold open runs, ms (without / with snapshot) | 79, 75, 76, 76, 73 / 39, 42, 62, 44, 66 |
| S6 | Reopens whose first paint was the snapshot | 5 of 5 (phases: syncing, syncing, syncing, syncing, syncing) |
| S7 | Warm switch, frame start → painted, p50 / max | 12.0 ms / 15.5 ms |
| S7 | Preloaded switch p50 / max | 19.2 ms / 26.8 ms |
| S7 | Hovers that started the target's page load | 50 of 50 |
| S7 | Cold switch without hover, p50 / p95 (for comparison) | 26.2 ms / 27.5 ms (50 switches) |
| S8 | Painted frames where the transcript shrank | 0 of 240 (worst 0 px) |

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
