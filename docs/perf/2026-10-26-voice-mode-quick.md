# Markhor benchmark: quick

Run 2026-10-26T12:39:11.899Z on commit `92e7c1b+dirty` with `pnpm bench --quick --group voice`. 0 of 16 gates failed, 0 warned.

- Chromium: 156.0.8078.4 (Playwright, headless)
- WebKit: Playwright WebKit 27.2 (build v2370), headless, on macOS 26.5.1 (Darwin 25.5.0); not Safari, not WKWebView

Quick run: 50,000 messages per seeded chat, 20 warm switches, 500 blocks scrolled in 10 s, 5 chats streaming at 80 tokens/s for 60 s, 10 switch and reconnect cycles, 15 s offline at 20 s, 3 cold opens, 14 preloaded switches across 7 chats of 2,000 messages (300 ms hover).

## Gates

| Scenario | Gate | Class | Target | Chrome | WebKit | Ratio | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S44 | Reply to speakable text, 50 KB Markdown, p50 | Shared | ≤ 5 ms | 3.45 ms (2105 pieces) | 3.45 ms (2105 pieces) | — | pass |
| S44 | Tap Read aloud to the first spoken word p95, page side with a fake voice | Shared | ≤ 400 ms | 5.4 ms (10 samples) | 5.0 ms (10 samples) | — | pass |
| S44 | Voice calls or listeners alive while nothing is read | Shared | 0 | 0 | 0 | — | pass |
| S44 | No code, table, link address or markup is spoken | Engine-specific (one-time WebKit check) | clean | clean | clean | — | pass |
| S44 | Skipped code and tables are announced | Engine-specific (one-time WebKit check) | announced | announced | announced | — | pass |
| S44 | Escape stops the voice | Engine-specific (one-time WebKit check) | stopped | stopped | stopped | — | pass |
| S44 | Every piece of a reply is spoken in order, then it ends | Engine-specific (one-time WebKit check) | ended | ended | ended | — | pass |
| S18 | Voice chunks, gzip | Shared | ≤ 20 KiB | 12.8 KiB in 7 files | 12.8 KiB in 7 files | — | pass |
| S18 | Main bundle growth from voice, gzip | Shared | ≤ 512 B over 234941 B | +424 B | +424 B | — | pass |
| S44 | Voice mode: edit window end to message posted, p95 | Shared | ≤ 300 ms | 5.0 ms (3 samples) | 9.0 ms (3 samples) | — | pass |
| S44 | Voice mode: reply finished to first spoken word, p95 | Shared | ≤ 400 ms | 1.9 ms (3 samples) | 3.0 ms (3 samples) | — | pass |
| S44 | Voice mode off: mic starts, speech calls and listeners | Shared | 0 | 0 | 0 | — | pass |
| S44 | A spoken turn is sent, read aloud, then the mic opens again | Engine-specific (one-time WebKit check) | looped | looped | looped | — | pass |
| S44 | Words that keep coming are not sent | Engine-specific (one-time WebKit check) | held | held | held | — | pass |
| S44 | Escape ends voice mode and closes the mic | Engine-specific (one-time WebKit check) | closed | closed | closed | — | pass |
| S44 | Hiding the page closes the mic and ends voice mode | Engine-specific (one-time WebKit check) | closed | closed | closed | — | pass |

## Other numbers

| Scenario | What | Chrome | WebKit |
| --- | --- | --- | --- |
| S44 | Reply to speakable text raw p50 / p95 | 3.45 / 4.17 ms | 3.45 / 4.17 ms |
| S44 | Tap to first word raw p50 / p95 | 0.5 ms / 5.4 ms | 1.0 ms / 5.0 ms |
| S44 | Method | a fake shell voice answers at once, so only the page is timed. Turn end to first word with the macOS voice (≤ 400 ms) and the real speaker are a manual run on the bundled app | a fake shell voice answers at once, so only the page is timed. Turn end to first word with the macOS voice (≤ 400 ms) and the real speaker are a manual run on the bundled app |
| S44 | Voice mode edit window end to posted, p50 / p95 | 5.0 ms / 5.0 ms | 7.0 ms / 9.0 ms |
| S44 | Voice mode reply finished to first word, p50 / p95 | 0.0 ms / 1.9 ms | 0.0 ms / 3.0 ms |
| S44 | Voice mode method | a fake shell recognizer and voice answer at once, so only the page is timed. Speech end to sent with the macOS recognizer and the real speaker are a manual run on the bundled app | a fake shell recognizer and voice answer at once, so only the page is timed. Speech end to sent with the macOS recognizer and the real speaker are a manual run on the bundled app |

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
