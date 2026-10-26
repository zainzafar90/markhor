# Zenro benchmark: quick

Run 2026-10-26T01:49:40.638Z on commit `de44f6a+dirty` with `pnpm bench --quick --group dictation`. 0 of 7 gates failed, 0 warned.

- Chromium: 156.0.8078.4 (Playwright, headless)
- WebKit: Playwright WebKit 27.2 (build v2370), headless, on macOS 26.5.1 (Darwin 25.5.0); not Safari, not WKWebView

Quick run: 50,000 messages per seeded chat, 20 warm switches, 500 blocks scrolled in 10 s, 5 chats streaming at 80 tokens/s for 60 s, 10 switch and reconnect cycles, 15 s offline at 20 s, 3 cold opens, 14 preloaded switches across 7 chats of 2,000 messages (300 ms hover).

## Gates

| Scenario | Gate | Class | Target | Chrome | WebKit | Ratio | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S27 | Press → Listening painted p95, page side with no native delay | Shared | ≤ 300 ms | 41.7 ms (10 samples) | 19.0 ms (10 samples) | 0.46× | pass |
| S27 | Release → 10 s of speech painted in the box p95, page side | Shared | ≤ 800 ms | 21.9 ms (10 samples) | 30.0 ms (10 samples) | 1.37× | pass |
| S27 | Partial text updates a second at 50 partials a second | Shared | ≤ 10/s | 8.0/s (24 of 138 sent) | 7.6/s (23 of 127 sent) | — | pass |
| S27 | Long tasks across a take at 50 partials a second | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S27 | Keystroke → paint p95 with the mic mounted (S11 path), frame-aligned | Shared | ≤ 16 ms | 3.2 ms (100 samples) | 2.0 ms (100 samples) | 0.63× | pass |
| S27 | Recognizer starts, language lookups, listeners or ticks alive while idle | Shared | 0 | 0 | 0 | — | pass |
| S27 | A draft typed on mid-take still gets the speech, at the end, with a note | Engine-specific (one-time WebKit check) | kept | kept | kept | — | pass |

## Other numbers

| Scenario | What | Chrome | WebKit |
| --- | --- | --- | --- |
| S27 | Press → Listening raw p50 / p95 (vsync wait included) | 16.8 ms / 41.7 ms | 17.0 ms / 19.0 ms |
| S27 | Release → words raw p50 / p95 | 12.2 ms / 21.9 ms | 14.0 ms / 30.0 ms |
| S27 | Method | a fake shell answers at once, so only the page is timed. Press → Listening on a Mac (≤ 300 ms), release → text (≤ 800 ms), the mic permission prompt and on-device recognition are a manual run on the bundled app | a fake shell answers at once, so only the page is timed. Press → Listening on a Mac (≤ 300 ms), release → text (≤ 800 ms), the mic permission prompt and on-device recognition are a manual run on the bundled app |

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
- **Server RSS:** `ps -o rss=` on the `zenro` process every second.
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
