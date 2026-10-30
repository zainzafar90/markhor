# Markhor benchmark: quick

Run 2026-10-27T12:28:35.771Z on commit `a8d0ca3e+dirty` with `pnpm bench --quick --group shortcuts --group onboarding`. 0 of 14 gates failed, 0 warned.

- Chromium: 156.0.8078.4 (Playwright, headless)
- WebKit: Playwright WebKit 27.2 (build v2370), headless, on macOS 26.5.1 (Darwin 25.5.0); not Safari, not WKWebView

Quick run: 50,000 messages per seeded chat, 20 warm switches, 500 blocks scrolled in 10 s, 5 chats streaming at 80 tokens/s for 60 s, 10 switch and reconnect cycles, 15 s offline at 20 s, 3 cold opens, 14 preloaded switches across 7 chats of 2,000 messages (300 ms hover).

## Gates

| Scenario | Gate | Class | Target | Chrome | WebKit | Ratio | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S54 | Keydown lookup with 40 bindings p95 | Shared | ≤ 0.05 ms | 0.0004 ms (150 batches, 40 bindings) | 0.0004 ms (150 batches, 40 bindings) | — | pass |
| S54 | Settings → Shortcuts page open, click to painted list p95 (chunk already fetched) | Shared | ≤ 100 ms | 13.9 ms (8 samples) | 18.0 ms (8 samples) | 1.29× | pass |
| S54 | Every action has a row in the page | Engine-specific (one-time WebKit check) | 22 rows | 22 rows | 22 rows | — | pass |
| S54 | The page leaves no dialog behind when closed | Engine-specific (one-time WebKit check) | closed | closed | closed | — | pass |
| S54 | Shortcuts page chunk, gzip | Shared | ≤ 15 KiB | 1.8 KiB in 2 files | 1.8 KiB in 2 files | — | pass |
| S54 | The shortcut page stays out of the first load | Engine-specific (one-time WebKit check) | no page string in the entry or its preloads | no page string in the entry or its preloads | no page string in the entry or its preloads | — | pass |
| S57 | Shell mounted to Welcome painted p95, cold browser | Shared | ≤ 300 ms | 194.9 ms (5 samples) | 182.0 ms (5 samples) | 0.93× | pass |
| S57 | Scan of 2 machines, Get started to all rows painted p95 | Shared | ≤ 2000 ms | 125.2 ms (5 samples) | 108.0 ms (5 samples) | 0.86× | pass |
| S57 | Every machine has its agent rows on arrival at Agents | Engine-specific (one-time WebKit check) | 2 of 2 machines | 2 of 2 machines | 2 of 2 machines | — | pass |
| S57 | Step changes: tasks over 50 ms | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S57 | Setup chunk, gzip | Shared | ≤ 40 KiB | 8.5 KiB in 2 files | 8.5 KiB in 2 files | — | pass |
| S57 | Setup code requested on a normal load of an existing user | Shared | 0 | 0 | 0 | — | pass |
| S57 | Setup code requested on a load after setup is done | Shared | 0 | 0 | 0 | — | pass |
| S57 | The setup flow stays out of the first load | Engine-specific (one-time WebKit check) | no setup string in the entry or its preloads | no setup string in the entry or its preloads | no setup string in the entry or its preloads | — | pass |

## Other numbers

| Scenario | What | Chrome | WebKit |
| --- | --- | --- | --- |
| S54 | Keydown lookup raw p50 / p95 per key | 0.26 / 0.41 µs | 0.26 / 0.41 µs |
| S54 | Page open raw p50 / p95 | 9.3 ms / 13.9 ms | 11.0 ms / 18.0 ms |
| S54 | First page open, with the lazy chunk fetched | 318.4 ms | 317.0 ms |
| S54 | Method | the lookup runs in node on the registry's defaults padded to 40 bindings, over typing, bound keys and misses. The page opens from the Settings button on the mock app, served by the dev server (unminified, no release server), so open times are an upper bound. The WKWebView pass-through of ⌘W, ⌘N and ⌘1…9 is a manual run on the bundled app | the lookup runs in node on the registry's defaults padded to 40 bindings, over typing, bound keys and misses. The page opens from the Settings button on the mock app, served by the dev server (unminified, no release server), so open times are an upper bound. The WKWebView pass-through of ⌘W, ⌘N and ⌘1…9 is a manual run on the bundled app |
| S57 | Welcome raw p50 / p95 | 189.9 ms / 194.9 ms | 174.0 ms / 182.0 ms |
| S57 | Welcome samples in order (ms) | 195, 177, 181, 194, 190 | 182, 174, 173, 176, 172 |
| S57 | Scan raw p50 / p95 | 119.8 ms / 125.2 ms | 98.0 ms / 108.0 ms |
| S57 | Method | the mock app, built into one bundle with the mock compiled in (a development-mode build: React's dev build, no release server) and served by vite preview, so times are an upper bound. Every sample is a fresh browser context, no HTTP cache. Welcome is timed from the app shell mounting, which is after the auth gate; the scan clock starts on the Get started click. The mock answers an agent probe in about 40 ms, not a real CLI's; the 2 s target is borrowed from S45 and the real VPS and hub were not measured. Chunk sizes and first-load growth come from the production build | the mock app, built into one bundle with the mock compiled in (a development-mode build: React's dev build, no release server) and served by vite preview, so times are an upper bound. Every sample is a fresh browser context, no HTTP cache. Welcome is timed from the app shell mounting, which is after the auth gate; the scan clock starts on the Get started click. The mock answers an agent probe in about 40 ms, not a real CLI's; the 2 s target is borrowed from S45 and the real VPS and hub were not measured. Chunk sizes and first-load growth come from the production build |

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
