# Markhor benchmark: turn-diffs

Run 2026-10-25T21:23:12.711Z on commit `2e49a91+dirty` with `pnpm bench --quick --group turn-diffs`. 0 of 5 gates failed, 0 warned.

- Chromium: 156.0.8078.4 (Playwright, headless)
- WebKit: not run

Quick run: 50,000 messages per seeded chat, 20 warm switches, 500 blocks scrolled in 10 s, 5 chats streaming at 80 tokens/s for 60 s, 10 switch and reconnect cycles, 15 s offline at 20 s, 3 cold opens, 14 preloaded switches across 7 chats of 2,000 messages (300 ms hover).

## Gates

| Scenario | Gate | Class | Target | Chrome | WebKit | Ratio | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S22 | Turn rows, 12-turn chat (stored rows, no git) | Shared | p95 ≤ 100 ms | 2.1 ms (20 reads) | not measured (WebKit not run) | — | pass |
| S22 | Open a 200-file diff to now (folder read and file list) | Shared | p95 ≤ 150 ms | 137.8 ms (20 reads) | not measured (WebKit not run) | — | pass |
| S22 | First patch of the 200-file diff | Shared | p95 ≤ 300 ms | 27.8 ms (20 reads) | not measured (WebKit not run) | — | pass |
| S22 | "So far" on the 10,000-file repo | Shared | p95 ≤ 150 ms | 105.1 ms (20 reads) | not measured (WebKit not run) | — | pass |
| S22 | First response, 200-file diff (list only) | Shared | ≤ 64 KiB | 26.1 KiB | not measured (WebKit not run) | — | pass |

## Other numbers

| Scenario | What | Chrome | WebKit |
| --- | --- | --- | --- |
| S22 | The 200 patches the list no longer carries | 309.8 KiB, 27 lines per file | — |
| S22 | Method | client-side fetch time over loopback; reads after the last turn, edits made between turns; first patch is server time, no browser paint | — |

## Run-to-run spread (hand-written)

The "to now" and "So far" reads are folder reads (a checkpoint capture of the working tree), so they move with machine load, not with the reply. Same machine, load average 7 to 19 from other work:

| Build | 200-file "to now", p95 per run | "So far", p95 per run |
| --- | --- | --- |
| Before (patches in the list, 25-line edits per file) | 139, 190, 256, 360 ms | 86, 108, 148, 367 ms |
| After (list only) | 114, 138, 166, 240, 249, 251, 417 ms | 83, 105, 123, 155, 188, 197, 385 ms |

The list-only reply did not move this gate on a loaded machine: it passed at 114 to 138 ms and failed at 166 ms and above, as before. At load 7 and below it passes. Before with real multi-line patches the first response was 301 KiB, which fails the 64 KiB gate; the old 34.6 KiB passed only because the edits were one-liners.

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
