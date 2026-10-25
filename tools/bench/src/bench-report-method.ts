export const METHOD = [
  "- **Long tasks:** `PerformanceObserver('longtask')` in the page, counted inside the S2 scroll window.",
  "- **FPS:** `requestAnimationFrame` frames during a scripted upward scroll (`scrollTop` per frame) that " +
    "crosses every preloaded block in a fixed time.",
  "- **Event → paint:** the app exposes no SSE hook outside mock mode, so the bench wraps `fetch` for " +
    "`/v1/events`, tees the body and timestamps each `run.text` chunk for the viewed chat on receipt; a " +
    "`MutationObserver` on `.assistant-text` then waits one `requestAnimationFrame` plus a `MessageChannel` " +
    "turn for the paint. Clients reach the server through a loopback TCP proxy.",
  "- **Client memory:** CDP `HeapProfiler.collectGarbage`, then `Performance.getMetrics` `JSHeapUsedSize`.",
  "- **Server RSS:** `ps -o rss=` on the `zenro` process every second.",
  "- **Reconnect bytes:** CDP `Network.dataReceived` body bytes from going online until the client has seen the " +
    "journal head; missed bytes come from an always-online reference SSE reader over the offline window. " +
    "Offline = Chromium offline mode plus the proxy cutting open sockets (offline mode alone keeps streams open).",
  "- **Cold open (S6):** a fresh browser context opens `/?c=<chat>` straight from the server (no proxy); an init " +
    "script's `MutationObserver` waits for the first `.transcript-row`, then one `requestAnimationFrame` plus a " +
    "`MessageChannel` turn; the time is `performance.now()` from navigation start. The same context then waits for " +
    '`data-phase="ready"`, 500 ms for the IndexedDB snapshot write, and reloads: that reload is the run with a ' +
    "snapshot. The gate takes the median run.",
  "- **Frame-aligned switch (S7):** the click runs inside a `requestAnimationFrame` callback (Chrome delivers input " +
    "at a frame's start), then a `MessageChannel` turn waits for that frame's paint; if the chat is not painted yet " +
    '(`data-phase="ready"` with rows), it waits for the next frames. This leaves out the 0–16.7 ms wait for the ' +
    "next vsync that the S1 click-anytime switch includes.",
  "- **Preloaded switch (S7):** a separate server with 7 chats (more than the 5 the client keeps warm) and full " +
    "100-block newest pages. Each switch targets the least recently used chat, so it is cold: the pointer hovers its " +
    "sidebar row (Playwright mouse), rests for the dwell time, then the frame-aligned click above. The same number of " +
    "switches without a hover gives the cold comparison.",
  "- **Composer keys (S11):** a capture `keydown` listener notes the dispatch time, a `MessageChannel` turn " +
    "posted there marks the end of the key's handlers and render, then `requestAnimationFrame` plus a " +
    "`MessageChannel` turn marks the paint. Frame-aligned = (render done − dispatch) + (paint − that frame's " +
    "start), the S3 start (when JS receives the input) without the vsync wait, as S7 does. Raw runs from " +
    "`event.timeStamp`: headless Chromium dispatches keys about one frame after it, on `main` too. The chat has " +
    "every seeded page loaded first.",
  "- **`@` files (S12):** a git repo of 100k tracked files; cold = a fresh server and browser, `@` to the first " +
    "painted rows; warm = 50 queries, last key to rows whose listbox `data-query` matches.",
];
