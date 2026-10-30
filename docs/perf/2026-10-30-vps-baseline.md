# Markhor benchmark: vps-baseline

Run 2026-10-30T16:47:02.099Z on commit `7e21e94f+dirty` with `pnpm bench --group phase --group import --group composer`. 33 of 78 gates failed, 0 warned.

- Chromium: 156.0.8078.4 (Playwright, headless)
- WebKit: Playwright WebKit 27.2 (build v2370), headless, on linux 7.0.0-38-generic; not Safari, not WKWebView
- Load average at start: 3.55 on 16 cores

Full run: 50,000 messages per seeded chat, 100 warm switches, 2000 blocks scrolled in 30 s, 5 chats streaming at 80 tokens/s for 300 s, 100 switch and reconnect cycles, 60 s offline at 60 s, 5 cold opens, 50 preloaded switches across 7 chats of 2,000 messages (300 ms hover).

## Gates

| Scenario | Gate | Class | Target | Chrome | WebKit | Ratio | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S1 | Warm switch p95 | Shared | ≤ 20 ms | 61.8 ms ✗ | 78.0 ms ✗ | 1.26× | **FAIL**: Chrome misses the target |
| S1 | First page blocks | Shared | ≤ 100 | 100 | 100 | 1.00× | pass |
| S1 | First page size | Shared | ≤ 256 KiB | 199.1 KiB | 199.1 KiB | 1.00× | pass |
| S2 | Scroll FPS, average | Shared | ≥ 55 | 21.4 ✗ | 19.1 ✗ | — | **FAIL**: Chrome misses the target |
| S2 | Long tasks > 50 ms, steady state | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | 215, longest 173.0 ms ✗ | 256, longest 135.0 ms ✗ | — | **FAIL**: Chrome misses the target |
| S3 | Event → paint p95, client A | Shared | ≤ 20 ms | 461.2 ms (4528 samples) ✗ | 206.0 ms (4544 samples) ✗ | 0.45× | **FAIL**: Chrome misses the target |
| S3 | Event → paint p95, client B | Shared | ≤ 20 ms | 403.4 ms (4545 samples) ✗ | 1596.0 ms (4555 samples) ✗ | 3.96× | **FAIL**: Chrome misses the target |
| S3 | Server RSS, max | Shared | ≤ 250 MiB | 90.3 MiB | 92.7 MiB | — | pass |
| S3 | Client A heap growth | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +17.4 MiB (16 MiB cache cap + 15%) | 9.2 → 26.3 MiB (+17.0) | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S3 | Client A heap | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ 250 MiB | 26.3 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S3 | Client B heap growth | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +17.4 MiB (16 MiB cache cap + 15%) | 9.0 → 21.1 MiB (+12.1) | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S3 | Client B heap | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ 250 MiB | 21.1 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S4 | After 10 warm-up cycles heap growth | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +17.7 MiB (16 MiB cache cap + 15%) | 11.5 → 23.0 MiB (+11.5) | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S4 | After 10 warm-up cycles heap | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ 250 MiB | 23.0 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S4 | Switch and reconnect cycles done during S3 | Shared | 100 | 100 | 100 | — | pass |
| S5 | Bytes on reconnect after 60 s offline | Shared | ≤ 2 × missed event bytes + 16 KiB | 2136.4 KiB for 2039.0 KiB missed (1.05×) | 2163.3 KiB for 2031.7 KiB missed (1.06×) | — | pass |
| S6 | Cold open → first painted rows, with snapshot | Shared | ≤ 400 ms | 318.6 ms (median of 5) | 463.0 ms (median of 5) ✗ | 1.45× | **FAIL**: WebKit misses the absolute target |
| S6 | Cold open → first painted rows, without snapshot | Shared | ≤ 800 ms | 916.7 ms (median of 5) ✗ | 2122.0 ms (median of 5) ✗ | 2.31× | **FAIL**: Chrome misses the target |
| S7 | Warm switch p95, click at frame start → painted | Shared | ≤ 16 ms | 50.1 ms (100 switches) ✗ | 66.0 ms (100 switches) ✗ | 1.32× | **FAIL**: Chrome misses the target |
| S7 | Preloaded switch p95 (hover 300 ms, then click) | Shared | ≤ 50 ms | 56.1 ms (50 switches) ✗ | 77.0 ms (50 switches) ✗ | 1.37× | **FAIL**: Chrome misses the target |
| S8 | Probe self-check: sees a scroll set in a later observer pass | Shared | ≥ 90% of ≥ 30 frames | 60 of 60 | 38 of 38 | — | pass |
| S8 | Frames off the bottom right after send (last layout pass) | Shared | 0 | 0 of 79 (worst 0 px) | 0 of 40 (worst 0 px) | — | pass |
| S8 | Frames off the bottom while following a stream (last layout pass) | Shared | 0 | 0 of 220 (worst 0 px) | 0 of 80 (worst 0 px) | — | pass |
| S8 | Every row rewraps at once while following: stays at the bottom | Shared | 0 frames off, gap ≤ 2 px after | 0 of 73 off (worst 0 px), gap after 0 px | 0 of 26 off (worst 0 px), gap after 0 px | — | pass |
| S8 | Newest row and Working line on screen, not overlapping, while streaming | Shared | 0 overlapping, 0 missing | 0 overlapping of 220 valid, 0 missing | 0 overlapping of 80 valid, 0 missing | — | pass |
| S8 | Scrolled up during a stream: a visible row holds its screen position | Shared | ≤ 1 px drift over 1 s | 0 px | 0 px | — | pass |
| S8 | Scrolled up during a stream: stays away from the bottom | Shared | gap ≥ 250 px after 1 s | 1474 px | 1982 px | — | pass |
| S17 | Chat column with the panel open, 1400 to 700 px | Shared | a column from 1120 px up with the chat ≥ 480 px, else a sheet | 0 of 21 squeezed, 0 with no usable chat, 0 in the wrong mode, narrowest beside a column 488 px | 0 of 21 squeezed, 0 with no usable chat, 0 in the wrong mode, narrowest beside a column 488 px | — | pass |
| S17 | Frames off the bottom while following a stream through the sweep | Shared | 0, gap ≤ 2 px after | 0 of 354 (worst 0 px), gap after 0 px | 0 of 15 (worst 0 px), gap after 0 px | — | pass |
| S17 | Pinned and idle, the window gets shorter: stays at the bottom | Shared | worst gap ≤ 2 px | 0 px | 0 px | — | pass |
| S17 | Scrolled up, widening 700 to 1400 px: a visible row holds its place | Shared | ≤ 1 px drift, not pulled back to the bottom | 0 px over 262 frames, gap after 280 px | 0 px over 91 frames, gap after 270 px | — | pass |
| S17 | Shell boxes settle in the frame of each resize | Shared | longest run of moving frames ≤ 1 | 1 (355 frames) | 6 (15 frames) ✗ | — | **FAIL**: WebKit misses the absolute target |
| S17 | Main-thread task through the sweep (Chromium trace) | Engine-specific (Chrome: trace tasks; WebKit: worst rAF gap − 1 frame) | ≤ 16 ms | worst 51.3 ms, 43 over of 3717 ✗ | worst 3019.3 ms, 12 over of 15 ✗ | — | **FAIL**: Chrome misses the target |
| S17 | Panel open to first paint | Shared | ≤ 100 ms | worst 58.5 ms of 2 | worst 106.0 ms of 2 ✗ | 1.81× | **FAIL**: WebKit misses the absolute target |
| S13 | Typing stops → count painted ("turn 2", 5067/6111) | Shared | ≤ 150 ms | 253.3 ms (20 samples) ✗ | 252.0 ms (20 samples) ✗ | 0.99× | **FAIL**: Chrome misses the target |
| S13 | Same, 3-letter word ("seq", 21503/22443) | Shared | ≤ 150 ms | 203.1 ms (20 samples) ✗ | 204.0 ms (20 samples) ✗ | 1.00× | **FAIL**: Chrome misses the target |
| S13 | First find reply on the wire | Shared | < 64 KiB | 24.2 KiB | 24.2 KiB | — | pass |
| S13 | Enter → match painted, loaded | Shared | ≤ 20 ms | 76.0 ms (50 samples) ✗ | 64.0 ms (50 samples) ✗ | 0.84× | **FAIL**: Chrome misses the target |
| S13 | Enter → match painted, page load | Shared | ≤ 250 ms | 203.1 ms (20 samples) | 523.0 ms (20 samples) ✗ | 2.58× | **FAIL**: WebKit misses the absolute target |
| S13 | DOM nodes touched per step (not row mounting) | Shared | ≤ 40 | 2 | 2 | — | pass |
| S13 | Long tasks > 50 ms over the Enter run | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | 27, longest 133.0 ms ✗ | 38, longest 77.0 ms ✗ | — | **FAIL**: Chrome misses the target |
| S13 | Scroll FPS with highlights on | Shared | ≥ 55 | 17.7 ✗ | 10.9 ✗ | — | **FAIL**: Chrome misses the target |
| S13 | Long tasks while scrolling with highlights | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | 242, longest 174.0 ms ✗ | 276, longest 385.0 ms ✗ | — | **FAIL**: Chrome misses the target |
| S14 | Chat ready → strip painted | Shared | ≤ 50 ms | 114.3 ms (10 samples) ✗ | 1086.0 ms (10 samples) ✗ | 9.50× | **FAIL**: Chrome misses the target |
| S14 | Strip DOM nodes (75 marks, pitch ≥ 6.0 px) | Shared | ≤ 400, pitch ≥ 6 px | 76 | 76 | — | pass |
| S14 | Heap with strip vs without | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +1 MiB | -0.67 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S14 | Click → turn painted, loaded | Shared | ≤ 100 ms | 17.7 ms (10 samples) | 21.0 ms (10 samples) | 1.19× | pass |
| S14 | Click → turn painted, page load | Shared | ≤ 250 ms | 360.1 ms (10 samples) ✗ | 290.0 ms (10 samples) ✗ | 0.81× | **FAIL**: Chrome misses the target |
| S14 | Strip renders per streamed token (30 s stream) | Shared | 0 renders that change no mark | 0 idle of 0 renders | 0 idle of 0 renders | — | pass |
| S21 | Bookmark click → strip mark painted | Shared | ≤ 100 ms | 59.6 ms (10 samples) | 39.0 ms (10 samples) | 0.65× | pass |
| S21 | Message-row renders per streamed token (30 s stream) | Shared | 0 renders that change no time label | 0 idle of 1 renders | 0 idle of 1 renders | — | pass |
| S13 | Event → paint p95 with find open on a matching stream | Shared | ≤ 50 ms | 58.1 ms (458 samples) ✗ | 186.0 ms (463 samples) ✗ | 3.20× | **FAIL**: Chrome misses the target |
| S13 | Streamed matches counted; view kept following | Shared | total grows, at bottom | 4 → 43, at bottom | 4 → 43, at bottom | — | pass |
| S14 | Long tasks while streaming with find and strip | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | 220, longest 268.0 ms ✗ | — | **FAIL**: WebKit misses the absolute target |
| S4 | Proxy cut → connected again p95, under load | Shared | ≤ 30000 ms | 2033.0 ms (100 cycles) | 1484.0 ms (100 cycles) | 0.73× | pass |
| S1 | Main chunk, gzip (the entry file) | Shared | ≤ 250.0 KiB | 243.6 KiB | 243.6 KiB | — | pass |
| S6 | Reopens whose first paint was the IndexedDB snapshot | Engine-specific (one-time WebKit check) | ≥ 1 of the runs | WebKit only | 1 of 5 (phases: ready, ready, ready, syncing, ready) | — | pass |
| S3 | Client A WebContent footprint, warm-up and end of 5 streams | Engine-specific (WebContent process footprint, stands in for JS heap) | ≤ 700 MiB | WebKit only | 852.6 MiB (562.5 MiB → 852.6 MiB) ✗ | — | **FAIL**: WebKit misses the absolute target |
| S3 | Client B WebContent footprint, warm-up and end of 5 streams | Engine-specific (WebContent process footprint, stands in for JS heap) | ≤ 700 MiB | WebKit only | 1037.8 MiB (589.8 MiB → 1037.8 MiB) ✗ | — | **FAIL**: WebKit misses the absolute target |
| S4 | WebContent footprint growth after 100 cycles | Engine-specific (WebContent process footprint, stands in for JS heap) | ≤ +35 MiB | WebKit only | 651.0 MiB → 825.7 MiB (+174.7 MiB) ✗ | — | **FAIL**: WebKit misses the absolute target |
| B8 | Platform features: color-mix, :has(), dvh, module worker, IndexedDB, ResizeObserver | Engine-specific (one-time WebKit check) | all present | WebKit only | 6 of 6 | — | pass |
| B8 | WebContent killed mid-stream: the reopen paints and reconnects | Engine-specific (one-time WebKit check) | ≤ 400 ms, connected | WebKit only | 2163.0 ms (ready), connected ✗ | — | **FAIL**: WebKit misses the absolute target |
| B8 | Chrome A and WebKit B on one chat: both paint the stream, same text | Engine-specific (one-time WebKit check) | both paint, same text | WebKit only | 50 / 50 paints, same text | — | pass |
| S15 | First page, Claude, 5000 + one 100 MB (50 rows) | Shared | ≤ 300 ms, every run | 28.6 ms worst of 5 | 28.6 ms worst of 5 | — | pass |
| S15 | First page, Codex, 5000 rollouts (50 rows) | Shared | ≤ 300 ms, every run | 71.1 ms worst of 5 | 71.1 ms worst of 5 | — | pass |
| S15 | Import the 100 MB session | Shared | ≤ 1500 ms | 209.3 ms | 209.3 ms | — | pass |
| S15 | Server RSS growth during that import | Shared | ≤ 64 MiB | 2.1 MiB | 2.1 MiB | — | pass |
| S16 | Snapshot applied, 100 rows open (p95 of the 50 heaviest tasks) | Engine-specific (Chrome: trace tasks; WebKit: rAF gaps − 1 frame) | ≤ 8 ms | 25.0 ms, worst 26.2 ms ✗ | 27.3 ms, worst 33.3 ms ✗ | — | **FAIL**: Chrome misses the target |
| S16 | Long tasks > 50 ms while 50 snapshots land | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | 1, longest 54.0 ms ✗ | none | — | **FAIL**: Chrome misses the target |
| S11 | Keystroke → paint p95, menu closed, frame-aligned | Shared | ≤ 16 ms | 23.9 ms (100 samples) ✗ | 11.0 ms (100 samples) | 0.46× | **FAIL**: Chrome misses the target |
| S11 | `/` → menu rows painted p95, cached list | Shared | ≤ 50 ms | 31.9 ms (20 samples) | 23.0 ms (20 samples) | 0.72× | pass |
| S11 | ArrowUp → recalled prompt painted p95, frame-aligned | Shared | ≤ 16 ms | 20.5 ms (50 samples) ✗ | 10.0 ms (50 samples) | 0.49× | **FAIL**: Chrome misses the target |
| S11 | Stash save → box cleared p95, local server | Shared | ≤ 300 ms | 73.8 ms (10 samples) | 476.0 ms (10 samples) ✗ | 6.45× | **FAIL**: WebKit misses the absolute target |
| S12 | `@` query → rows p95, 100k-file repo, warm | Shared | ≤ 100 ms | 25.3 ms (50 samples) | 17.0 ms (50 samples) | 0.67× | pass |
| S12 | `@` first query → rows, cold index, worst run | Shared | ≤ 500 ms | 340.2 ms (3 runs) | 2199.0 ms (3 runs) ✗ | 6.46× | **FAIL**: WebKit misses the absolute target |
| S12 | File-list requests during warm queries | Shared | 0 | 0 | 0 | — | pass |
| S12 | Cut results say so | Shared | a note | No match in the first 25,000 files only | No match in the first 25,000 files only | — | pass |
| S12 | Server RSS with an `@` listing | Shared | ≤ 250 MiB | 67.2 MiB | 72.9 MiB | — | pass |

