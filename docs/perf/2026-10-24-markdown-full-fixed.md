# Markhor benchmark: markdown-full-fixed

Run 2026-10-24T11:14:48.780Z on commit `d921435` with `pnpm bench`. 0 of 16 gates failed.

Full run: 50,000 messages per seeded chat, 100 warm switches, 2000 blocks scrolled in 30 s, 5 chats streaming at 80 tokens/s for 300 s, 100 switch and reconnect cycles, 60 s offline at 60 s.

## Gates

| Scenario | Gate | Target | Measured | Result |
| --- | --- | --- | --- | --- |
| S1 | Warm switch p95 | ≤ 100 ms | 17.6 ms | pass |
| S1 | First page blocks | ≤ 100 | 100 | pass |
| S1 | First page size | ≤ 256 KiB | 197.0 KiB | pass |
| S2 | Scroll FPS, average | ≥ 55 | 60.0 | pass |
| S2 | Long tasks > 50 ms, steady state | none | none | pass |
| S3 | Event → paint p95, client A | ≤ 50 ms | 16.0 ms (4817 samples) | pass |
| S3 | Event → paint p95, client B | ≤ 50 ms | 19.6 ms (4811 samples) | pass |
| S3 | Server RSS, max | ≤ 250 MiB | 20.0 MiB | pass |
| S3 | Client A heap growth | ≤ +16.7 MiB (16 MiB cache cap + 15%) | 4.4 → 17.3 MiB (+12.9) | pass |
| S3 | Client A heap | ≤ 250 MiB | 17.3 MiB | pass |
| S3 | Client B heap growth | ≤ +16.7 MiB (16 MiB cache cap + 15%) | 4.4 → 13.8 MiB (+9.4) | pass |
| S3 | Client B heap | ≤ 250 MiB | 13.8 MiB | pass |
| S4 | After 10 warm-up cycles heap growth | ≤ +16.9 MiB (16 MiB cache cap + 15%) | 5.8 → 11.8 MiB (+6.1) | pass |
| S4 | After 10 warm-up cycles heap | ≤ 250 MiB | 11.8 MiB | pass |
| S4 | Switch and reconnect cycles done during S3 | 100 | 100 | pass |
| S5 | Bytes on reconnect after 60 s offline | ≤ 2 × missed event bytes + 16 KiB | 2159.0 KiB for 2121.1 KiB missed (1.02×) | pass |

## Other numbers

| Scenario | What | Value |
| --- | --- | --- |
| S1 | Cold open (navigation → painted) | 2262.1 ms |
| S1 | Cold switch to the second chat | 135.9 ms |
| S1 | Warm switch p50 / max | 15.7 ms / 23.2 ms (100 switches) |
| S2 | Scroll run | 2096 blocks of 2100 loaded, 30.0 s, 21881 px/s, 1802 frames |
| S3 | Event → paint p50 / max, A and B | 10.1 ms / 21.0 ms; 13.3 ms / 29.5 ms |
| S3 | Server RSS mean / samples | 16.4 MiB / 299 |
| S3 | JS heap A, B (after warm-up → end) | 4.4 MiB → 17.3 MiB; 4.4 MiB → 13.8 MiB |
| S4 | Switch p95 / reconnect p95 under load | 16.1 ms / 1295.0 ms |
| S4 | JS heap A (after warm-up → end) | 5.8 MiB → 11.8 MiB |
| S5 | Missed events / catch-up time / requests | 5149 / 1048.0 ms / /v1/conversations, /v1/events |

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
