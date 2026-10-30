# Markhor benchmark: markdown-quick

Run 2026-10-24T10:44:57.873Z on commit `157612d+dirty` with `pnpm bench` --quick. 0 of 16 gates failed.

Quick run: 50,000 messages per seeded chat, 20 warm switches, 500 blocks scrolled in 10 s, 5 chats streaming at 80 tokens/s for 60 s, 10 switch and reconnect cycles, 15 s offline at 20 s.

## Gates

| Scenario | Gate | Target | Measured | Result |
| --- | --- | --- | --- | --- |
| S1 | Warm switch p95 | ≤ 100 ms | 19.4 ms | pass |
| S1 | First page blocks | ≤ 100 | 100 | pass |
| S1 | First page size | ≤ 256 KiB | 196.8 KiB | pass |
| S2 | Scroll FPS, average | ≥ 55 | 60.1 | pass |
| S2 | Long tasks > 50 ms, steady state | none | none | pass |
| S3 | Event → paint p95, client A | ≤ 50 ms | 16.5 ms (863 samples) | pass |
| S3 | Event → paint p95, client B | ≤ 50 ms | 17.1 ms (860 samples) | pass |
| S3 | Server RSS, max | ≤ 250 MiB | 15.9 MiB | pass |
| S3 | Client A heap growth | ≤ +16.6 MiB (16 MiB cache cap + 15%) | 3.9 → 7.4 MiB (+3.5) | pass |
| S3 | Client A heap | ≤ 250 MiB | 7.4 MiB | pass |
| S3 | Client B heap growth | ≤ +16.6 MiB (16 MiB cache cap + 15%) | 3.9 → 6.1 MiB (+2.2) | pass |
| S3 | Client B heap | ≤ 250 MiB | 6.1 MiB | pass |
| S4 | After 1 warm-up cycles heap growth | ≤ +16.6 MiB (16 MiB cache cap + 15%) | 4.3 → 5.8 MiB (+1.5) | pass |
| S4 | After 1 warm-up cycles heap | ≤ 250 MiB | 5.8 MiB | pass |
| S4 | Switch and reconnect cycles done during S3 | 10 | 10 | pass |
| S5 | Bytes on reconnect after 15 s offline | ≤ 2 × missed event bytes + 16 KiB | 532.4 KiB for 528.6 KiB missed (1.01×) | pass |

## Other numbers

| Scenario | What | Value |
| --- | --- | --- |
| S1 | Cold open (navigation → painted) | 1558.2 ms |
| S1 | Cold switch to the second chat | 214.5 ms |
| S1 | Warm switch p50 / max | 15.2 ms / 24.1 ms (20 switches) |
| S2 | Scroll run | 563 blocks of 600 loaded, 10.0 s, 16779 px/s, 602 frames |
| S3 | Event → paint p50 / max, A and B | 9.8 ms / 18.6 ms; 9.0 ms / 19.3 ms |
| S3 | Server RSS mean / samples | 14.4 MiB / 60 |
| S3 | JS heap A, B (after warm-up → end) | 3.9 MiB → 7.4 MiB; 3.9 MiB → 6.1 MiB |
| S4 | Switch p95 / reconnect p95 under load | 16.8 ms / 1310.0 ms |
| S4 | JS heap A (after warm-up → end) | 4.3 MiB → 5.8 MiB |
| S5 | Missed events / catch-up time / requests | 1283 / 102.0 ms / /v1/conversations, /v1/events |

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
