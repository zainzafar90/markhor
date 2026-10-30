# Markhor benchmark: checkpoints

Run 2026-10-25T18:39:37.503Z on commit `9b362dd+dirty` with `pnpm bench --group checkpoints`. 0 of 7 gates failed, 0 warned.

- Chromium: 156.0.8078.4 (Playwright, headless)
- WebKit: not run

Full run: 50,000 messages per seeded chat, 100 warm switches, 2000 blocks scrolled in 30 s, 5 chats streaming at 80 tokens/s for 300 s, 100 switch and reconnect cycles, 60 s offline at 60 s, 5 cold opens, 50 preloaded switches across 7 chats of 2,000 messages (300 ms hover).

## Gates

| Scenario | Gate | Class | Target | Chrome | WebKit | Ratio | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S19 | Start snapshot, 10,000-file repo, 5 files changed | Shared | p95 ≤ 150 ms | 84.0 ms (29 turns) | not measured (WebKit not run) | — | pass |
| S19 | Start snapshot, 100,000-file repo, 5 files changed | Shared | p95 ≤ 600 ms | 452.0 ms (29 turns) | not measured (WebKit not run) | — | pass |
| S19 | Cold first start snapshot, 100,000 files | Shared | ≤ 2000 ms or skipped | 411.0 ms | not measured (WebKit not run) | — | pass |
| S19 | End snapshot recorded, 10,000-file repo, 5 files changed | Shared | p95 ≤ 300 ms | 93.0 ms (30 turns) | not measured (WebKit not run) | — | pass |
| S19 | Store growth, 100 turns of 5 files of 20 KiB | Shared | ≤ 15 MiB | 8.5 MiB of bytes, 11.4 MiB of disk blocks | not measured (WebKit not run) | — | pass |
| S19 | Checkout .git growth after the turns (hard fail) | Shared | 0 bytes | 0 bytes, 0 entries | not measured (WebKit not run) | — | pass |
| S19 | Server RSS growth during snapshots | Shared | ≤ 32 MiB | 2.2 MiB worst of both repos | not measured (WebKit not run) | — | pass |

## Other numbers

| Scenario | What | Chrome | WebKit |
| --- | --- | --- | --- |
| S19 | Median, 10,000-file repo, 5 files changed | 73.0 ms start, 80.0 ms end | — |
| S19 | Median, 100,000-file repo, 5 files changed | 384.0 ms start, 383.0 ms end | — |
| S19 | Idle cost | none: no watcher and no timer (S6 idle is unchanged) | — |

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
- **Checkpoints group (S19):** no browser. A fresh `markhor serve --harness fake` per repo, with the repo under `$HOME` (the server opens only folders there) and one committed project chat. Each turn first changes five files, then sends a message; the times are the server's own `checkpoint captured` log lines (`elapsed_ms`: from the hook to the row being written). The first start snapshot is the cold one; the p95 is over the warm turns after it.
- **Store growth:** 100 turns, each rewriting five files with 20 KiB of fresh bytes; the sum of file sizes under `<data>/checkpoints`, with the disk blocks (`st_blocks`, what `du` shows) as a note.
- **Checkout `.git`:** total bytes and entry count of the checkout's `.git` before the first and after the last turn. Any difference fails the gate.
- **Server RSS:** `ps -o rss=` every 10 ms during the turns, against a sample taken before the first.
