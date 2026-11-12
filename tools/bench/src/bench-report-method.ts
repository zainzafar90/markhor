export const METHOD = [
  "- **Long tasks:** `PerformanceObserver('longtask')` in the page, counted inside the S2 scroll window.",
  "- **FPS:** `requestAnimationFrame` frames during a scripted upward scroll (`scrollTop` per frame) that " +
    "crosses every preloaded block in a fixed time.",
  "- **Event → paint:** the app exposes no SSE hook outside mock mode, so the bench wraps `fetch` for " +
    "`/v1/events`, tees the body and timestamps each `run.text` chunk for the viewed chat on receipt; a " +
    "`MutationObserver` on `.assistant-text` then takes the paint of the first frame after it (method version 2: " +
    "a `requestAnimationFrame` ticker plus a `MessageChannel` turn). Clients reach the server through a loopback TCP proxy.",
  "- **Client memory:** CDP `HeapProfiler.collectGarbage`, then `Performance.getMetrics` `JSHeapUsedSize`.",
  "- **Server RSS:** `ps -o rss=` on the `markhor` process every second.",
  "- **Reconnect bytes:** CDP `Network.dataReceived` body bytes from going online until the client has seen the " +
    "journal head; missed bytes come from an always-online reference SSE reader over the offline window. " +
    "Offline = Chromium offline mode plus the proxy cutting open sockets (offline mode alone keeps streams open).",
  "- **Cold open (S6):** a fresh browser context opens `/?c=<chat>` straight from the server (no proxy); an init " +
    "script's `MutationObserver` waits for the first `.transcript-row`, then one `requestAnimationFrame` plus a " +
    "`MessageChannel` turn; the time is `performance.now()` from navigation start. The same context then waits for " +
    '`data-phase="ready"`, 500 ms for the IndexedDB snapshot write, and reloads: that reload is the run with a ' +
    "snapshot. The gate takes the median run. Whether the reopen painted from the snapshot is checked in " +
    "separate runs through the loopback proxy with 80 ms added to each request, a phone's round trip: on " +
    "bare localhost the network answers before WebKit's IndexedDB read and always paints first.",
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

/* B2 and B6 of the WebKit gate spec */
export const ENGINE_METHOD = [
  "- **Engines:** every group seeds and starts one server, then runs Chromium and then WebKit against " +
    "it with identical sizes, so WebKit meets a warmer server. Gates pair by position; the ratio is " +
    "WebKit's gate value over Chrome's (p95 or median, as the gate states). Timing gates (ms targets) " +
    "warn above 1.5× and fail above 2.5× even when the absolute target holds; functional gates are " +
    "absolute on both; S1 first-page numbers must be equal. A gate missing on either engine fails. " +
    "A number with an ms, KiB or MiB limit that misses it by 5% or less warns instead of failing; " +
    "counts, yes/no checks and long tasks get no grace.",
  "- **Reconnect and wire bytes:** counted in the loopback proxy (server → browser wire bytes, " +
    "headers and chunk framing included) on both engines; Chromium's CDP body count is kept as a note.",
  "- **WebKit memory:** macOS `footprint`, or Linux proportional resident plus swapped pages " +
    "(`Pss + SwapPss` from the page's `smaps_rollup`); no CDP, no `performance.memory`, " +
    "no forced GC); the JS heap gates are n/a on WebKit (allowlisted); the S3 and S4 footprint gates read the system WKWebView (see method version 2).",
  "- **WebKit long tasks:** no Long Tasks API, so a `requestAnimationFrame` gap over 50 ms counts as one; " +
    "S17's trace becomes the worst rAF gap minus one frame. WebKit's clock is coarsened to 1 ms.",
  "- **S7 on WebKit:** the click is a script `click()` inside a `requestAnimationFrame` callback on both " +
    "engines, so the frame-start assumption does not depend on how the engine delivers real input.",
  "- **B8 checks (WebKit rows):** platform features in a routed page, a `SIGKILL` of the page's WebContent " +
    "process mid-stream then a reopen in the same context, and a Chrome A + WebKit B pair on one chat.",
  "- **WebKit build:** Playwright's WebKit (MiniBrowser), headless. Not Safari, not WKWebView; no iOS " +
    "memory limits, touch momentum or on-screen keyboard.",
];

/* --group checkpoints: S19 */
export const CHECKPOINTS_METHOD = [
  "- **Checkpoints group (S19):** no browser. A fresh `markhor serve --harness fake` per repo, with the repo " +
    "under `$HOME` (the server opens only folders there) and one committed project chat. Each turn first " +
    "changes five files, then sends a message; the times are the server's own `checkpoint captured` log " +
    "lines (`elapsed_ms`: from the hook to the row being written). The first start snapshot is the cold " +
    "one; the p95 is over the warm turns after it.",
  "- **Store growth:** 100 turns, each rewriting five files with 20 KiB of fresh bytes; the sum of file " +
    "sizes under `<data>/checkpoints`, with the disk blocks (`st_blocks`, what `du` shows) as a note.",
  "- **Checkout `.git`:** total bytes and entry count of the checkout's `.git` before the first and " +
    "after the last turn. Any difference fails the gate.",
  "- **Server RSS:** `ps -o rss=` every 10 ms during the turns, against a sample taken before the first.",
];

/* --group project-search: S26 */
export const PROJECT_SEARCH_METHOD = [
  "- **Project search group (S26):** no browser. A fresh `markhor serve --harness fake`, one committed repo " +
    "under `$HOME` (12 lines per file, the common word on every line, the rare word in five files) and " +
    "one project chat. Times are node's wall clock from the GET to the whole body read, so paint time " +
    "is not included. The first search follows the repo write and server start; the page cache is not " +
    "purged, so it is not the cold gate. It starts the folder index, which the git scan stands in for " +
    "until it is ready. The warm gates run after the warm call reports ready.",
  "- **Index:** build time is the first search until the warm call says ready (polled every 50 ms, " +
    "while the aborts run). Index memory is server RSS after the build minus before the first search. " +
    "Idle cost is the server's CPU time (`ps -o cputime=`) over 5 quiet seconds with the index live.",
  "- **Aborts:** during the build, a scan already running git (aborted at 350 ms, past the index wait) " +
    "is stopped; 400 ms later `pgrep -P <server>` must list no git process. Any survivor fails the gate.",
  "- **Server RSS:** `ps -o rss=` every 10 ms during the warm searches, against a sample taken once " +
    "the index is built.",
];

/* --group input: S9 steer, S10 attachments */
export const INPUT_METHOD = [
  "- **Input group (S9, S10):** Chromium only, a fresh `markhor serve --harness fake` per scenario (the " +
    "server allows 120 POSTs a minute). Live turns are fake turns sent with `[fake:hang]`; the fake " +
    "agent takes steers at once.",
  "- **Steer accept (S9):** `performance.now()` in node around one steer POST (fresh `command_id`, " +
    "`expected_run_id` from the blocks page) until its 201 body is read; 30 steers on one live turn.",
  "- **Steer click → row (S9):** a capture `click` listener on the steer button notes the dispatch time; a " +
    "`MutationObserver` waits for a `[data-testid=steer-row]` with that sample's unique text, then " +
    "`requestAnimationFrame` plus a `MessageChannel` turn marks the paint. Frame-aligned = (row in DOM − " +
    "dispatch) + (paint − that frame's start), as S11. Raw runs from `event.timeStamp`. The sender row comes " +
    "from the server's `command.accepted` event, so this includes the POST and the SSE hop.",
  "- **Second page (S9):** a second client on the same chat arms the same row watcher; node sends the steer " +
    "POST; time = row painted (`performance.timeOrigin + now()` in the page) − POST acknowledged (the same " +
    "clock in node). It includes the SSE hop, so it is stricter than the spec's “after server event”.",
  "- **Server RSS:** `ps -o rss=` on the `markhor` process: once after the 20th steer; during two 25 MiB uploads " +
    "sent at once from node, every 10 ms and after each 4 MiB chunk (the other upload is mid-chunk then).",
  "- **Tile (S10a), proxy thumbnail (S10b), web upload (S10c):** the file is built in the page (random " +
    "pixels drawn up to size, or random bytes), set on `[data-testid=attachment-input]` with a " +
    "`DataTransfer`, then a bubbling `change` event is dispatched; the time starts just before that " +
    "dispatch. A `MutationObserver` stamps the paint (`requestAnimationFrame` + `MessageChannel`) of the " +
    "first tile, of its `<img>` thumbnail and of `data-state=ready`. Long tasks come from the page's " +
    "`PerformanceObserver('longtask')`, counted from the dispatch to the thumbnail paint. The tile is " +
    "removed before the next run. The web client reaches the server through the bench's loopback proxy.",
  "- **S10b is a proxy:** Chromium cannot decode HEIC, so a 12 MP JPEG goes through the same image " +
    "worker instead. The real gate (12 MP HEIC → JPEG on iPhone Safari) is not measured.",
  "- **Send ack (S10d):** three 1 MiB PNG-signed images uploaded from node until each is `ready`, then " +
    "`performance.now()` around the `queue_next` POST with their ids until the 201 body is read.",
];
