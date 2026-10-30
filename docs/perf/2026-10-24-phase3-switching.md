# Markhor benchmark: phase3-switching

Run 2026-10-24T12:50:39.279Z on commit `5856d28` with `pnpm bench`. 1 of 20 gates failed.

Full run: 50,000 messages per seeded chat, 100 warm switches, 2000 blocks scrolled in 30 s, 5 chats streaming at 80 tokens/s for 300 s, 100 switch and reconnect cycles, 60 s offline at 60 s, 5 cold opens, 50 preloaded switches across 7 chats of 2,000 messages (300 ms hover).

## Gates

| Scenario | Gate | Target | Measured | Result |
| --- | --- | --- | --- | --- |
| S1 | Warm switch p95 | ≤ 100 ms | 17.5 ms | pass |
| S1 | First page blocks | ≤ 100 | 100 | pass |
| S1 | First page size | ≤ 256 KiB | 196.9 KiB | pass |
| S2 | Scroll FPS, average | ≥ 55 | 60.0 | pass |
| S2 | Long tasks > 50 ms, steady state | none | none | pass |
| S3 | Event → paint p95, client A | ≤ 50 ms | 16.1 ms (4751 samples) | pass |
| S3 | Event → paint p95, client B | ≤ 50 ms | 19.9 ms (4744 samples) | pass |
| S3 | Server RSS, max | ≤ 250 MiB | 19.5 MiB | pass |
| S3 | Client A heap growth | ≤ +16.7 MiB (16 MiB cache cap + 15%) | 4.5 → 17.3 MiB (+12.9) | pass |
| S3 | Client A heap | ≤ 250 MiB | 17.3 MiB | pass |
| S3 | Client B heap growth | ≤ +16.7 MiB (16 MiB cache cap + 15%) | 4.5 → 13.8 MiB (+9.4) | pass |
| S3 | Client B heap | ≤ 250 MiB | 13.8 MiB | pass |
| S4 | After 10 warm-up cycles heap growth | ≤ +16.9 MiB (16 MiB cache cap + 15%) | 5.9 → 12.0 MiB (+6.2) | pass |
| S4 | After 10 warm-up cycles heap | ≤ 250 MiB | 12.0 MiB | pass |
| S4 | Switch and reconnect cycles done during S3 | 100 | 100 | pass |
| S5 | Bytes on reconnect after 60 s offline | ≤ 2 × missed event bytes + 16 KiB | 2147.1 KiB for 2109.9 KiB missed (1.02×) | pass |
| S6 | Cold open → first painted rows, with snapshot | ≤ 400 ms | 29.4 ms (median of 5) | pass |
| S6 | Cold open → first painted rows, without snapshot | ≤ 800 ms | 2043.2 ms (median of 5) | **FAIL** |
| S7 | Warm switch p95, click at frame start → painted | ≤ 16 ms | 6.7 ms (100 switches) | pass |
| S7 | Preloaded switch p95 (hover 300 ms, then click) | ≤ 50 ms | 18.5 ms (50 switches) | pass |

## Other numbers

| Scenario | What | Value |
| --- | --- | --- |
| S1 | Cold open (navigation → painted) | 7731.1 ms |
| S1 | Cold switch to the second chat | 6737.8 ms |
| S1 | Warm switch p50 / max | 15.7 ms / 36.4 ms (100 switches) |
| S2 | Scroll run | 2096 blocks of 2100 loaded, 30.0 s, 21091 px/s, 1802 frames |
| S3 | Event → paint p50 / max, A and B | 9.9 ms / 25.5 ms; 13.4 ms / 29.6 ms |
| S3 | Server RSS mean / samples | 16.2 MiB / 299 |
| S3 | JS heap A, B (after warm-up → end) | 4.5 MiB → 17.3 MiB; 4.5 MiB → 13.8 MiB |
| S4 | Switch p95 / reconnect p95 under load | 17.6 ms / 1295.0 ms |
| S4 | JS heap A (after warm-up → end) | 5.9 MiB → 12.0 MiB |
| S5 | Missed events / catch-up time / requests | 5120 / 1047.0 ms / /v1/conversations, /v1/events |
| S6 | Cold open runs, ms (without / with snapshot) | 4243, 109, 4926, 2043, 299 / 43, 30, 29, 29, 29 |
| S6 | Reopens whose first paint was the snapshot | 5 of 5 (phases: syncing, syncing, syncing, syncing, syncing) |
| S7 | Warm switch, frame start → painted, p50 / max | 6.2 ms / 7.2 ms |
| S7 | Preloaded switch p50 / max | 13.6 ms / 19.5 ms |
| S7 | Hovers that started the target's page load | 50 of 50 |
| S7 | Cold switch without hover, p50 / p95 (for comparison) | 23.5 ms / 100.8 ms (50 switches) |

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

## Reading this run

- **S6 without a snapshot failed (median 2043 ms).** The five runs were 4243, 109, 4926, 2043 and 299 ms; the fast
  runs show the client paints well inside the gate once the page arrives. The slow ones wait on the server's newest
  page: on a fresh 2 × 50,000 server, `curl` timed that request at 3.6 s, then 0.8 s, then 30 ms as the database
  warmed. Other builds shared the machine during the run (load average 6–8), and S1's cold switch shows the same
  effect (6738 ms here, 136 ms in `markdown-full-fixed`). The gate was not changed.
- **S7 warm switch** clicks at a frame's start. The S1 warm switch (click at any time, p95 17.5 ms) includes up to
  one frame of waiting for vsync, so a 16 ms p95 is out of reach by that method alone.
