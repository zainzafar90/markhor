# Markhor benchmark: quick-composer

Run 2026-10-25T12:31:31.272Z on commit `593a38d` with `pnpm bench` --quick. 0 of 36 gates failed.

Quick run: 50,000 messages per seeded chat, 20 warm switches, 500 blocks scrolled in 10 s, 5 chats streaming at 80 tokens/s for 60 s, 10 switch and reconnect cycles, 15 s offline at 20 s, 3 cold opens, 14 preloaded switches across 7 chats of 2,000 messages (300 ms hover).

## Gates

| Scenario | Gate | Target | Measured | Result |
| --- | --- | --- | --- | --- |
| S1 | Warm switch p95 | ≤ 100 ms | 29.3 ms | pass |
| S1 | First page blocks | ≤ 100 | 100 | pass |
| S1 | First page size | ≤ 256 KiB | 197.8 KiB | pass |
| S2 | Scroll FPS, average | ≥ 55 | 60.1 | pass |
| S2 | Long tasks > 50 ms, steady state | none | none | pass |
| S3 | Event → paint p95, client A | ≤ 50 ms | 16.9 ms (818 samples) | pass |
| S3 | Event → paint p95, client B | ≤ 50 ms | 30.6 ms (808 samples) | pass |
| S3 | Server RSS, max | ≤ 250 MiB | 20.1 MiB | pass |
| S3 | Client A heap growth | ≤ +16.8 MiB (16 MiB cache cap + 15%) | 5.6 → 9.3 MiB (+3.7) | pass |
| S3 | Client A heap | ≤ 250 MiB | 9.3 MiB | pass |
| S3 | Client B heap growth | ≤ +16.9 MiB (16 MiB cache cap + 15%) | 5.7 → 8.3 MiB (+2.6) | pass |
| S3 | Client B heap | ≤ 250 MiB | 8.3 MiB | pass |
| S4 | After 1 warm-up cycles heap growth | ≤ +16.9 MiB (16 MiB cache cap + 15%) | 6.2 → 7.3 MiB (+1.1) | pass |
| S4 | After 1 warm-up cycles heap | ≤ 250 MiB | 7.3 MiB | pass |
| S4 | Switch and reconnect cycles done during S3 | 10 | 10 | pass |
| S5 | Bytes on reconnect after 15 s offline | ≤ 2 × missed event bytes + 16 KiB | 512.3 KiB for 505.4 KiB missed (1.01×) | pass |
| S6 | Cold open → first painted rows, with snapshot | ≤ 400 ms | 60.3 ms (median of 3) | pass |
| S6 | Cold open → first painted rows, without snapshot | ≤ 800 ms | 78.6 ms (median of 3) | pass |
| S7 | Warm switch p95, click at frame start → painted | ≤ 16 ms | 11.9 ms (20 switches) | pass |
| S7 | Preloaded switch p95 (hover 300 ms, then click) | ≤ 50 ms | 27.9 ms (14 switches) | pass |
| S8 | Probe self-check: sees a scroll set in a later observer pass | ≥ 90% of ≥ 30 frames | 60 of 60 | pass |
| S8 | Frames off the bottom right after send (last layout pass) | 0 | 0 of 90 (worst 0 px) | pass |
| S8 | Frames off the bottom while following a stream (last layout pass) | 0 | 0 of 240 (worst 0 px) | pass |
| S8 | Every row rewraps at once while following: stays at the bottom | 0 frames off, gap ≤ 2 px after | 0 of 90 off (worst 0 px), gap after 0 px | pass |
| S8 | Newest row and Working line on screen, not overlapping, while streaming | 0 overlapping, 0 missing | 0 overlapping of 240 valid, 0 missing | pass |
| S8 | Scrolled up during a stream: a visible row holds its screen position | ≤ 1 px drift over 1 s | 0 px | pass |
| S8 | Scrolled up during a stream: stays away from the bottom | gap ≥ 250 px after 1 s | 1502 px | pass |
| S11 | Keystroke → paint p95, menu closed, frame-aligned | ≤ 16 ms | 3.0 ms (100 samples) | pass |
| S11 | `/` → menu rows painted p95, cached list | ≤ 50 ms | 13.3 ms (20 samples) | pass |
| S11 | ArrowUp → recalled prompt painted p95, frame-aligned | ≤ 16 ms | 2.8 ms (50 samples) | pass |
| S11 | Stash save → box cleared p95, local server | ≤ 300 ms | 30.0 ms (10 samples) | pass |
| S12 | `@` query → rows p95, 100k-file repo, warm | ≤ 100 ms | 13.3 ms (50 samples) | pass |
| S12 | `@` first query → rows, cold index, worst run | ≤ 500 ms | 360.2 ms (3 runs) | pass |
| S12 | File-list requests during warm queries | 0 | 0 | pass |
| S12 | Cut results say so | a note | Searching the first 25,000 files only | pass |
| S12 | Server RSS with an `@` listing | ≤ 250 MiB | 23.1 MiB | pass |

