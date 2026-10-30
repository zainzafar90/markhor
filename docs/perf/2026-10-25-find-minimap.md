# Markhor benchmark: find-minimap

Run 2026-10-25T13:04:45.481Z on commit `46ffbbd+dirty` with `pnpm bench`. 0 of 45 gates failed.

Full run: 50,000 messages per seeded chat, 100 warm switches, 2000 blocks scrolled in 30 s, 5 chats streaming at 80 tokens/s for 300 s, 100 switch and reconnect cycles, 60 s offline at 60 s, 5 cold opens, 50 preloaded switches across 7 chats of 2,000 messages (300 ms hover).

## Gates

| Scenario | Gate | Target | Measured | Result |
| --- | --- | --- | --- | --- |
| S1 | Warm switch p95 | ≤ 100 ms | 27.8 ms | pass |
| S1 | First page blocks | ≤ 100 | 100 | pass |
| S1 | First page size | ≤ 256 KiB | 197.3 KiB | pass |
| S2 | Scroll FPS, average | ≥ 55 | 60.0 | pass |
| S2 | Long tasks > 50 ms, steady state | none | none | pass |
| S3 | Event → paint p95, client A | ≤ 50 ms | 39.6 ms (4574 samples) | pass |
| S3 | Event → paint p95, client B | ≤ 50 ms | 34.8 ms (4609 samples) | pass |
| S3 | Server RSS, max | ≤ 250 MiB | 23.8 MiB | pass |
| S3 | Client A heap growth | ≤ +16.9 MiB (16 MiB cache cap + 15%) | 6.2 → 20.1 MiB (+14.0) | pass |
| S3 | Client A heap | ≤ 250 MiB | 20.1 MiB | pass |
| S3 | Client B heap growth | ≤ +16.9 MiB (16 MiB cache cap + 15%) | 6.1 → 16.2 MiB (+10.1) | pass |
| S3 | Client B heap | ≤ 250 MiB | 16.2 MiB | pass |
| S4 | After 10 warm-up cycles heap growth | ≤ +17.2 MiB (16 MiB cache cap + 15%) | 8.0 → 14.7 MiB (+6.6) | pass |
| S4 | After 10 warm-up cycles heap | ≤ 250 MiB | 14.7 MiB | pass |
| S4 | Switch and reconnect cycles done during S3 | 100 | 100 | pass |
| S5 | Bytes on reconnect after 60 s offline | ≤ 2 × missed event bytes + 16 KiB | 2074.6 KiB for 2034.7 KiB missed (1.02×) | pass |
| S6 | Cold open → first painted rows, with snapshot | ≤ 400 ms | 49.4 ms (median of 5) | pass |
| S6 | Cold open → first painted rows, without snapshot | ≤ 800 ms | 77.4 ms (median of 5) | pass |
| S7 | Warm switch p95, click at frame start → painted | ≤ 16 ms | 12.6 ms (100 switches) | pass |
| S7 | Preloaded switch p95 (hover 300 ms, then click) | ≤ 50 ms | 26.2 ms (50 switches) | pass |
| S8 | Probe self-check: sees a scroll set in a later observer pass | ≥ 90% of ≥ 30 frames | 60 of 60 | pass |
| S8 | Frames off the bottom right after send (last layout pass) | 0 | 0 of 90 (worst 0 px) | pass |
| S8 | Frames off the bottom while following a stream (last layout pass) | 0 | 0 of 240 (worst 0 px) | pass |
| S8 | Every row rewraps at once while following: stays at the bottom | 0 frames off, gap ≤ 2 px after | 0 of 90 off (worst 0 px), gap after 0 px | pass |
| S8 | Newest row and Working line on screen, not overlapping, while streaming | 0 overlapping, 0 missing | 0 overlapping of 240 valid, 0 missing | pass |
| S8 | Scrolled up during a stream: a visible row holds its screen position | ≤ 1 px drift over 1 s | 0 px | pass |
| S8 | Scrolled up during a stream: stays away from the bottom | gap ≥ 250 px after 1 s | 1502 px | pass |
| S13 | Typing stops → count painted ("turn 2", 5067/6111) | < 150 ms | 115.7 ms (20 samples) | pass |
| S13 | Same, 3-letter word ("seq", 21499/22431) | < 150 ms | 78.8 ms (20 samples) | pass |
| S13 | First find reply on the wire | < 64 KiB | 24.0 KiB | pass |
| S13 | Enter → match painted, loaded | < 100 ms | 36.9 ms (50 samples) | pass |
| S13 | Enter → match painted, page load | < 250 ms | 60.7 ms (20 samples) | pass |
| S13 | DOM nodes touched per step (not row mounting) | ≤ 40 | 4 | pass |
| S13 | Long tasks > 50 ms over the Enter run | none | none | pass |
| S13 | Scroll FPS with highlights on | ≥ 55 | 60.0 | pass |
| S13 | Long tasks while scrolling with highlights | none | none | pass |
| S14 | Chat ready → strip painted | < 50 ms | 37.6 ms (10 samples) | pass |
| S14 | Strip DOM nodes (89 marks, pitch ≥ 6.0 px) | ≤ 400, pitch ≥ 6 px | 90 | pass |
| S14 | Heap with strip vs without | ≤ +1 MiB | +0.84 MiB | pass |
| S14 | Click → turn painted, loaded | < 100 ms | 18.5 ms (10 samples) | pass |
| S14 | Click → turn painted, page load | < 250 ms | 45.9 ms (10 samples) | pass |
| S14 | Strip renders per streamed token (30 s stream) | 0 renders that change no mark | 0 idle of 1 renders | pass |
| S13 | Event → paint p95 with find open on a matching stream | ≤ 50 ms | 17.6 ms (467 samples) | pass |
| S13 | Streamed matches counted; view kept following | total grows, at bottom | 4 → 43, at bottom | pass |
| S14 | Long tasks while streaming with find and strip | none | none | pass |