## Other numbers

| Scenario | What | Chrome | WebKit |
| --- | --- | --- | --- |
| S1 | Cold open (navigation → painted) | 1101.7 ms | 2128.0 ms |
| S1 | Cold switch to the second chat | 162.3 ms | 692.0 ms |
| S1 | Warm switch p50 / max | 49.1 ms / 78.6 ms (100 switches) | 64.0 ms / 108.0 ms (100 switches) |
| S2 | Scroll run | 2096 blocks of 2100 loaded, 30.1 s, 17521 px/s, 644 frames | 2098 blocks of 2100 loaded, 30.1 s, 47144 px/s, 574 frames |
| S3 | Event → paint p50 / max, A and B | 138.4 ms / 753.5 ms; 212.5 ms / 732.3 ms | 28.0 ms / 1246.0 ms; 37.0 ms / 1733.0 ms |
| S3 | Server RSS mean / samples | 87.7 MiB / 300 | 91.8 MiB / 300 |
| S3 | JS heap A, B (after warm-up → end) | 9.2 MiB → 26.3 MiB; 9.0 MiB → 21.1 MiB | 562.5 MiB → 852.6 MiB; 589.8 MiB → 1037.8 MiB (WebContent footprint) |
| S4 | Switch p95 / reconnect p95 under load | 174.9 ms / 2033.0 ms | 103.0 ms / 1484.0 ms |
| S4 | JS heap A (after warm-up → end) | 11.5 MiB → 23.0 MiB | 651.0 MiB → 825.7 MiB (WebContent footprint) |
| S5 | Missed events / catch-up time / requests | 4932 / 1687.0 ms / /v1/conversations/01a18dc0-7c25-7f7e-aad2-55671cf82290/usage, /v1/chat-groups, /v1/projects, /v1/conversations/01a18dc0-7c25-7f7e-aad2-55671cf82290/git/status, /v1/conversations/01a18dc0-7c27-7be7-a601-b39bcba64d77/git/status, /v1/conversations/01a18dbf-f44c-73e8-9ed6-e51eda5bc5dc/git/status, /v1/conversations/01a18dc0-07ba-74ef-85bf-40555f8d28d1/git/status, /v1/conversations/01a18dbf-d7c6-7640-8e2c-1127ab80c195/git/status, /v1/models/favourites, /v1/peers, /v1/conversations/01a18dc0-7c20-7251-8fda-fb2e6a0b6c73/git/status, /v1/schedule/tasks, /v1/conversations/01a18dc0-7c25-7f7e-aad2-55671cf82290/import, /v1/worktrees, /v1/usage/limits, /v1/events | 4892 / 2754.0 ms / /v1/conversations/01a18dc5-298c-73a8-97fb-e47176676b44/git/status, /v1/conversations/01a18dc0-7c2d-7cb3-8456-a7bd9cc3138b/git/status, /v1/conversations/01a18dc0-7c2a-7048-9345-09706f3837f3/git/status, /v1/conversations/01a18dc0-7c27-7be7-a601-b39bcba64d77/git/status, /v1/peers, /v1/schedule/tasks, /v1/conversations/01a18dc5-d430-7d3e-a6ee-86c2bb090d8c/import, /v1/models/favourites, /v1/worktrees, /v1/usage/limits, /v1/events |
| S6 | Cold open runs, ms (without / with snapshot) | 942, 876, 917, 931, 879 / 319, 317, 291, 329, 325 | 2100, 2122, 2137, 2111, 2132 / 455, 463, 460, 531, 473 |
| S6 | Reopens whose first paint was the snapshot | 5 of 5 (phases: syncing, syncing, syncing, syncing, syncing) | 1 of 5 (phases: ready, ready, ready, syncing, ready) |
| S7 | Warm switch, frame start → painted, p50 / max | 46.0 ms / 56.8 ms | 59.0 ms / 80.0 ms |
| S7 | Preloaded switch p50 / max | 47.8 ms / 64.9 ms | 64.0 ms / 85.0 ms |
| S7 | Hovers that started the target's page load | 50 of 50 | 50 of 50 |
| S7 | Cold switch without hover, p50 / p95 (for comparison) | 67.4 ms / 73.0 ms (50 switches) | 83.0 ms / 101.0 ms (50 switches) |
| S8 | Painted frames where the transcript shrank | 0 of 220 (worst 0 px) | 0 of 80 (worst 0 px) |
| S13 | Count runs (ms) | 237, 238, 237, 253, 265, 240, 233, 236, 242, 237, 231, 235, 234, 238, 248, 235, 245, 233, 238, 233 | 248, 247, 249, 244, 250, 248, 246, 250, 248, 246, 248, 276, 244, 252, 244, 245, 249, 251, 243, 249 |
| S13 | Loaded-rows count runs (ms) | 26, 29, 28, 24, 30, 27, 25, 25, 24, 32, 28, 26, 28, 26, 25, 27, 27, 27, 28, 26 | 40, 34, 37, 56, 29, 46, 32, 40, 33, 39, 37, 48, 45, 37, 40, 36, 39, 28, 34, 40 |
| S13 | Enter samples loaded / page load; old-match steps without a load | 50 / 20; 0 | 50 / 20; 0 |
| S14 | Strip first paint runs (ms) | 105, 105, 97, 101, 107, 101, 102, 114, 110, 114 | 1086, 161, 174, 156, 212, 152, 153, 199, 165, 181 |
| S14 | Click samples loaded / page load | 10 / 10 | 10 / 10 |
| S14 | Heap with / without strip | 6.7 / 7.4 MiB | 538.2 / 577.9 MiB (WebContent footprint) |
| S13 | Find while streaming: matches before → after | 4 → 43 | 4 → 43 |
| S5 | Reconnect bytes, CDP body count (cross-check of the proxy) | 2096.4 KiB | n/a on webkit |
| S15 | Codex, a project with none of 5000 rollouts (reads every head) | 105.5 ms worst | 105.5 ms worst |
| S15 | Fixture: Claude in the project folder, 1 in 10 Codex rollouts | seeded in 261 ms; files sit in the page cache | seeded in 261 ms; files sit in the page cache |
| S16 | Counter changes painted for 50 snapshots | 50 | 50 |
| S11 | Blocks loaded in the typing chat | 2100 | 2100 |
| S11 | Keystroke → paint raw p50 / p95 (vsync wait included) | 27.0 ms / 29.5 ms | 10.0 ms / 14.0 ms |
| S11 | ArrowUp recall raw p50 / p95 | 12.7 ms / 19.0 ms | 13.0 ms / 15.0 ms |
| S12 | Repo files / listing bytes | 100000 / 710 KiB | 100000 / 709 KiB |
| S12 | `@` warm p50 / p95 | 14.4 ms / 25.3 ms | 13.0 ms / 17.0 ms |
| S12 | `@` cold runs | 333.5 ms, 340.2 ms, 338.0 ms | 2199.0 ms, 2160.0 ms, 2193.0 ms |

## Machine

- Chip: Neoverse-N1, 16 cores
- RAM: 31 GiB
- OS: linux 7.0.0-38-generic
- Node: v22.23.4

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
- **WebKit memory:** macOS `footprint`, or Linux proportional resident plus swapped pages (`Pss + SwapPss` from the page's `smaps_rollup`); no CDP, no `performance.memory`, no forced GC); the JS heap gates are n/a on WebKit (allowlisted) and footprint gates stand in.
- **WebKit long tasks:** no Long Tasks API, so a `requestAnimationFrame` gap over 50 ms counts as one; S17's trace becomes the worst rAF gap minus one frame. WebKit's clock is coarsened to 1 ms.
- **S7 on WebKit:** the click is a script `click()` inside a `requestAnimationFrame` callback on both engines, so the frame-start assumption does not depend on how the engine delivers real input.
- **B8 checks (WebKit rows):** platform features in a routed page, a `SIGKILL` of the page's WebContent process mid-stream then a reopen in the same context, and a Chrome A + WebKit B pair on one chat.
- **WebKit build:** Playwright's WebKit (MiniBrowser), headless. Not Safari, not WKWebView; no iOS memory limits, touch momentum or on-screen keyboard.
