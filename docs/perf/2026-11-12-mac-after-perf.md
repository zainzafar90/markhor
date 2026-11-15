# Markhor benchmark: mac-after-perf

Run 2026-11-12T01:10:34.619Z on commit `487f39c0c+dirty` with `pnpm bench --group phase --group import --group composer`. 16 of 78 gates failed, 2 warned.

- Chromium: 156.0.8078.4 (Playwright, headless)
- WebKit: Playwright WebKit 27.2 (build v2370), headless, on macOS 26.5.1 (Darwin 25.5.0); not Safari, not WKWebView
- Load average at start: 3.85 on 14 cores

Full run: 50,000 messages per seeded chat, 100 warm switches, 2000 blocks scrolled in 30 s, 5 chats streaming at 80 tokens/s for 300 s, 100 switch and reconnect cycles, 60 s offline at 60 s, 5 cold opens, 50 preloaded switches across 7 chats of 2,000 messages (300 ms hover).

## Gates

| Scenario | Gate | Class | Target | Chrome | WebKit | Ratio | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S1 | Warm switch p95 | Shared | ≤ 20 ms | 16.9 ms | 23.0 ms ✗ | 1.36× | **FAIL**: WebKit misses the absolute target |
| S1 | First page blocks | Shared | ≤ 100 | 100 | 100 | 1.00× | pass |
| S1 | First page size | Shared | ≤ 256 KiB | 198.9 KiB | 198.9 KiB | 1.00× | pass |
| S2 | Scroll FPS, average | Shared | ≥ 55 | 60.0 | 60.0 | — | pass |
| S2 | Long tasks > 50 ms, steady state | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S3 | Event → paint p95, client A | Shared | ≤ 20 ms | 81.2 ms (4624 samples) ✗ | 43.0 ms (4615 samples) ✗ | 0.53× | **FAIL**: Chrome misses the target |
| S3 | Event → paint p95, client B | Shared | ≤ 20 ms | 66.4 ms (4670 samples) ✗ | 35.0 ms (4665 samples) ✗ | 0.53× | **FAIL**: Chrome misses the target |
| S3 | Server RSS, max | Shared | ≤ 250 MiB | 45.3 MiB | 47.5 MiB | — | pass |
| S3 | Client A heap growth | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +17.6 MiB (16 MiB cache cap + 15%) | 10.5 → 28.4 MiB (+18.0) ✗ | n/a on WebKit | — | **FAIL**: Chrome misses the target |
| S3 | Client A heap | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ 250 MiB | 28.4 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S3 | Client B heap growth | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +17.6 MiB (16 MiB cache cap + 15%) | 10.4 → 22.9 MiB (+12.5) | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S3 | Client B heap | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ 250 MiB | 22.9 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S4 | After 10 warm-up cycles heap growth | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +18.0 MiB (16 MiB cache cap + 15%) | 13.6 → 27.4 MiB (+13.8) | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S4 | After 10 warm-up cycles heap | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ 250 MiB | 27.4 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S4 | Switch and reconnect cycles done during S3 | Shared | 100 | 100 | 100 | — | pass |
| S5 | Bytes on reconnect after 60 s offline | Shared | ≤ 2 × missed event bytes + 16 KiB | 2086.8 KiB for 2043.5 KiB missed (1.02×) | 2093.3 KiB for 2050.5 KiB missed (1.02×) | — | pass |
| S6 | Cold open → first painted rows, with snapshot | Shared | ≤ 400 ms | 96.1 ms (median of 5) | 105.0 ms (median of 5) | 1.09× | pass |
| S6 | Cold open → first painted rows, without snapshot | Shared | ≤ 800 ms | 156.7 ms (median of 5) | 176.0 ms (median of 5) | 1.12× | pass |
| S7 | Warm switch p95, click at frame start → painted | Shared | ≤ 16 ms | 12.9 ms (100 switches) | 20.0 ms (100 switches) ✗ | 1.55× | **FAIL**: WebKit misses the absolute target |
| S7 | Preloaded switch p95 (hover 300 ms, then click) | Shared | ≤ 50 ms | 20.6 ms (50 switches) | 26.0 ms (50 switches) | 1.26× | pass |
| S8 | Probe self-check: sees a scroll set in a later observer pass | Shared | ≥ 90% of ≥ 30 frames | 60 of 60 | 52 of 52 | — | pass |
| S8 | Frames off the bottom right after send (last layout pass) | Shared | 0 | 0 of 90 (worst 0 px) | 0 of 90 (worst 0 px) | — | pass |
| S8 | Frames off the bottom while following a stream (last layout pass) | Shared | 0 | 0 of 240 (worst 0 px) | 0 of 240 (worst 0 px) | — | pass |
| S8 | Every row rewraps at once while following: stays at the bottom | Shared | 0 frames off, gap ≤ 2 px after | 0 of 90 off (worst 0 px), gap after 0 px | 0 of 90 off (worst 0 px), gap after 0 px | — | pass |
| S8 | Newest row and Working line on screen, not overlapping, while streaming | Shared | 0 overlapping, 0 missing | 0 overlapping of 240 valid, 0 missing | 0 overlapping of 240 valid, 0 missing | — | pass |
| S8 | Scrolled up during a stream: a visible row holds its screen position | Shared | ≤ 1 px drift over 1 s | 0 px | 0 px | — | pass |
| S8 | Scrolled up during a stream: stays away from the bottom | Shared | gap ≥ 250 px after 1 s | 1618 px | 1618 px | — | pass |
| S17 | Chat column with the panel open, 1400 to 700 px | Shared | a column from 981 px up with the chat ≥ 480 px, else a sheet | 3 of 21 squeezed, 0 with no usable chat, 0 in the wrong mode, narrowest beside a column 376 px ✗ | 3 of 21 squeezed, 0 with no usable chat, 0 in the wrong mode, narrowest beside a column 376 px ✗ | — | **FAIL**: Chrome misses the target |
| S17 | Frames off the bottom while following a stream through the sweep | Shared | 0, gap ≤ 2 px after | 0 of 377 (worst 0 px), gap after 0 px | 0 of 376 (worst 0 px), gap after 0 px | — | pass |
| S17 | Pinned and idle, the window gets shorter: stays at the bottom | Shared | worst gap ≤ 2 px | 0 px | 0 px | — | pass |
| S17 | Scrolled up, widening 700 to 1400 px: a visible row holds its place | Shared | ≤ 1 px drift, not pulled back to the bottom | 0 px over 276 frames, gap after 989 px | 0 px over 254 frames, gap after 1001 px | — | pass |
| S17 | Shell boxes settle in the frame of each resize | Shared | longest run of moving frames ≤ 1 | 1 (379 frames) | 1 (377 frames) | — | pass |
| S17 | Main-thread task through the sweep (Chromium trace) | Engine-specific (Chrome: trace tasks; WebKit: worst rAF gap − 1 frame) | ≤ 16 ms | worst 11.8 ms, 0 over of 5487 | worst 21.3 ms, 2 over of 376 ✗ | — | **FAIL**: WebKit misses the absolute target |
| S17 | Panel open to first paint | Shared | ≤ 100 ms | worst 14.9 ms of 2 | worst 30.0 ms of 2 | 2.01× | **WARN**: ratio above 1.5× |
| S13 | Typing stops → count painted ("turn 2", 5067/6111) | Shared | ≤ 150 ms | 123.0 ms (20 samples) | 208.0 ms (20 samples) ✗ | 1.69× | **FAIL**: WebKit misses the absolute target |
| S13 | Same, 3-letter word ("seq", 21487/22430) | Shared | ≤ 150 ms | 164.9 ms (20 samples) ✗ | 528.0 ms (20 samples) ✗ | 3.20× | **FAIL**: Chrome misses the target |
| S13 | First find reply on the wire | Shared | < 64 KiB | 24.2 KiB | 24.2 KiB | — | pass |
| S13 | Enter → match painted, loaded | Shared | ≤ 20 ms | 16.5 ms (50 samples) | 21.0 ms (50 samples) ✗ | 1.27× | **FAIL**: WebKit misses the absolute target |
| S13 | Enter → match painted, page load | Shared | ≤ 250 ms | 58.6 ms (20 samples) | 96.0 ms (20 samples) | 1.64× | **WARN**: ratio above 1.5× |
| S13 | DOM nodes touched per step (not row mounting) | Shared | ≤ 40 | 2 | 2 | — | pass |
| S13 | Long tasks > 50 ms over the Enter run | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S13 | Scroll FPS with highlights on | Shared | ≥ 55 | 59.9 | 58.9 | — | pass |
| S13 | Long tasks while scrolling with highlights | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | 9, longest 64.0 ms ✗ | — | **FAIL**: WebKit misses the absolute target |
| S14 | Chat ready → strip painted | Shared | ≤ 50 ms | 19.2 ms (10 samples) | 58.0 ms (10 samples) ✗ | 3.02× | **FAIL**: WebKit misses the absolute target |
| S14 | Strip DOM nodes (84 marks, pitch ≥ 5.6 px) | Shared | ≤ 400, pitch ≥ 6 px | 87 | 87 | — | pass |
| S14 | Heap with strip vs without | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ +1 MiB | -0.05 MiB | n/a on WebKit | — | pass: n/a on WebKit (allowlisted: JS heap) |
| S14 | Click → turn painted, loaded | Shared | ≤ 100 ms | 17.2 ms (10 samples) | 18.0 ms (10 samples) | 1.05× | pass |
| S14 | Click → turn painted, page load | Shared | ≤ 250 ms | 66.4 ms (10 samples) | 75.0 ms (10 samples) | 1.13× | pass |
| S14 | Strip renders per streamed token (30 s stream) | Shared | 0 renders that change no mark | 2 idle of 2 renders ✗ | 2 idle of 2 renders ✗ | — | **FAIL**: Chrome misses the target |
| S21 | Bookmark click → strip mark painted | Shared | ≤ 100 ms | 39.8 ms (10 samples) | 22.0 ms (10 samples) | 0.55× | pass |
| S21 | Message-row renders per streamed token (30 s stream) | Shared | 0 renders that change no time label | 0 idle of 1 renders | 0 idle of 1 renders | — | pass |
| S13 | Event → paint p95 with find open on a matching stream | Shared | ≤ 50 ms | 22.2 ms (465 samples) | 22.0 ms (465 samples) | 0.99× | pass |
| S13 | Streamed matches counted; view kept following | Shared | total grows, at bottom | 4 → 43, at bottom | 4 → 43, at bottom | — | pass |
| S14 | Long tasks while streaming with find and strip | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S4 | Proxy cut → connected again p95, under load | Shared | ≤ 30000 ms | 2436.0 ms (100 cycles) | 2492.0 ms (100 cycles) | 1.02× | pass |
| S1 | Main chunk, gzip (the entry file) | Shared | ≤ 250.0 KiB | 288.8 KiB ✗ | 288.8 KiB ✗ | — | **FAIL**: Chrome misses the target |
| S6 | Reopens whose first paint was the IndexedDB snapshot | Engine-specific (one-time WebKit check) | ≥ 1 of the runs | WebKit only | 5 of 5 (phases: syncing, syncing, syncing, syncing, syncing) | — | pass |
| S3 | Client A WebContent footprint, warm-up and end of 5 streams | Engine-specific (WebContent process footprint, stands in for JS heap) | ≤ 700 MiB | WebKit only | 613.2 MiB (157.1 MiB → 613.2 MiB) | — | pass |
| S3 | Client B WebContent footprint, warm-up and end of 5 streams | Engine-specific (WebContent process footprint, stands in for JS heap) | ≤ 700 MiB | WebKit only | 983.5 MiB (156.4 MiB → 983.5 MiB) ✗ | — | **FAIL**: WebKit misses the absolute target |
| S4 | WebContent footprint growth after 100 cycles | Engine-specific (WebContent process footprint, stands in for JS heap) | ≤ +35 MiB | WebKit only | 183.1 MiB → 267.4 MiB (+84.3 MiB) ✗ | — | **FAIL**: WebKit misses the absolute target |
| B8 | Platform features: color-mix, :has(), dvh, module worker, IndexedDB, ResizeObserver | Engine-specific (one-time WebKit check) | all present | WebKit only | 6 of 6 | — | pass |
| B8 | WebContent killed mid-stream: the reopen paints and reconnects | Engine-specific (one-time WebKit check) | ≤ 400 ms, connected | WebKit only | 181.0 ms (ready), connected | — | pass |
| B8 | Chrome A and WebKit B on one chat: both paint the stream, same text | Engine-specific (one-time WebKit check) | both paint, same text | WebKit only | 49 / 49 paints, same text | — | pass |
| S15 | First page, Claude, 5000 + one 100 MB (50 rows) | Shared | ≤ 300 ms, every run | 13.7 ms worst of 5 | 13.7 ms worst of 5 | — | pass |
| S15 | First page, Codex, 5000 rollouts (50 rows) | Shared | ≤ 300 ms, every run | 35.9 ms worst of 5 | 35.9 ms worst of 5 | — | pass |
| S15 | Import the 100 MB session | Shared | ≤ 1500 ms | 72.3 ms | 72.3 ms | — | pass |
| S15 | Server RSS growth during that import | Shared | ≤ 64 MiB | 0.6 MiB | 0.6 MiB | — | pass |
| S16 | Snapshot applied, 100 rows open (p95 of the 50 heaviest tasks) | Engine-specific (Chrome: trace tasks; WebKit: rAF gaps − 1 frame) | ≤ 8 ms | 6.5 ms, worst 7.3 ms | 5.3 ms, worst 20.3 ms | — | pass |
| S16 | Long tasks > 50 ms while 50 snapshots land | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | none | — | pass |
| S11 | Keystroke → paint p95, menu closed, frame-aligned | Shared | ≤ 16 ms | 3.0 ms (100 samples) | 4.0 ms (100 samples) | 1.35× | pass |
| S11 | `/` → menu rows painted p95, cached list | Shared | ≤ 50 ms | 14.5 ms (20 samples) | 10.0 ms (20 samples) | 0.69× | pass |
| S11 | ArrowUp → recalled prompt painted p95, frame-aligned | Shared | ≤ 16 ms | 9.6 ms (50 samples) | 3.0 ms (50 samples) | 0.31× | pass |
| S11 | Stash save → box cleared p95, local server | Shared | ≤ 300 ms | 28.5 ms (10 samples) | 20.0 ms (10 samples) | 0.70× | pass |
| S12 | `@` query → rows p95, 100k-file repo, warm | Shared | ≤ 100 ms | 12.4 ms (50 samples) | 13.0 ms (50 samples) | 1.05× | pass |
| S12 | `@` first query → rows, cold index, worst run | Shared | ≤ 500 ms | 440.4 ms (3 runs) | 436.0 ms (3 runs) | 0.99× | pass |
| S12 | File-list requests during warm queries | Shared | 0 | 0 | 0 | — | pass |
| S12 | Cut results say so | Shared | a note | No match in the first 25,000 files only | No match in the first 25,000 files only | — | pass |
| S12 | Server RSS with an `@` listing | Shared | ≤ 250 MiB | 28.5 MiB | 27.7 MiB | — | pass |