## Other numbers

| Scenario | What | Value |
| --- | --- | --- |
| S1 | Cold open (navigation → painted) | 108.1 ms |
| S1 | Cold switch to the second chat | 19.2 ms |
| S1 | Warm switch p50 / max | 22.9 ms / 31.8 ms (100 switches) |
| S2 | Scroll run | 2096 blocks of 2100 loaded, 30.0 s, 19554 px/s, 1802 frames |
| S3 | Event → paint p50 / max, A and B | 10.1 ms / 76.8 ms; 12.7 ms / 262.8 ms |
| S3 | Server RSS mean / samples | 20.3 MiB / 299 |
| S3 | JS heap A, B (after warm-up → end) | 6.2 MiB → 20.1 MiB; 6.1 MiB → 16.2 MiB |
| S4 | Switch p95 / reconnect p95 under load | 24.2 ms / 1315.0 ms |
| S4 | JS heap A (after warm-up → end) | 8.0 MiB → 14.7 MiB |
| S5 | Missed events / catch-up time / requests | 4920 / 1049.0 ms / /v1/projects, /v1/conversations, /v1/worktrees, /v1/peers, /v1/settings/warm-chats, /v1/conversations/01a1732d-aa6d-730f-9d3e-bbcc1d8cb688/usage, /v1/events |
| S6 | Cold open runs, ms (without / with snapshot) | 82, 76, 77, 80, 77 / 38, 55, 40, 53, 49 |
| S6 | Reopens whose first paint was the snapshot | 5 of 5 (phases: syncing, syncing, syncing, syncing, syncing) |
| S7 | Warm switch, frame start → painted, p50 / max | 12.0 ms / 13.5 ms |
| S7 | Preloaded switch p50 / max | 20.6 ms / 26.5 ms |
| S7 | Hovers that started the target's page load | 50 of 50 |
| S7 | Cold switch without hover, p50 / p95 (for comparison) | 26.6 ms / 28.7 ms (50 switches) |
| S8 | Painted frames where the transcript shrank | 0 of 240 (worst 0 px) |
| S13 | Count runs (ms) | 113, 112, 112, 116, 114, 111, 114, 112, 92, 93, 100, 112, 114, 113, 95, 95, 116, 105, 113, 112 |
| S13 | Enter samples loaded / page load; old-match steps without a load | 50 / 20; 0 |
| S14 | Strip first paint runs (ms) | 33, 20, 22, 21, 20, 10, 10, 10, 29, 38 |
| S14 | Click samples loaded / page load | 10 / 10 |
| S14 | Heap with / without strip | 5.2 / 4.4 MiB |
| S13 | Find while streaming: matches before → after | 4 → 43 |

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
