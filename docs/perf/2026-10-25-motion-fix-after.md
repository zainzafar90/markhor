# Markhor benchmark: motion-fix-after

Run 2026-10-25T11:04:00.991Z on commit `ca7134b+dirty` with `pnpm bench`. 0 of 27 gates failed.

Full run: 50,000 messages per seeded chat, 100 warm switches, 2000 blocks scrolled in 30 s, 5 chats streaming at 80 tokens/s for 300 s, 100 switch and reconnect cycles, 60 s offline at 60 s, 5 cold opens, 50 preloaded switches across 7 chats of 2,000 messages (300 ms hover).

## Gates

| Scenario | Gate | Target | Measured | Result |
| --- | --- | --- | --- | --- |
| S1 | Warm switch p95 | ≤ 100 ms | 25.6 ms | pass |
| S1 | First page blocks | ≤ 100 | 100 | pass |
| S1 | First page size | ≤ 256 KiB | 193.5 KiB | pass |
| S2 | Scroll FPS, average | ≥ 55 | 60.1 | pass |
| S2 | Long tasks > 50 ms, steady state | none | none | pass |
| S3 | Event → paint p95, client A | ≤ 50 ms | 39.4 ms (4424 samples) | pass |
| S3 | Event → paint p95, client B | ≤ 50 ms | 41.3 ms (4453 samples) | pass |
| S3 | Server RSS, max | ≤ 250 MiB | 23.6 MiB | pass |
| S3 | Client A heap growth | ≤ +16.9 MiB (16 MiB cache cap + 15%) | 6.0 → 20.1 MiB (+14.2) | pass |
| S3 | Client A heap | ≤ 250 MiB | 20.1 MiB | pass |
| S3 | Client B heap growth | ≤ +16.9 MiB (16 MiB cache cap + 15%) | 5.9 → 16.1 MiB (+10.2) | pass |
| S3 | Client B heap | ≤ 250 MiB | 16.1 MiB | pass |
| S4 | After 10 warm-up cycles heap growth | ≤ +17.2 MiB (16 MiB cache cap + 15%) | 7.9 → 14.6 MiB (+6.7) | pass |
| S4 | After 10 warm-up cycles heap | ≤ 250 MiB | 14.6 MiB | pass |
| S4 | Switch and reconnect cycles done during S3 | 100 | 100 | pass |
| S5 | Bytes on reconnect after 60 s offline | ≤ 2 × missed event bytes + 16 KiB | 2078.3 KiB for 2038.0 KiB missed (1.02×) | pass |
| S6 | Cold open → first painted rows, with snapshot | ≤ 400 ms | 35.7 ms (median of 5) | pass |
| S6 | Cold open → first painted rows, without snapshot | ≤ 800 ms | 74.8 ms (median of 5) | pass |
| S7 | Warm switch p95, click at frame start → painted | ≤ 16 ms | 12.3 ms (100 switches) | pass |
| S7 | Preloaded switch p95 (hover 300 ms, then click) | ≤ 50 ms | 12.8 ms (50 switches) | pass |
| S8 | Probe self-check: sees a scroll set in a later observer pass | ≥ 90% of ≥ 30 frames | 60 of 60 | pass |
| S8 | Frames off the bottom right after send (last layout pass) | 0 | 0 of 91 (worst 0 px) | pass |
| S8 | Frames off the bottom while following a stream (last layout pass) | 0 | 0 of 241 (worst 0 px) | pass |
| S8 | Every row rewraps at once while following: stays at the bottom | 0 frames off, gap ≤ 2 px after | 0 of 90 off (worst 0 px), gap after 0 px | pass |
| S8 | Newest row and Working line on screen, not overlapping, while streaming | 0 overlapping, 0 missing | 0 overlapping of 241 valid, 0 missing | pass |
| S8 | Scrolled up during a stream: a visible row holds its screen position | ≤ 1 px drift over 1 s | 0 px | pass |
| S8 | Scrolled up during a stream: stays away from the bottom | gap ≥ 250 px after 1 s | 1525 px | pass |

## Other numbers

| Scenario | What | Value |
| --- | --- | --- |
| S1 | Cold open (navigation → painted) | 234.2 ms |
| S1 | Cold switch to the second chat | 23.5 ms |
| S1 | Warm switch p50 / max | 21.6 ms / 26.2 ms (100 switches) |
| S2 | Scroll run | 2085 blocks of 2100 loaded, 30.0 s, 19267 px/s, 1803 frames |
| S3 | Event → paint p50 / max, A and B | 10.6 ms / 75.5 ms; 12.7 ms / 77.9 ms |
| S3 | Server RSS mean / samples | 19.1 MiB / 299 |
| S3 | JS heap A, B (after warm-up → end) | 6.0 MiB → 20.1 MiB; 5.9 MiB → 16.1 MiB |
| S4 | Switch p95 / reconnect p95 under load | 22.5 ms / 1344.0 ms |
| S4 | JS heap A (after warm-up → end) | 7.9 MiB → 14.6 MiB |
| S5 | Missed events / catch-up time / requests | 4931 / 1048.0 ms / /v1/conversations, /v1/projects, /v1/worktrees, /v1/settings/warm-chats, /v1/conversations/01a172bc-ded8-7ba0-81c0-e13c32fa8311/usage, /v1/events |
| S6 | Cold open runs, ms (without / with snapshot) | 76, 74, 76, 75, 73 / 43, 36, 36, 34, 36 |
| S6 | Reopens whose first paint was the snapshot | 5 of 5 (phases: syncing, syncing, syncing, syncing, syncing) |
| S7 | Warm switch, frame start → painted, p50 / max | 11.2 ms / 13.3 ms |
| S7 | Preloaded switch p50 / max | 11.9 ms / 13.0 ms |
| S7 | Hovers that started the target's page load | 50 of 50 |
| S7 | Cold switch without hover, p50 / p95 (for comparison) | 26.4 ms / 27.7 ms (50 switches) |
| S8 | Painted frames where the transcript shrank | 0 of 241 (worst 0 px) |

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
