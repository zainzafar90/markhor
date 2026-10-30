# Markhor benchmark: quick

Run 2026-10-26T02:55:09.617Z on commit `f751323+dirty` with `pnpm bench --quick --group rich-replies`. 1 of 14 gates failed, 1 warned.

- Chromium: 156.0.8078.4 (Playwright, headless)
- WebKit: Playwright WebKit 27.2 (build v2370), headless, on macOS 26.5.1 (Darwin 25.5.0); not Safari, not WKWebView

Quick run: 50,000 messages per seeded chat, 20 warm switches, 500 blocks scrolled in 10 s, 5 chats streaming at 80 tokens/s for 60 s, 10 switch and reconnect cycles, 15 s offline at 20 s, 3 cold opens, 14 preloaded switches across 7 chats of 2,000 messages (300 ms hover).

## Gates

| Scenario | Gate | Class | Target | Chrome | WebKit | Ratio | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S33 | Diagram, math and image code in the first load, files | Shared | 0 | 0 | 0 | — | pass |
| S33 | First chunk growth, gzip, all rich-reply glue | Shared | ≤ 2 KiB | 1.67 KiB | 1.67 KiB | — | pass |
| S33 | 100-node flowchart drawn after its fence closes, p95 | Shared | ≤ 500 ms | 197.9 ms (8 samples) | 341.0 ms (8 samples) | 1.72× | **WARN**: ratio above 1.5× |
| S33 | Diagrams that failed or never finished | Shared | 0 | 0 | 0 | — | pass |
| S33 | Main-thread tasks > 50 ms while drawing | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | 19, longest 140.0 ms ✗ | 11, longest 201.0 ms ✗ | — | **FAIL**: Chrome misses the target |
| S33 | 200 inline formulas drawn, total (math chunk and worker warm) | Shared | ≤ 400 ms | 13 ms | 22 ms | — | pass |
| S33 | One inline formula, mean | Shared | ≤ 2 ms | 0.06 ms | 0.11 ms | — | pass |
| S33 | Main-thread tasks > 50 ms while 200 formulas draw | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S33 | Diagram re-renders during a 5 s stream at 100 deltas/s | Shared | 0 | 0 | 0 | — | pass |
| S33 | Scroll FPS with 50 diagrams, average | Shared | ≥ 55 | 60.2 | 60.1 | — | pass |
| S33 | Long tasks > 50 ms scrolling the diagram chat | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S33 | Remote images mounted as a chip, not loaded (rows in view) | Shared | ≥ 1 | 200 | 200 | — | pass |
| S33 | Requests to other hosts, 1000 remote images rendered and scrolled | Shared | 0 | 0 | 0 | — | pass |
| S33 | Requests to other hosts after one tap on one chip | Shared | 1 | 1 | 1 | — | pass |

## Other numbers

| Scenario | What | Chrome | WebKit |
| --- | --- | --- | --- |
| S33 | First chunk gzip (main @581c2c5: 203.1 KiB) | 204.7 KiB; first load total 217.6 KiB | 204.7 KiB; first load total 217.6 KiB |
| S33 | Chunk markdown-parse.worker | 195.9 KiB raw, 63.0 KiB gzip | 195.9 KiB raw, 63.0 KiB gzip |
| S33 | Chunk mermaid.min | 5366.0 KiB raw, 1547.2 KiB gzip | 5366.0 KiB raw, 1547.2 KiB gzip |
| S33 | Chunk rich-block-chunk | 1.9 KiB raw, 0.7 KiB gzip | 1.9 KiB raw, 0.7 KiB gzip |
| S33 | Chunk rich-copy-button | 0.6 KiB raw, 0.4 KiB gzip | 0.6 KiB raw, 0.4 KiB gzip |
| S33 | Chunk rich-diagram-block | 14.7 KiB raw, 5.9 KiB gzip | 14.7 KiB raw, 5.9 KiB gzip |
| S33 | Chunk rich-footnotes-view | 0.9 KiB raw, 0.4 KiB gzip | 0.9 KiB raw, 0.4 KiB gzip |
| S33 | Chunk rich-image-view | 3.3 KiB raw, 1.4 KiB gzip | 3.3 KiB raw, 1.4 KiB gzip |
| S33 | Chunk rich-math-block | 3.4 KiB raw, 1.6 KiB gzip | 3.4 KiB raw, 1.6 KiB gzip |
| S33 | Chunk rich-math.worker | 204.8 KiB raw, 60.2 KiB gzip | 204.8 KiB raw, 60.2 KiB gzip |
| S33 | Chunk rich-table-tools | 2.3 KiB raw, 1.1 KiB gzip | 2.3 KiB raw, 1.1 KiB gzip |
| S33 | First diagram, cold (script, frame, engine start) | 349 ms | 133 ms |
| S33 | Why diagrams failed | none failed | none failed |
| S33 | Warm draws p50 / p95 | 169.1 ms / 197.9 ms | 142.0 ms / 341.0 ms |
| S33 | First 200 formulas, cold (chunk and worker start) | 326 ms | 333 ms |
| S33 | Local image painted, 2 MiB PNG | not measured: the server has no image read yet (file browser lane) | not measured: the server has no image read yet (file browser lane) |
| S33 | Method | the fake agent echoes each prompt, so replies are known text; diagrams draw one at a time in a hidden sandboxed iframe on the page's thread; images use .invalid hosts aborted at the network | the fake agent echoes each prompt, so replies are known text; diagrams draw one at a time in a hidden sandboxed iframe on the page's thread; images use .invalid hosts aborted at the network |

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
