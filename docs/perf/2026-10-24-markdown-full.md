# Markhor benchmark: markdown-full

Run 2026-10-24T10:46:35.586Z on commit `bb8ab95` with `pnpm bench`. 2 of 16 gates failed.

Full run: 50,000 messages per seeded chat, 100 warm switches, 2000 blocks scrolled in 30 s, 5 chats streaming at 80 tokens/s for 300 s, 100 switch and reconnect cycles, 60 s offline at 60 s.

## Gates

| Scenario | Gate | Target | Measured | Result |
| --- | --- | --- | --- | --- |
| S1 | Warm switch p95 | ≤ 100 ms | 17.8 ms | pass |
| S1 | First page blocks | ≤ 100 | 100 | pass |
| S1 | First page size | ≤ 256 KiB | 195.5 KiB | pass |
| S2 | Scroll FPS, average | ≥ 55 | 60.0 | pass |
| S2 | Long tasks > 50 ms, steady state | none | none | pass |
| S3 | Event → paint p95, client A | ≤ 50 ms | 16.2 ms (4814 samples) | pass |
| S3 | Event → paint p95, client B | ≤ 50 ms | 28.0 ms (4822 samples) | pass |
| S3 | Server RSS, max | ≤ 250 MiB | 21.0 MiB | pass |
| S3 | Client A heap growth | ≤ +16.7 MiB (16 MiB cache cap + 15%) | 4.4 → 30.4 MiB (+26.0) | **FAIL** |
| S3 | Client A heap | ≤ 250 MiB | 30.4 MiB | pass |
| S3 | Client B heap growth | ≤ +16.7 MiB (16 MiB cache cap + 15%) | 4.4 → 13.7 MiB (+9.4) | pass |
| S3 | Client B heap | ≤ 250 MiB | 13.7 MiB | pass |
| S4 | After 10 warm-up cycles heap growth | ≤ +16.9 MiB (16 MiB cache cap + 15%) | 6.3 → 26.0 MiB (+19.7) | **FAIL** |
| S4 | After 10 warm-up cycles heap | ≤ 250 MiB | 26.0 MiB | pass |
| S4 | Switch and reconnect cycles done during S3 | 100 | 100 | pass |
| S5 | Bytes on reconnect after 60 s offline | ≤ 2 × missed event bytes + 16 KiB | 2164.5 KiB for 2124.8 KiB missed (1.02×) | pass |

## Other numbers

| Scenario | What | Value |
| --- | --- | --- |
| S1 | Cold open (navigation → painted) | 1266.9 ms |
| S1 | Cold switch to the second chat | 66.9 ms |
| S1 | Warm switch p50 / max | 15.7 ms / 18.1 ms (100 switches) |
| S2 | Scroll run | 2096 blocks of 2100 loaded, 30.0 s, 21731 px/s, 1802 frames |
| S3 | Event → paint p50 / max, A and B | 9.9 ms / 30.7 ms; 13.7 ms / 35.6 ms |
| S3 | Server RSS mean / samples | 17.6 MiB / 299 |
| S3 | JS heap A, B (after warm-up → end) | 4.4 MiB → 30.4 MiB; 4.4 MiB → 13.7 MiB |
| S4 | Switch p95 / reconnect p95 under load | 16.7 ms / 1298.0 ms |
| S4 | JS heap A (after warm-up → end) | 6.3 MiB → 26.0 MiB |
| S5 | Missed events / catch-up time / requests | 5159 / 1055.0 ms / /v1/conversations, /v1/events |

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
