# Markhor benchmark: project-search

Run 2026-10-25T21:19:49.087Z on commit `29e585a+dirty` with `pnpm bench --group project-search`. 0 of 8 gates failed, 0 warned.

- Chromium: 156.0.8078.4 (Playwright, headless)
- WebKit: not run

Full run: 50,000 messages per seeded chat, 100 warm switches, 2000 blocks scrolled in 30 s, 5 chats streaming at 80 tokens/s for 300 s, 100 switch and reconnect cycles, 60 s offline at 60 s, 5 cold opens, 50 preloaded switches across 7 chats of 2,000 messages (300 ms hover).

## Gates

| Scenario | Gate | Class | Target | Chrome | WebKit | Ratio | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S26 | Project search, common word, 100,000-file repo | Shared | p95 ≤ 400 ms | 28.6 ms (40 searches) | not measured (WebKit not run) | — | pass |
| S26 | Project search, rare word, 100,000-file repo | Shared | p95 ≤ 250 ms | 20.3 ms (20 searches) | not measured (WebKit not run) | — | pass |
| S26 | First search after server start (page cache not purged) | Shared | ≤ 1500 ms | 751.3 ms | not measured (WebKit not run) | — | pass |
| S26 | Largest reply | Shared | ≤ 256 KiB | 41.7 KiB | not measured (WebKit not run) | — | pass |
| S26 | Server RSS growth during searches (index built) | Shared | ≤ 16 MiB | 0.5 MiB | not measured (WebKit not run) | — | pass |
| S26 | Server RSS added by the index (total cap) | Shared | ≤ 256 MiB | 98.6 MiB | not measured (WebKit not run) | — | pass |
| S26 | Server CPU over a quiet window with the index live | Shared | ≤ 50 ms | 0 ms in 5 s | not measured (WebKit not run) | — | pass |
| S26 | Child processes left after an aborted scan (hard fail) | Shared | 0 | 0 after 5 aborts | not measured (WebKit not run) | — | pass |

## Other numbers

| Scenario | What | Chrome | WebKit |
| --- | --- | --- | --- |
| S26 | Median, common word / rare word | 2.4 ms / 19.4 ms | — |
| S26 | Common word replies capped at 500 matches | 39 of 40 | — |
| S26 | Replies marked partial (time or byte cap) | 0 | — |
| S26 | Replies marked indexing after the first (should be 0) | 0 | — |
| S26 | Index build, first search until ready | 3204.2 ms for 100,000 files | — |
| S26 | First search answered by the scan fallback while the index built | true | — |
| S26 | Idle cost | no watcher; one 30 s reaper timer only while an index is live | — |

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
- **Project search group (S26):** no browser. A fresh `markhor serve --harness fake`, one committed repo under `$HOME` (12 lines per file, the common word on every line, the rare word in five files) and one project chat. Times are node's wall clock from the GET to the whole body read, so paint time is not included. The first search follows the repo write and server start; the page cache is not purged, so it is not the cold gate. It starts the folder index, which the git scan stands in for until it is ready. The warm gates run after the warm call reports ready.
- **Index:** build time is the first search until the warm call says ready (polled every 50 ms, while the aborts run). Index memory is server RSS after the build minus before the first search. Idle cost is the server's CPU time (`ps -o cputime=`) over 5 quiet seconds with the index live.
- **Aborts:** during the build, a scan already running git (aborted at 350 ms, past the index wait) is stopped; 400 ms later `pgrep -P <server>` must list no git process. Any survivor fails the gate.
- **Server RSS:** `ps -o rss=` every 10 ms during the warm searches, against a sample taken once the index is built.
