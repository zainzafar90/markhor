| | Check | Target | Chrome before → now | WebKit before → now |
|---|---|---|---|---|
| S1 | Warm switch p95 | ≤ 20 ms | 🔴 16.3 ms → 20.7 ms | 🔴 23.0 ms → 30.0 ms |
|  | First page blocks | ≤ 100 | 🟢 100 → 100 | 🟢 100 → 100 |
|  | First page size | ≤ 256 KiB | 🟢 198.4 KiB → 196.3 KiB | 🟢 198.4 KiB → 196.3 KiB |
| S2 | Scroll FPS, average | ≥ 55 | 🟢 60.0 → 60.0 | 🟢 60.0 → 60.0 |
|  | Long tasks > 50 ms, steady state | none | 🟢 none → none | 🟢 none → none |
| S3 | Event → paint p95, client A | ≤ 50 ms | 🟢 24.0 ms → 24.6 ms | 🟢 30.0 ms → 27.0 ms |
|  | Event → paint p95, client B | ≤ 50 ms | 🟢 19.0 ms → 20.1 ms | 🟢 19.0 ms → 19.0 ms |
|  | Server RSS, max | ≤ 250 MiB | 🟢 45.2 MiB → 49.0 MiB | 🟢 47.0 MiB → 50.8 MiB |
|  | Client A heap growth | ≤ +17.6 MiB (16 MiB cache cap… | 🟠 10.4 → 26.6 M… → 10.5 → 26.9 MiB (+16.3) | ⚪ n/a on WebKit |
|  | Client A heap | ≤ 250 MiB | 🟢 26.7 MiB → 28.2 MiB | ⚪ n/a on WebKit |
|  | Client B heap growth | ≤ +17.6 MiB (16 MiB cache cap… | 🟢 10.4 → 23.6 M… → 10.5 → 23.8 MiB (+13.3) | ⚪ n/a on WebKit |
|  | Client B heap | ≤ 250 MiB | 🟢 23.7 MiB → 23.8 MiB | ⚪ n/a on WebKit |
| S4 | After 10 warm-up cycles heap growth | ≤ +18.0 MiB (16 MiB cache cap… | 🟢 13.6 → 24.8 M… → 13.7 → 24.8 MiB (+11.1) | ⚪ n/a on WebKit |
|  | After 10 warm-up cycles heap | ≤ 250 MiB | 🟢 24.8 MiB → 24.9 MiB | ⚪ n/a on WebKit |
|  | Switch and reconnect cycles done during S3 | 100 | 🟢 100 → 100 | 🟢 100 → 100 |
| S5 | Bytes on reconnect after 60 s offline | ≤ 2 × missed event bytes + 16… | 🟢 2082.6 KiB fo… → 2091.9 KiB for 2048.5 KiB missed … | 🟢 2081.9 KiB fo… → 2122.5 KiB for 2078.8 KiB missed … |
| S6 | Cold open → first painted rows, with snapshot | ≤ 400 ms | 🟢 98.3 ms → 97.5 ms | 🟢 102.0 ms → 112.0 ms |
|  | Cold open → first painted rows, without snapshot | ≤ 800 ms | 🟢 145.8 ms → 151.4 ms | 🟢 166.0 ms → 180.0 ms |
| S7 | Warm switch p95, click at frame start → painted | ≤ 16 ms | 🔴 12.7 ms → 17.0 ms | 🔴 19.0 ms → 24.0 ms |
|  | Preloaded switch p95 (hover 300 ms, then click) | ≤ 50 ms | 🟢 26.3 ms → 31.9 ms | 🟢 36.0 ms → 41.0 ms |
| S8 | Probe self-check: sees a scroll set in a later observer p… | ≥ 90% of ≥ 30 frames | 🟢 60 of 60 → 60 of 60 | 🟢 53 of 53 → 53 of 53 |
|  | Frames off the bottom right after send (last layout pass) | 0 | 🟢 0 of 90 (wors… → 0 of 90 (worst 0 px) | 🟢 0 of 90 (wors… → 0 of 90 (worst 0 px) |
|  | Frames off the bottom while following a stream (last layo… | 0 | 🟢 0 of 240 (wor… → 0 of 240 (worst 0 px) | 🟢 0 of 240 (wor… → 0 of 240 (worst 0 px) |
|  | Every row rewraps at once while following: stays at the b… | 0 frames off, gap ≤ 2 px after | 🟢 0 of 90 off (… → 0 of 90 off (worst 0 px), gap aft… | 🟢 0 of 90 off (… → 0 of 91 off (worst 0 px), gap aft… |
|  | Newest row and Working line on screen, not overlapping, w… | 0 overlapping, 0 missing | 🟢 0 overlapping… → 0 overlapping of 240 valid, 0 mis… | 🟢 0 overlapping… → 0 overlapping of 240 valid, 0 mis… |
|  | Scrolled up during a stream: a visible row holds its scre… | ≤ 1 px drift over 1 s | 🟢 0 px → 0 px | 🟢 0 px → 0 px |
|  | Scrolled up during a stream: stays away from the bottom | gap ≥ 250 px after 1 s | 🟢 1593 px → 1618 px | 🟢 1618 px → 1318 px |
| S17 | Chat column with the panel open, 1400 to 700 px | a column from 981 px up with … | 🟢 3 of 21 squee… → 0 of 21 squeezed, 0 with no usabl… | 🟢 3 of 21 squee… → 0 of 21 squeezed, 0 with no usabl… |
|  | Frames off the bottom while following a stream through th… | 0, gap ≤ 2 px after | 🟢 0 of 377 (wor… → 0 of 377 (worst 0 px), gap after … | 🟢 0 of 376 (wor… → 0 of 376 (worst 0 px), gap after … |
|  | Pinned and idle, the window gets shorter: stays at the bo… | worst gap ≤ 2 px | 🟢 0 px → 0 px | 🟢 0 px → 0 px |
|  | Scrolled up, widening 700 to 1400 px: a visible row holds… | ≤ 1 px drift, not pulled back… | 🟢 0 px over 276… → 0 px over 272 frames, gap after 9… | 🟢 0 px over 256… → 0 px over 261 frames, gap after 1… |
|  | Shell boxes settle in the frame of each resize | longest run of moving frames … | 🟢 1 (378 frames) → 1 (378 frames) | 🟢 1 (377 frames) → 1 (377 frames) |
|  | Main-thread task through the sweep (Chromium trace) | ≤ 16 ms | 🟢 worst 12.1 ms… → worst 12.2 ms, 0 over of 6221 | 🔴 worst 21.3 ms… → worst 21.3 ms, 3 over of 377 |
|  | Panel open to first paint | ≤ 100 ms | 🟠 worst 17.4 ms… → worst 14.9 ms of 2 | 🟠 worst 32.0 ms… → worst 31.0 ms of 2 |
| S13 | Typing stops → count painted ("turn 2", 5132/6111) | ≤ 150 ms | 🟢 94.6 ms | 🟢 81.0 ms |
|  | Same, 3-letter word ("seq", 21644/22531) | ≤ 150 ms | 🟢 90.6 ms | 🟢 80.0 ms |
|  | First find reply on the wire | < 64 KiB | 🟢 24.2 KiB → 24.2 KiB | 🟢 24.2 KiB → 24.2 KiB |
|  | Enter → match painted, loaded | ≤ 20 ms | 🔴 17.9 ms → 22.0 ms | 🔴 22.0 ms → 22.0 ms |
|  | Enter → match painted, page load | ≤ 250 ms | 🟠 53.7 ms → 49.8 ms | 🟠 101.0 ms → 89.0 ms |
|  | DOM nodes touched per step (not row mounting) | ≤ 40 | 🟢 2 → 2 | 🟢 2 → 2 |
|  | Long tasks > 50 ms over the Enter run | none | 🟢 none → none | 🟢 none → none |
|  | Scroll FPS with highlights on | ≥ 55 | 🟢 59.8 → 60.0 | 🟢 58.9 → 59.8 |
|  | Long tasks while scrolling with highlights | none | 🟢 1, longest 60… → none | 🟢 10, longest 6… → none |
| S14 | Chat ready → strip painted | ≤ 50 ms | 🟢 20.0 ms → 15.7 ms | 🟢 57.0 ms → 50.0 ms |
|  | Strip DOM nodes (84 marks, pitch ≥ 5.6 px) | ≤ 400, pitch ≥ 6 px | 🟢 87 → 87 | 🟢 87 → 87 |
|  | Heap with strip vs without | ≤ +1 MiB | 🟢 -0.25 MiB → -0.44 MiB | ⚪ n/a on WebKit |
|  | Click → turn painted, loaded | ≤ 100 ms | 🟢 17.6 ms → 18.1 ms | 🟢 18.0 ms → 20.0 ms |
|  | Click → turn painted, page load | ≤ 250 ms | 🟠 51.1 ms → 49.1 ms | 🟠 85.0 ms → 89.0 ms |
|  | Strip renders per streamed token (30 s stream) | 0 renders that change no mark | 🟢 0 idle of 0 r… → 0 idle of 0 renders | 🟢 0 idle of 0 r… → 0 idle of 0 renders |
| S21 | Bookmark click → strip mark painted | ≤ 100 ms | 🟢 18.4 ms → 19.3 ms | 🟢 34.0 ms → 19.0 ms |
|  | Message-row renders per streamed token (30 s stream) | 0 renders that change no time… | 🟢 0 idle of 1 r… → 0 idle of 1 renders | 🟢 0 idle of 1 r… → 0 idle of 1 renders |
| S13 | Event → paint p95 with find open on a matching stream | ≤ 50 ms | 🟢 17.9 ms → 18.1 ms | 🟢 21.0 ms → 21.0 ms |
|  | Streamed matches counted; view kept following | total grows, at bottom | 🟢 4 → 43, at bo… → 4 → 43, at bottom | 🟢 4 → 43, at bo… → 4 → 43, at bottom |
| S14 | Long tasks while streaming with find and strip | none | 🟢 none → none | 🟢 none → none |
| S4 | Proxy cut → connected again p95, under load | ≤ 30000 ms | 🟢 2375.0 ms (10… → 2380.0 ms (100 cycles) | 🟢 2496.0 ms (10… → 2488.0 ms (100 cycles) |
| S1 | Main chunk, gzip (the entry file) | ≤ 250.0 KiB | 🟠 289.4 KiB → 262.1 KiB | 🟠 289.4 KiB → 262.1 KiB |
| S6 | Reopens whose first paint was the IndexedDB snapshot | ≥ 1 of the runs | 🟢 WebKit only → WebKit only | 🟢 5 of 5 (phase… → 5 of 5 (phases: syncing, syncing,… |
| S3 | Client A WebContent footprint in WKWebView, warm-up and e… | ≤ 700 MiB | 🟢 WebKit only → WebKit only | 🟢 438.2 MiB (43… → 419.1 MiB (400.6 MiB → 419.1 MiB) |
|  | Client B WebContent footprint in WKWebView, warm-up and e… | ≤ 700 MiB | 🟢 WebKit only → WebKit only | 🟢 477.8 MiB (45… → 486.7 MiB (486.7 MiB → 422.8 MiB) |
| S4 | WebContent footprint growth in WKWebView after 100 cycles… | ≤ +35 MiB | 🟢 WebKit only → WebKit only | 🟢 143.0 MiB → 1… → 130.1 MiB → 141.9 MiB (+11.8 MiB)… |
| B8 | Platform features: color-mix, :has(), dvh, module worker,… | all present | 🟢 WebKit only → WebKit only | 🟢 6 of 6 → 6 of 6 |
|  | WebContent killed mid-stream: the reopen paints and recon… | ≤ 400 ms, connected | 🟢 WebKit only → WebKit only | 🟢 169.0 ms (rea… → 189.0 ms (ready), connected |
|  | Chrome A and WebKit B on one chat: both paint the stream,… | both paint, same text | 🟢 WebKit only → WebKit only | 🟢 51 / 51 paint… → 50 / 50 paints, same text |
| S15 | First page, Claude, 5000 + one 100 MB (50 rows) | ≤ 300 ms, every run | 🟢 15.2 ms worst… → 13.5 ms worst of 5 | 🟢 15.2 ms worst… → 13.5 ms worst of 5 |
|  | First page, Codex, 5000 rollouts (50 rows) | ≤ 300 ms, every run | 🟢 38.1 ms worst… → 35.6 ms worst of 5 | 🟢 38.1 ms worst… → 35.6 ms worst of 5 |
|  | Import the 100 MB session | ≤ 1500 ms | 🟢 72.3 ms → 70.4 ms | 🟢 72.3 ms → 70.4 ms |
|  | Server RSS growth during that import | ≤ 64 MiB | 🟢 0.7 MiB → 2.9 MiB | 🟢 0.7 MiB → 2.9 MiB |
| S16 | Snapshot applied, 100 rows open (p95 of the 50 heaviest t… | ≤ 8 ms | 🟢 2.8 ms, worst… → 3.1 ms, worst 4.6 ms | 🟢 5.3 ms, worst… → 5.3 ms, worst 28.3 ms |
|  | Long tasks > 50 ms while 50 snapshots land | none | 🟢 none → none | 🟢 none → none |
| S11 | Keystroke → paint p95, menu closed, frame-aligned | ≤ 16 ms | 🟢 3.7 ms → 4.5 ms | 🟢 4.0 ms → 4.0 ms |
|  | `/` → menu rows painted p95, cached list | ≤ 50 ms | 🟢 17.5 ms → 11.1 ms | 🟢 10.0 ms → 10.0 ms |
|  | ArrowUp → recalled prompt painted p95, frame-aligned | ≤ 16 ms | 🟢 19.8 ms → 4.4 ms | 🟢 3.0 ms → 3.0 ms |
|  | Stash save → box cleared p95, local server | ≤ 300 ms | 🟢 35.8 ms → 29.2 ms | 🟢 22.0 ms → 19.0 ms |
| S12 | `@` query → rows p95, 100k-file repo, warm | ≤ 100 ms | 🟢 13.2 ms → 13.0 ms | 🟢 15.0 ms → 13.0 ms |
|  | `@` first query → rows, cold index, worst run | ≤ 500 ms | 🟢 445.9 ms (3 r… → 431.6 ms (3 runs) | 🟢 455.0 ms (3 r… → 439.0 ms (3 runs) |
|  | File-list requests during warm queries | 0 | 🟢 0 → 0 | 🟢 0 → 0 |
|  | Cut results say so | a note | 🟢 No match in t… → No match in the first 25,000 file… | 🟢 No match in t… → No match in the first 25,000 file… |
|  | Server RSS with an `@` listing | ≤ 250 MiB | 🟢 28.3 MiB → 28.4 MiB | 🟢 27.6 MiB → 27.4 MiB |
