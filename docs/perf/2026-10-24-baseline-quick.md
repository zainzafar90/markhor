# Markhor benchmark: baseline-quick

Run 2026-10-24T10:39:14.843Z on commit `d85f773` with `pnpm bench` --quick. 2 of 13 gates failed.

Quick run: 50,000 messages per seeded chat, 20 warm switches, 500 blocks scrolled in 10 s, 5 chats streaming at 80 tokens/s for 60 s, 10 switch and reconnect cycles, 15 s offline at 20 s.

## Gates

| Scenario | Gate | Target | Measured | Result |
| --- | --- | --- | --- | --- |
| S1 | Warm switch p95 | ≤ 100 ms | 17.0 ms | pass |
| S1 | First page blocks | ≤ 100 | 100 | pass |
| S1 | First page size | ≤ 256 KiB | 195.4 KiB | pass |
| S2 | Scroll FPS, average | ≥ 55 | 60.2 | pass |
| S2 | Long tasks > 50 ms, steady state | none | none | pass |
| S3 | Event → paint p95, client A | ≤ 50 ms | 18.8 ms (857 samples) | pass |
| S3 | Event → paint p95, client B | ≤ 50 ms | 18.7 ms (859 samples) | pass |
| S3 | Server RSS, max | ≤ 250 MiB | 15.5 MiB | pass |
| S3 | Client A memory growth | ≤ 15% | 33.5% | **FAIL** |
| S3 | Client B memory growth | ≤ 15% | 19.6% | **FAIL** |
| S4 | Memory growth after 1 warm-up cycles | ≤ 15% | 12.0% | pass |
| S4 | Switch and reconnect cycles done during S3 | 10 | 10 | pass |
| S5 | Bytes on reconnect after 15 s offline | ≤ 2 × missed event bytes + 16 KiB | 527.1 KiB for 522.8 KiB missed (1.01×) | pass |

## Other numbers

| Scenario | What | Value |
| --- | --- | --- |
| S1 | Cold open (navigation → painted) | 3399.9 ms |
| S1 | Cold switch to the second chat | 778.7 ms |
| S1 | Warm switch p50 / max | 15.5 ms / 17.1 ms (20 switches) |
| S2 | Scroll run | 498 blocks of 600 loaded, 10.0 s, 14732 px/s, 602 frames |
| S3 | Event → paint p50 / max, A and B | 11.5 ms / 21.2 ms; 10.2 ms / 23.3 ms |
| S3 | Server RSS mean / samples | 13.8 MiB / 60 |
| S3 | JS heap A, B (after warm-up → end) | 3.3 MiB → 4.4 MiB; 3.3 MiB → 3.9 MiB |
| S4 | Switch p95 / reconnect p95 under load | 14.1 ms / 1294.0 ms |
| S4 | JS heap A (after warm-up → end) | 3.5 MiB → 4.0 MiB |
| S5 | Missed events / catch-up time / requests | 1268 / 104.0 ms / /v1/conversations, /v1/events |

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