## Other numbers

| Scenario | What | Value |
| --- | --- | --- |
| S1 | Cold open (navigation → painted) | 147.8 ms |
| S1 | Cold switch to the second chat | 17.8 ms |
| S1 | Warm switch p50 / max | 23.7 ms / 32.7 ms (20 switches) |
| S2 | Scroll run | 506 blocks of 600 loaded, 10.0 s, 14708 px/s, 602 frames |
| S3 | Event → paint p50 / max, A and B | 9.1 ms / 47.2 ms; 13.3 ms / 30.6 ms |
| S3 | Server RSS mean / samples | 18.4 MiB / 60 |
| S3 | JS heap A, B (after warm-up → end) | 5.6 MiB → 9.3 MiB; 5.7 MiB → 8.3 MiB |
| S4 | Switch p95 / reconnect p95 under load | 17.3 ms / 1328.0 ms |
| S4 | JS heap A (after warm-up → end) | 6.2 MiB → 7.3 MiB |
| S5 | Missed events / catch-up time / requests | 1222 / 106.0 ms / /v1/peers, /v1/conversations, /v1/projects, /v1/settings/warm-chats, /v1/conversations/01a1730c-4a75-7237-a1c8-5bbe860aacc5/usage, /v1/worktrees, /v1/events |
| S6 | Cold open runs, ms (without / with snapshot) | 79, 79, 77 / 40, 65, 60 |
| S6 | Reopens whose first paint was the snapshot | 3 of 3 (phases: syncing, syncing, syncing) |
| S7 | Warm switch, frame start → painted, p50 / max | 11.5 ms / 12.0 ms |
| S7 | Preloaded switch p50 / max | 18.5 ms / 27.9 ms |
| S7 | Hovers that started the target's page load | 14 of 14 |
| S7 | Cold switch without hover, p50 / p95 (for comparison) | 26.4 ms / 27.3 ms (14 switches) |
| S8 | Painted frames where the transcript shrank | 0 of 240 (worst 0 px) |
| S11 | Blocks loaded in the typing chat | 2100 |
| S11 | Keystroke → paint raw p50 / p95 (vsync wait included) | 15.2 ms / 16.0 ms |
| S11 | ArrowUp recall raw p50 / p95 | 12.9 ms / 14.1 ms |
| S12 | Repo files / listing bytes | 100000 / 682 KiB |
| S12 | `@` warm p50 / p95 | 12.5 ms / 13.3 ms |
| S12 | `@` cold runs | 360.2 ms, 315.8 ms, 359.7 ms |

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
- **Composer keys (S11):** a capture `keydown` listener notes the dispatch time, a `MessageChannel` turn posted there marks the end of the key's handlers and render, then `requestAnimationFrame` plus a `MessageChannel` turn marks the paint. Frame-aligned = (render done − dispatch) + (paint − that frame's start), the S3 start (when JS receives the input) without the vsync wait, as S7 does. Raw runs from `event.timeStamp`: headless Chromium dispatches keys about one frame after it, on `main` too. The chat has every seeded page loaded first.
- **`@` files (S12):** a git repo of 100k tracked files; cold = a fresh server and browser, `@` to the first painted rows; warm = 50 queries, last key to rows whose listbox `data-query` matches.