## Other numbers

| Scenario | What | Chrome | WebKit |
| --- | --- | --- | --- |
| S1 | Cold open (navigation → painted) | 261.3 ms | 299.0 ms |
| S1 | Cold switch to the second chat | 19.2 ms | 39.0 ms |
| S1 | Warm switch p50 / max | 15.6 ms / 20.9 ms (100 switches) | 18.0 ms / 39.0 ms (100 switches) |
| S2 | Scroll run | 2096 blocks of 2100 loaded, 30.0 s, 19091 px/s, 1801 frames | 1994 blocks of 2100 loaded, 30.0 s, 18577 px/s, 1801 frames |
| S3 | Event → paint p50 / max, A and B | 15.8 ms / 183.5 ms; 17.2 ms / 208.3 ms | 15.0 ms / 103.0 ms; 17.0 ms / 96.0 ms |
| S3 | Server RSS mean / samples | 42.9 MiB / 299 | 46.2 MiB / 299 |
| S3 | JS heap A, B (after warm-up → end) | 10.5 MiB → 28.4 MiB; 10.4 MiB → 22.9 MiB | 157.1 MiB → 613.2 MiB; 156.4 MiB → 983.5 MiB (WebContent footprint) |
| S4 | Switch p95 / reconnect p95 under load | 35.1 ms / 2436.0 ms | 38.0 ms / 2492.0 ms |
| S4 | JS heap A (after warm-up → end) | 13.6 MiB → 27.4 MiB | 183.1 MiB → 267.4 MiB (WebContent footprint) |
| S5 | Missed events / catch-up time / requests | 4944 / 136.0 ms / /v1/projects, /v1/chat-groups, /v1/update, /v1/conversations/01a1cd56-e1f3-7284-bf4e-1700c573b34e/usage, /v1/conversations/01a1cd56-e1f9-7753-952a-23fed1f39c3b/git/status, /v1/conversations/01a1cd56-e1f5-70cf-9f73-582907143be8/git/status, /v1/conversations/01a1cd56-e1f7-79ca-9af2-093d654083e4/git/status, /v1/conversations/01a1cd56-7c16-7420-bea0-d06d0fdbc672/git/status, /v1/conversations/01a1cd56-6c7e-757e-92c4-97716a5067d1/git/status, /v1/conversations/01a1cd56-538f-78e8-99d0-688952cbcbd0/git/status, /v1/schedule/tasks, /v1/peers, /v1/usage/limits, /v1/worktrees, /v1/conversations/01a1cd56-e1f3-7284-bf4e-1700c573b34e/import, /v1/events | 4940 / 106.0 ms / /v1/update, /v1/chat-groups, /v1/conversations/01a1cd5c-101b-7304-b926-2969bac1bb86/usage, /v1/conversations/01a1cd5b-a87e-7a87-90d0-b18536cc8dfb/git/status, /v1/conversations/01a1cd5b-9822-7ddd-8ad8-d934f5a260af/git/status, /v1/conversations/01a1cd5b-7e88-7387-8266-36d05cc29ca8/git/status, /v1/conversations/01a1cd56-e1f1-74c6-af9e-039333b9e92b/git/status, /v1/conversations/01a1cd56-e1f9-7753-952a-23fed1f39c3b/git/status, /v1/conversations/01a1cd56-e1f5-70cf-9f73-582907143be8/git/status, /v1/schedule/tasks, /v1/peers, /v1/conversations/01a1cd5c-101b-7304-b926-2969bac1bb86/import, /v1/worktrees, /v1/usage/limits, /v1/events, /v1/projects |
| S6 | Cold open runs, ms (without / with snapshot) | 152, 153, 159, 157, 160 / 96, 97, 91, 98, 87 | 188, 182, 172, 176, 175 / 109, 105, 103, 100, 107 |
| S6 | Reopens whose first paint was the snapshot | 5 of 5 (phases: syncing, syncing, syncing, syncing, syncing) | 5 of 5 (phases: syncing, syncing, syncing, syncing, syncing) |
| S7 | Warm switch, frame start → painted, p50 / max | 11.8 ms / 14.2 ms | 17.0 ms / 31.0 ms |
| S7 | Preloaded switch p50 / max | 13.6 ms / 21.9 ms | 23.0 ms / 27.0 ms |
| S7 | Hovers that started the target's page load | 50 of 50 | 50 of 50 |
| S7 | Cold switch without hover, p50 / p95 (for comparison) | 18.9 ms / 20.4 ms (50 switches) | 25.0 ms / 27.0 ms (50 switches) |
| S8 | Painted frames where the transcript shrank | 6 of 240 (worst 25 px) | 10 of 240 (worst 26 px) |
| S13 | Count runs (ms) | 121, 121, 109, 123, 109, 123, 122, 108, 123, 110, 124, 120, 108, 121, 108, 121, 109, 110, 121, 108 | 126, 113, 208, 116, 113, 111, 113, 113, 113, 114, 215, 114, 112, 115, 113, 115, 113, 114, 112, 162 |
| S13 | Loaded-rows count runs (ms) | 45, 44, 62, 45, 45, 44, 44, 45, 44, 45, 44, 45, 45, 45, 46, 46, 45, 45, 44, 47 | 36, 35, 34, 35, 34, 35, 36, 34, 35, 34, 35, 35, 35, 35, 34, 34, 35, 34, 36, 34 |
| S13 | Enter samples loaded / page load; old-match steps without a load | 50 / 20; 0 | 50 / 20; 0 |
| S14 | Strip first paint runs (ms) | 8, 3, 18, 14, 19, 14, 19, 16, 4, 4 | 39, 42, 48, 37, 36, 51, 39, 58, 36, 41 |
| S14 | Click samples loaded / page load | 10 / 10 | 10 / 10 |
| S14 | Heap with / without strip | 8.5 / 8.5 MiB | 285.6 / 212.7 MiB (WebContent footprint) |
| S13 | Find while streaming: matches before → after | 4 → 43 | 4 → 43 |
| S5 | Reconnect bytes, CDP body count (cross-check of the proxy) | 2047.7 KiB | n/a on webkit |
| S15 | Codex, a project with none of 5000 rollouts (reads every head) | 103.6 ms worst | 103.6 ms worst |
| S15 | Fixture: Claude in the project folder, 1 in 10 Codex rollouts | seeded in 866 ms; files sit in the page cache | seeded in 866 ms; files sit in the page cache |
| S16 | Counter changes painted for 50 snapshots | 50 | 50 |
| S11 | Blocks loaded in the typing chat | 2100 | 2100 |
| S11 | Keystroke → paint raw p50 / p95 (vsync wait included) | 15.4 ms / 15.8 ms | 16.0 ms / 17.0 ms |
| S11 | ArrowUp recall raw p50 / p95 | 12.3 ms / 15.2 ms | 9.0 ms / 11.0 ms |
| S12 | Repo files / listing bytes | 100000 / 733 KiB | 100000 / 650 KiB |
| S12 | `@` warm p50 / p95 | 12.0 ms / 12.4 ms | 11.0 ms / 13.0 ms |
| S12 | `@` cold runs | 440.4 ms, 391.5 ms, 391.8 ms | 436.0 ms, 386.0 ms, 386.0 ms |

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
- **WebKit memory:** macOS `footprint`, or Linux proportional resident plus swapped pages (`Pss + SwapPss` from the page's `smaps_rollup`); no CDP, no `performance.memory`, no forced GC); the JS heap gates are n/a on WebKit (allowlisted) and footprint gates stand in.
- **WebKit long tasks:** no Long Tasks API, so a `requestAnimationFrame` gap over 50 ms counts as one; S17's trace becomes the worst rAF gap minus one frame. WebKit's clock is coarsened to 1 ms.
- **S7 on WebKit:** the click is a script `click()` inside a `requestAnimationFrame` callback on both engines, so the frame-start assumption does not depend on how the engine delivers real input.
- **B8 checks (WebKit rows):** platform features in a routed page, a `SIGKILL` of the page's WebContent process mid-stream then a reopen in the same context, and a Chrome A + WebKit B pair on one chat.
- **WebKit build:** Playwright's WebKit (MiniBrowser), headless. Not Safari, not WKWebView; no iOS memory limits, touch momentum or on-screen keyboard.
