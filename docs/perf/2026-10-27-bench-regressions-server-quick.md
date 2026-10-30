# Markhor benchmark: quick

Run 2026-10-27T12:10:52.117Z on commit `a8d0ca3e+dirty` with `pnpm bench --quick --group phase --group import --group composer --group input --group layout --group activity --group git --group checkpoints --group rewind --group project-search --group turn-diffs --group reply-comments --group rich-replies --group file-tree --group file-editor --group dictation --group prs --group pr-review --group schedule --group terminal --group fan-out --group voice --group agents --group preview --group mcp --group share --group handoff --group accounts --group move --group acp`. 7 of 194 gates failed, 0 warned.

- Chromium: 156.0.8078.4 (Playwright, headless)
- WebKit: not run
- Not measured, a run group failed: Chrome: page.evaluate: Error: bookmark mark did not follow in 10 s: Remove bookmark, 
- Not measured, a run group failed: Chrome: page.evaluate: Error: no popover after the selection

Quick run: 50,000 messages per seeded chat, 20 warm switches, 500 blocks scrolled in 10 s, 5 chats streaming at 80 tokens/s for 60 s, 10 switch and reconnect cycles, 15 s offline at 20 s, 3 cold opens, 14 preloaded switches across 7 chats of 2,000 messages (300 ms hover).

## Gates

| Scenario | Gate | Class | Target | Chrome | WebKit | Ratio | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S15 | First page, Claude, 5000 + one 100 MB (50 rows) | Shared | ≤ 300 ms, every run | 12.7 ms worst of 5 | not measured (WebKit not run) | — | pass |
| S15 | First page, Codex, 5000 rollouts (50 rows) | Shared | ≤ 300 ms, every run | 28.4 ms worst of 5 | not measured (WebKit not run) | — | pass |
| S15 | Import the 100 MB session | Shared | ≤ 1500 ms | 64.3 ms | not measured (WebKit not run) | — | pass |
| S15 | Server RSS growth during that import | Shared | ≤ 64 MiB | 2.1 MiB | not measured (WebKit not run) | — | pass |
| S16 | Snapshot applied, 100 rows open (p95 of the 50 heaviest tasks) | Engine-specific (Chrome: trace tasks; WebKit: rAF gaps − 1 frame) | ≤ 8 ms | 3.9 ms, worst 4.5 ms | not measured (WebKit not run) | — | pass |
| S16 | Long tasks > 50 ms while 50 snapshots land | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | not measured (WebKit not run) | — | pass |
| S11 | Keystroke → paint p95, menu closed, frame-aligned | Shared | ≤ 16 ms | 4.8 ms (100 samples) | not measured (WebKit not run) | — | pass |
| S11 | `/` → menu rows painted p95, cached list | Shared | ≤ 50 ms | 14.6 ms (20 samples) | not measured (WebKit not run) | — | pass |
| S11 | ArrowUp → recalled prompt painted p95, frame-aligned | Shared | ≤ 16 ms | 3.6 ms (50 samples) | not measured (WebKit not run) | — | pass |
| S11 | Stash save → box cleared p95, local server | Shared | ≤ 300 ms | 30.3 ms (10 samples) | not measured (WebKit not run) | — | pass |
| S12 | `@` query → rows p95, 100k-file repo, warm | Shared | ≤ 100 ms | 14.0 ms (50 samples) | not measured (WebKit not run) | — | pass |
| S12 | `@` first query → rows, cold index, worst run | Shared | ≤ 500 ms | 280.9 ms (3 runs) | not measured (WebKit not run) | — | pass |
| S12 | File-list requests during warm queries | Shared | 0 | 0 | not measured (WebKit not run) | — | pass |
| S12 | Cut results say so | Shared | a note | Searching the first 25,000 files only | not measured (WebKit not run) | — | pass |
| S12 | Server RSS with an `@` listing | Shared | ≤ 250 MiB | 23.5 MiB | not measured (WebKit not run) | — | pass |
| S9 | Steer accept, HTTP round trip p95, live fake turn | Shared | ≤ 100 ms | 2.6 ms (30 samples) | not measured (WebKit not run) | — | pass |
| S9 | Steer click → row painted p95, sender, frame-aligned | Shared | ≤ 50 ms | 22.2 ms (20 samples) | not measured (WebKit not run) | — | pass |
| S9 | Steer acked → row painted p95, second page | Shared | ≤ 50 ms | 14.9 ms (20 samples) | not measured (WebKit not run) | — | pass |
| S9 | Server RSS after 20 steers on one live turn | Shared | ≤ 250 MiB | 17.8 MiB | not measured (WebKit not run) | — | pass |
| S10a | Add a 3 MB PNG → tile painted p95, no upload wait | Shared | ≤ 100 ms | 14.6 ms (10 samples) | not measured (WebKit not run) | — | pass |
| S10b | PROXY (not HEIC): 12 MP JPEG → thumbnail painted, worst run | Shared | ≤ 1500 ms | 56.5 ms (3 runs) | not measured (WebKit not run) | — | pass |
| S10b | PROXY (not HEIC): main-thread long tasks, add → thumbnail | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none > 50 ms | none | not measured (WebKit not run) | — | pass |
| S10c | 10 MiB file through the web app → tile ready p95 | Shared | ≤ 1000 ms (≥ 20 MiB/s) | 49.7 ms, 241 MiB/s at p50 (5 runs) | not measured (WebKit not run) | — | pass |
| S10d | Send with 3 ready images → HTTP ack p95 | Shared | ≤ 150 ms | 7.1 ms (20 samples) | not measured (WebKit not run) | — | pass |
| S10 | Server RSS, max during a 50 MiB upload | Shared | ≤ 250 MiB | 52.7 MiB | not measured (WebKit not run) | — | pass |
| S17 | Chat column with the panel open, 1400 to 700 px | Shared | ≥ 480 px beside a column, else a sheet | 0 of 21 squeezed, 0 without a panel, narrowest beside a column 484 px | not measured (WebKit not run) | — | pass |
| S17 | Frames off the bottom while following a stream through the sweep | Shared | 0, gap ≤ 2 px after | 0 of 376 (worst 0 px), gap after 0 px | not measured (WebKit not run) | — | pass |
| S17 | Pinned and idle, the window gets shorter: stays at the bottom | Shared | worst gap ≤ 2 px | 0 px | not measured (WebKit not run) | — | pass |
| S17 | Scrolled up, widening 700 to 1400 px: a visible row holds its place | Shared | ≤ 1 px drift, not pulled back to the bottom | 0 px over 276 frames, gap after 131 px | not measured (WebKit not run) | — | pass |
| S17 | Shell boxes settle in the frame of each resize | Shared | longest run of moving frames ≤ 1 | 1 (377 frames) | not measured (WebKit not run) | — | pass |
| S17 | Main-thread task through the sweep (Chromium trace) | Engine-specific (Chrome: trace tasks; WebKit: worst rAF gap − 1 frame) | ≤ 16 ms | worst 6.3 ms, 0 over of 5505 | not measured (WebKit not run) | — | pass |
| S17 | Panel open to first paint | Shared | ≤ 100 ms | worst 16.9 ms of 2 | not measured (WebKit not run) | — | pass |
| S28 | Label written while the run streams (a dead line cannot pass) | Shared | ≥ 2 writes per pass | 20 collapsed, 23 expanded | not measured (WebKit not run) | — | pass |
| S28 | Tail renders while 100 thought deltas/s stream | Shared | ≤ 4 per second | 0.00 per second | not measured (WebKit not run) | — | pass |
| S28 | Panel renders while expanded and streaming | Shared | ≤ 4 per second | 3.28 per second | not measured (WebKit not run) | — | pass |
| S28 | Label changes in any one second | Shared | ≤ 4 | 4.00 per second | not measured (WebKit not run) | — | pass |
| S28 | Tool result event to label painted | Shared | ≤ 50 ms | 12.5 ms (4 samples) | not measured (WebKit not run) | — | pass |
| S28 | Collapsed line DOM elements | Shared | ≤ 6 | 6 | not measured (WebKit not run) | — | pass |
| S28 | Label derivation per update, 100 KB thought (p95 of 2276) | Shared | ≤ 0.2 ms | 0.1 ms | not measured (WebKit not run) | — | pass |
| S28 | Elapsed after a reload mid-run, off from the run's age | Shared | ≤ 2 s | 5 s shown, 5.1 s old | not measured (WebKit not run) | — | pass |
| S28 | Long tasks > 50 ms while expanded and streaming | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | not measured (WebKit not run) | — | pass |
| S28 | Long tasks > 50 ms while collapsed and streaming | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | not measured (WebKit not run) | — | pass |
| S23 | Status read, 10,000-file repo, no fetch | Shared | ≤ 150 ms p95 | 81.5 ms (20 samples) | not measured (WebKit not run) | — | pass |
| S23 | Refresh with fetch against a local bare remote, worst run | Shared | ≤ 2000 ms | 113.6 ms (5 runs) | not measured (WebKit not run) | — | pass |
| S23 | Status read while a refresh is in flight (the bar never waits for the fetch) | Shared | ≤ 150 ms p95 | 74.3 ms (5 samples) | not measured (WebKit not run) | — | pass |
| S23 | Commit sent → first git.progress on the event stream (server side) | Shared | ≤ 200 ms p95 | 91.0 ms (8 samples) | not measured (WebKit not run) | — | pass |
| S19 | Start snapshot, 10,000-file repo, 5 files changed | Shared | p95 ≤ 150 ms | 67.0 ms (11 turns) | not measured (WebKit not run) | — | pass |
| S19 | Start snapshot, 100,000-file repo, 5 files changed | Shared | p95 ≤ 600 ms | 366.0 ms (11 turns) | not measured (WebKit not run) | — | pass |
| S19 | Cold first start snapshot, 100,000 files | Shared | ≤ 2000 ms or skipped | 365.0 ms | not measured (WebKit not run) | — | pass |
| S19 | End snapshot recorded, 10,000-file repo, 5 files changed | Shared | p95 ≤ 300 ms | 71.0 ms (12 turns) | not measured (WebKit not run) | — | pass |
| S19 | Store growth, 40 turns of 5 files of 20 KiB | Shared | ≤ 15 MiB | 3.9 MiB of bytes, 5.1 MiB of disk blocks | not measured (WebKit not run) | — | pass |
| S19 | Checkout .git growth after the turns (hard fail) | Shared | 0 bytes | 0 bytes, 0 entries | not measured (WebKit not run) | — | pass |
| S19 | Server RSS growth during snapshots | Shared | ≤ 32 MiB | 2.4 MiB worst of both repos | not measured (WebKit not run) | — | pass |
| S20 | Rewind chat only, 1000-turn chat (server) | Shared | p95 ≤ 300 ms | 18.6 ms (10 samples) | not measured (WebKit not run) | — | pass |
| S20 | Rewind with 50 files (server) | Shared | p95 ≤ 1000 ms | 484.8 ms (4 samples) | not measured (WebKit not run) | — | pass |
| S20 | Undo rewind, chat and files (server) | Shared | p95 ≤ 1000 ms | 49.9 ms (14 samples) | not measured (WebKit not run) | — | pass |
| S20 | Retry: rewind then resend accepted, 1000-turn chat (server) | Shared | p95 ≤ 400 ms | 6.8 ms (10 samples) | not measured (WebKit not run) | — | pass |
| S20 | Fork of a 10,000-block chat (server) | Shared | p95 ≤ 1000 ms | 676.4 ms (5 samples) | not measured (WebKit not run) | — | pass |
| S26 | Project search, common word, 100,000-file repo | Shared | p95 ≤ 400 ms | 42.4 ms (16 searches) | not measured (WebKit not run) | — | pass |
| S26 | Project search, rare word, 100,000-file repo | Shared | p95 ≤ 250 ms | 19.0 ms (8 searches) | not measured (WebKit not run) | — | pass |
| S26 | First search after server start (page cache not purged) | Shared | ≤ 1500 ms | 1645.9 ms ✗ | not measured (WebKit not run) | — | **FAIL**: Chrome misses the target |
| S26 | Largest reply | Shared | ≤ 256 KiB | 40.7 KiB | not measured (WebKit not run) | — | pass |
| S26 | Server RSS growth during searches (index built) | Shared | ≤ 16 MiB | 0.0 MiB | not measured (WebKit not run) | — | pass |
| S26 | Server RSS added by the index (total cap) | Shared | ≤ 256 MiB | 110.4 MiB | not measured (WebKit not run) | — | pass |
| S26 | Server CPU over a quiet window with the index live | Shared | ≤ 50 ms | 0 ms in 5 s | not measured (WebKit not run) | — | pass |
| S26 | Child processes left after an aborted scan (hard fail) | Shared | 0 | 0 after 5 aborts | not measured (WebKit not run) | — | pass |
| S22 | Turn rows, 12-turn chat (stored rows, no git) | Shared | p95 ≤ 100 ms | 1.8 ms (20 reads) | not measured (WebKit not run) | — | pass |
| S22 | Open a 200-file diff to now (folder read and file list) | Shared | p95 ≤ 150 ms | 242.3 ms (20 reads) ✗ | not measured (WebKit not run) | — | **FAIL**: Chrome misses the target |
| S22 | First patch of the 200-file diff | Shared | p95 ≤ 300 ms | 17.6 ms (20 reads) | not measured (WebKit not run) | — | pass |
| S22 | "So far" on the 10,000-file repo | Shared | p95 ≤ 150 ms | 101.9 ms (20 reads) | not measured (WebKit not run) | — | pass |
| S22 | First response, 200-file diff (list only) | Shared | ≤ 64 KiB | 26.1 KiB | not measured (WebKit not run) | — | pass |
| S33 | Diagram, math and image code in the first load, files | Shared | 0 | 0 | not measured (WebKit not run) | — | pass |
| S33 | 100-node flowchart drawn after its fence closes, p95 | Shared | ≤ 500 ms | 380.8 ms (8 samples) | not measured (WebKit not run) | — | pass |
| S33 | Diagrams that failed or never finished | Shared | 0 | 0 | not measured (WebKit not run) | — | pass |
| S33 | Main-thread tasks > 50 ms while drawing | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | 17, longest 144.0 ms ✗ | not measured (WebKit not run) | — | **FAIL**: Chrome misses the target |
| S33 | 200 inline formulas drawn, total (math chunk and worker warm) | Shared | ≤ 400 ms | 4 ms | not measured (WebKit not run) | — | pass |
| S33 | One inline formula, mean | Shared | ≤ 2 ms | 0.02 ms | not measured (WebKit not run) | — | pass |
| S33 | Main-thread tasks > 50 ms while 200 formulas draw | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | not measured (WebKit not run) | — | pass |
| S33 | Diagram re-renders during a 5 s stream at 100 deltas/s | Shared | 0 | 0 | not measured (WebKit not run) | — | pass |
| S33 | Scroll FPS with 50 diagrams, average | Shared | ≥ 55 | 60.1 | not measured (WebKit not run) | — | pass |
| S33 | Long tasks > 50 ms scrolling the diagram chat | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | not measured (WebKit not run) | — | pass |
| S33 | Remote images mounted as a chip, not loaded (rows in view) | Shared | ≥ 1 | 200 | not measured (WebKit not run) | — | pass |
| S33 | Requests to other hosts, 1000 remote images rendered and scrolled | Shared | 0 | 0 | not measured (WebKit not run) | — | pass |
| S33 | Requests to other hosts after one tap on one chip | Shared | 1 | 1 | not measured (WebKit not run) | — | pass |
| S31 | Build the tree from 24,922 paths | Shared | ≤ 40 ms | 4.5 ms | not measured (WebKit not run) | — | pass |
| S31 | Click → 2,000-child folder painted p95 | Shared | ≤ 16 ms | 4.6 ms (10 samples) | not measured (WebKit not run) | — | pass |
| S31 | Filter keystroke → rows painted p95, 24,922 paths | Shared | ≤ 30 ms | 6.0 ms (30 samples) | not measured (WebKit not run) | — | pass |
| S31 | Click → 1 MiB text file painted p95 | Shared | ≤ 150 ms | 81.8 ms (12 samples) | not measured (WebKit not run) | — | pass |
| S31 | Click → 4 MiB PNG painted p95 | Shared | ≤ 400 ms | 68.8 ms (10 samples) | not measured (WebKit not run) | — | pass |
| S31 | JS heap added by opening the tab on the full list | Chrome-only, n/a on WebKit (CDP JS heap; WebKit has WebContent footprint rows) | ≤ 8 MiB | 4.8 MiB | n/a on WebKit | — | pass |
| S31 | File calls in 3 s with the tab never opened | Shared | 0 | 0 | not measured (WebKit not run) | — | pass |
| S31 | File calls in 3 s after the tab closed | Shared | 0 | 0 | not measured (WebKit not run) | — | pass |
| S31 | Tree timers started in 3 s after the tab closed | Shared | 0 | 0 | not measured (WebKit not run) | — | pass |
| S32 | Editor code fetched before the first Edit (bytes) | Shared | 0 | 0 | not measured (WebKit not run) | — | pass |
| S32 | Edit → editor painted p95, code fetched first | Shared | ≤ 300 ms | 33.7 ms (5 samples) | not measured (WebKit not run) | — | pass |
| S32 | Keypress → painted p95, 1 MiB file | Shared | ≤ 16 ms | 13.6 ms (30 samples) | not measured (WebKit not run) | — | pass |
| S32 | Keypress → painted p95, 50 KiB with colours | Shared | ≤ 16 ms | 6.0 ms (30 samples) | not measured (WebKit not run) | — | pass |
| S32 | Save request p95, 100 KiB file | Shared | ≤ 150 ms | 1.4 ms (10 samples) | not measured (WebKit not run) | — | pass |
| S32 | Save → Saved shown p95, 100 KiB file | Shared | ≤ 300 ms | 87.0 ms (10 samples) | not measured (WebKit not run) | — | pass |
| S32 | Races the save did not refuse, of 20 | Shared | 0 | 0 | not measured (WebKit not run) | — | pass |
| S32 | Races that lost the other writer's text, of 20 | Shared | 0 | 0 | not measured (WebKit not run) | — | pass |
| S32 | Torn files or lost mode bits after kill -9, of 1000 | Shared | 0 | 0 | not measured (WebKit not run) | — | pass |
| S32 | File calls in 3 s with the editor open and idle | Shared | 0 | 0 | not measured (WebKit not run) | — | pass |
| S32 | Editor timers started in 3 s idle | Shared | 0 | 0 | not measured (WebKit not run) | — | pass |
| S27 | Press → Listening painted p95, page side with no native delay | Shared | ≤ 300 ms | 37.3 ms (10 samples) | not measured (WebKit not run) | — | pass |
| S27 | Release → 10 s of speech painted in the box p95, page side | Shared | ≤ 800 ms | 28.3 ms (10 samples) | not measured (WebKit not run) | — | pass |
| S27 | Partial text updates a second at 50 partials a second | Shared | ≤ 10/s | 8.0/s (24 of 138 sent) | not measured (WebKit not run) | — | pass |
| S27 | Long tasks across a take at 50 partials a second | Engine-specific (Chrome: longtask observer; WebKit: rAF gap > 50 ms) | none | none | not measured (WebKit not run) | — | pass |
| S27 | Keystroke → paint p95 with the mic mounted (S11 path), frame-aligned | Shared | ≤ 16 ms | 4.9 ms (100 samples) | not measured (WebKit not run) | — | pass |
| S27 | Recognizer starts, language lookups, listeners or ticks alive while idle | Shared | 0 | 0 | not measured (WebKit not run) | — | pass |
| S27 | A draft typed on mid-take still gets the speech, at the end, with a note | Engine-specific (one-time WebKit check) | kept | kept | not measured (WebKit not run) | — | pass |
| S29 | PR list, cache warm | Shared | p95 ≤ 100 ms | 13.4 ms (20 reads) | not measured (WebKit not run) | — | pass |
| S29 | PR list, cold, fake gh with 300 ms latency | Shared | p95 ≤ 1000 ms | 337.2 ms (5 reads) | not measured (WebKit not run) | — | pass |
| S29 | First patch of the 300-file PR, server side | Shared | p95 ≤ 300 ms | 12.4 ms (20 reads) | not measured (WebKit not run) | — | pass |
| S29 | gh calls with the pane hidden | Shared | ≤ 0 gh calls | 0 calls in 5 s | not measured (WebKit not run) | — | pass |
| S29 | Server RSS growth, 20 cached PRs | Shared | ≤ 16 MiB | 3.5 MiB | not measured (WebKit not run) | — | pass |
| S30 | Post to shown, fake gh with 300 ms latency, server side | Shared | p95 ≤ 1200 ms | 1026.4 ms (20 posts) | not measured (WebKit not run) | — | pass |
| S30 | Draft save, server side | Shared | p95 ≤ 50 ms | 11.7 ms (40 saves) | not measured (WebKit not run) | — | pass |
| S30 | Draft saves from typing, client timer | Shared | ≤ 1 write per 2 s | 2 saves in 8.6 s | not measured (WebKit not run) | — | pass |
| S30 | gh calls with no PR pane open | Shared | 0 gh calls | 0 calls in 5 s | not measured (WebKit not run) | — | pass |
| S30 | Hand-off staged, 20 threads | Shared | p95 ≤ 50 ms | 10.5 ms (50 stagings) | not measured (WebKit not run) | — | pass |
| S42 | Due time to run queued | Shared | p95 ≤ 2000 ms | 43.0 ms (5 tasks) | not measured (WebKit not run) | — | pass |
| S42 | Timer wakeups, no task enabled | Shared | 0 wakeups | 0 wakeups in 5 s | not measured (WebKit not run) | — | pass |
| S42 | Timer wakeups, a task enabled | Shared | ≤ 2 wakeups (1 per minute) | 1 wakeups in 65 s | not measured (WebKit not run) | — | pass |
| S42 | Task list, 50 tasks and 1000 runs | Shared | p95 ≤ 50 ms | 3.7 ms (30 reads) | not measured (WebKit not run) | — | pass |
| S42 | Boot pass with 50 tasks | Shared | ≤ 20 ms | 0.0 ms | not measured (WebKit not run) | — | pass |
| S41 | Keystroke to echo, loopback, server side | Shared | p95 ≤ 25 ms | 11.5 ms (60 keystrokes) | not measured (WebKit not run) | — | pass |
| S41 | Reattach with 1 MiB kept, first snapshot | Shared | ≤ 300 ms, ≥ 1 MiB | 13.7 ms, 1.0 MiB | not measured (WebKit not run) | — | pass |
| S41 | Flood cpu, server process, loopback | Shared | ≤ 1 core average | 0.13 cores over 0.8 s | not measured (WebKit not run) | — | pass |
| S41 | Flood resident memory growth, one terminal | Shared | ≤ 8 MiB | 8.2 MiB ✗ | not measured (WebKit not run) | — | **FAIL**: Chrome misses the target |
| S41 | Shell answers after the flood | Shared | answers | answered | not measured (WebKit not run) | — | pass |
| S41 | Idle open terminal, server cpu and events | Shared | ≤ 25 ms cpu, 0 events | 0 ms cpu, 0 events in 5 s | not measured (WebKit not run) | — | pass |
| S18 | Terminal chunks, gzip | Shared | ≤ 300 KiB | 92.5 KiB in 8 files | not measured (WebKit not run) | — | pass |
| S18 | The terminal stays out of the first load | Shared | no terminal string in the entry or its preloads | no terminal string in the entry or its preloads | not measured (WebKit not run) | — | pass |
| S43 | Send to 4 chats and group row readable, server | Shared | p95 ≤ 100 ms | 14.0 ms (10 sends) | not measured (WebKit not run) | — | pass |
| S43 | Chats listed per send | Shared | 4 | 4 | not measured (WebKit not run) | — | pass |
| S43 | 4 first prompts queued, no worktree | Shared | p95 ≤ 150 ms | 9.8 ms (10 sends) | not measured (WebKit not run) | — | pass |
| S43 | 4 worktrees in parallel, 10k-file repo | Shared | p95 ≤ 2000 ms | 3190.3 ms (5 sends) ✗ | not measured (WebKit not run) | — | **FAIL**: Chrome misses the target |
| S43 | Upload bytes, 1 image to 4 targets | Shared | 1× the image (≤ 1.01×) | 1.001× sent, 1048576 stored | not measured (WebKit not run) | — | pass |
| S44 | Reply to speakable text, 50 KB Markdown, p50 | Shared | ≤ 5 ms | 2.77 ms (2105 pieces) | not measured (WebKit not run) | — | pass |
| S44 | Tap Read aloud to the first spoken word p95, page side with a fake voice | Shared | ≤ 400 ms | 6.3 ms (10 samples) | not measured (WebKit not run) | — | pass |
| S44 | Voice calls or listeners alive while nothing is read | Shared | 0 | 0 | not measured (WebKit not run) | — | pass |
| S44 | No code, table, link address or markup is spoken | Engine-specific (one-time WebKit check) | clean | clean | not measured (WebKit not run) | — | pass |
| S44 | Skipped code and tables are announced | Engine-specific (one-time WebKit check) | announced | announced | not measured (WebKit not run) | — | pass |
| S44 | Escape stops the voice | Engine-specific (one-time WebKit check) | stopped | stopped | not measured (WebKit not run) | — | pass |
| S44 | Every piece of a reply is spoken in order, then it ends | Engine-specific (one-time WebKit check) | ended | ended | not measured (WebKit not run) | — | pass |
| S18 | Voice chunks, gzip | Shared | ≤ 20 KiB | 13.2 KiB in 7 files | not measured (WebKit not run) | — | pass |
| S44 | Voice code stays out of the first load | Engine-specific (one-time WebKit check) | no voice string in the entry or its preloads | no voice string in the entry or its preloads | not measured (WebKit not run) | — | pass |
| S44 | Voice mode: edit window end to message posted, p95 | Shared | ≤ 300 ms | 9.0 ms (3 samples) | not measured (WebKit not run) | — | pass |
| S44 | Voice mode: reply finished to first spoken word, p95 | Shared | ≤ 400 ms | 3.0 ms (3 samples) | not measured (WebKit not run) | — | pass |
| S44 | Voice mode off: mic starts, speech calls and listeners | Shared | 0 | 0 | not measured (WebKit not run) | — | pass |
| S44 | A spoken turn is sent, read aloud, then the mic opens again | Engine-specific (one-time WebKit check) | looped | looped | not measured (WebKit not run) | — | pass |
| S44 | Words that keep coming are not sent | Engine-specific (one-time WebKit check) | held | held | not measured (WebKit not run) | — | pass |
| S44 | Escape ends voice mode and closes the mic | Engine-specific (one-time WebKit check) | closed | closed | not measured (WebKit not run) | — | pass |
| S44 | Hiding the page closes the mic and ends voice mode | Engine-specific (one-time WebKit check) | closed | closed | not measured (WebKit not run) | — | pass |
| S45 | Agents page, cold: four CLIs probed | Shared | p95 ≤ 2000 ms | 197.7 ms (5 opens) | not measured (WebKit not run) | — | pass |
| S45 | Agents page, cached | Shared | p95 ≤ 100 ms | 2.1 ms (20 reads) | not measured (WebKit not run) | — | pass |
| S45 | CLI calls by cached opens | Shared | 0 CLI calls | 0 CLI calls in 20 reads | not measured (WebKit not run) | — | pass |
| S45 | CLI calls while idle | Shared | 0 CLI calls | 0 CLI calls in 4 s | not measured (WebKit not run) | — | pass |
| S45 | Update output behind the process | Shared | p95 ≤ 1200 ms | 957.0 ms (12 lines) | not measured (WebKit not run) | — | pass |
| S40 | Pane open to first upstream byte: ticket and redirect | Shared | p95 ≤ 250 ms | 6.1 ms (40 sign-ins) | not measured (WebKit not run) | — | pass |
| S40 | Pane open with a fresh scan | Shared | p95 ≤ 400 ms | 23.7 ms (8 opens) | not measured (WebKit not run) | — | pass |
| S40 | Gateway overhead per request | Shared | p95 ≤ +5 ms | +0.2 ms (150 samples) | not measured (WebKit not run) | — | pass |
| S40 | 200 small assets, load time through the gateway | Shared | median round ≤ +10% | 17.8% (44.9 ms direct, 56.0 ms through, 9 rounds) ✗ | not measured (WebKit not run) | — | **FAIL**: Chrome misses the target |
| S40 | HMR message through the tunnel | Shared | p95 ≤ +5 ms | +0.1 ms (60 samples) | not measured (WebKit not run) | — | pass |
| S40 | One scan with 200 extra processes, wall time | Shared | p95 ≤ 150 ms | 16.6 ms (6 scans) | not measured (WebKit not run) | — | pass |
| S40 | One scan, cpu (server plus netstat) | Shared | ≤ 30 ms | 5 ms (2 server, 3 tools) | not measured (WebKit not run) | — | pass |
| S40 | No pane open: one listening socket, no child process, idle cpu | Shared | 1 socket, 0 children, ≤ 25 ms cpu | 2 sockets, 0 children, 0 ms in 3 s ✗ | not measured (WebKit not run) | — | **FAIL**: Chrome misses the target |
| S40 | Gateway memory, ten slots with idle connections | Shared | ≤ 4 MiB + 64 KiB per connection | 2.5 MiB for 100 connections (limit 10.3 MiB) | not measured (WebKit not run) | — | pass |
| S46 | list_chats, 500 chats | Shared | p95 ≤ 20 ms | 2.3 ms (40 calls) | not measured (WebKit not run) | — | pass |
| S46 | list_chats rows returned | Shared | 100 (the cap) | 100 | not measured (WebKit not run) | — | pass |
| S46 | create_chat, no worktree | Shared | p95 ≤ 150 ms | 5.9 ms (36 calls) | not measured (WebKit not run) | — | pass |
| S46 | Server cpu while a call waits on a child | Shared | ≤ 50 ms in 10 s (no polling) | 0 ms in 10 s | not measured (WebKit not run) | — | pass |
| S55 | Preview of a 1,000-turn chat (server) | Shared | p95 ≤ 500 ms | 60.8 ms (10 samples) | not measured (WebKit not run) | — | pass |
| S55 | Full export of a 10,000-block chat, text only (server) | Shared | p95 ≤ 1500 ms | 322.3 ms (3 samples) | not measured (WebKit not run) | — | pass |
| S55 | Export size against the stored text, 10,000 blocks | Shared | ≤ 1.05x | 1.020x (16.4 MiB of 16.1 MiB) | not measured (WebKit not run) | — | pass |
| S55 | Redaction of 1 MiB of text | Shared | ≤ 50 ms | 19.5 ms | not measured (WebKit not run) | — | pass |
| S55 | Share dialog chunk, gzip | Shared | ≤ 20 KiB | 4.5 KiB | not measured (WebKit not run) | — | pass |
| S55 | Share dialog code in the first load | Shared | none (0 cost when unused) | none | not measured (WebKit not run) | — | pass |
| S50 | Brief of a 1,000-turn chat (server) | Shared | p95 ≤ 150 ms | 60.0 ms (10 samples) | not measured (WebKit not run) | — | pass |
| S50 | Pick an agent to the chip with the brief size (server) | Shared | p95 ≤ 200 ms | 64.7 ms (10 samples) | not measured (WebKit not run) | — | pass |
| S50 | Extra time before the first prompt, against a plain send | Shared | ≤ 150 ms | 114.8 ms | not measured (WebKit not run) | — | pass |
| S50 | Brief size against the budget | Shared | ≤ 16,000 tokens | 15,852 tokens, 63,408 bytes | not measured (WebKit not run) | — | pass |
| S50 | The agent is sent exactly the text the chip showed | Shared | equal | equal | not measured (WebKit not run) | — | pass |
| S52 | Account list read, 6 accounts, probes cached | Shared | p95 ≤ 50 ms | 2.0 ms (40 reads) | not measured (WebKit not run) | — | pass |
| S52 | Account list refresh, 6 accounts probed | Shared | p95 ≤ 3000 ms | 198.3 ms (4 refreshes) | not measured (WebKit not run) | — | pass |
| S52 | CLI calls by cached account reads | Shared | 0 CLI calls | 0 CLI calls in 40 reads | not measured (WebKit not run) | — | pass |
| S52 | CLI calls while idle | Shared | 0 CLI calls | 0 CLI calls in 4 s | not measured (WebKit not run) | — | pass |
| S51 | Dry run, hub to two peers on loopback (server) | Shared | p95 ≤ 1000 ms | 4.1 ms (10 samples) | not measured (WebKit not run) | — | pass |
| S51 | Move a 1,000-turn chat with 20 MiB of attachments, peer to peer through the hub | Shared | ≤ 10 s | 419.8 ms | not measured (WebKit not run) | — | pass |
| S51 | Hub RSS growth while it relays the move | Shared | ≤ 32 MiB | 9.3 MiB (25.7 MiB at most) | not measured (WebKit not run) | — | pass |
| S51 | Source after a target killed mid copy: journal head and lock | Shared | head unchanged, unlocked | head 2052 to 2052, unlocked | not measured (WebKit not run) | — | pass |
| S53 | Turn start to first reply text, ACP stub over the fake adapter (p50) | Shared | +≤ 30 ms | +17.8 ms (25 runs each) | not measured (WebKit not run) | — | pass |
| S53 | Server memory per live ACP chat, agent excluded | Shared | ≤ 2 MiB | 0.07 MiB (8 chats) | not measured (WebKit not run) | — | pass |

## Other numbers

| Scenario | What | Chrome | WebKit |
| --- | --- | --- | --- |
| S15 | Codex, a project with none of 5000 rollouts (reads every head) | 86.9 ms worst | — |
| S15 | Fixture: Claude in the project folder, 1 in 10 Codex rollouts | seeded in 777 ms; files sit in the page cache | — |
| S16 | Counter changes painted for 50 snapshots | 50 | — |
| S11 | Blocks loaded in the typing chat | 2100 | — |
| S11 | Keystroke → paint raw p50 / p95 (vsync wait included) | 15.4 ms / 17.3 ms | — |
| S11 | ArrowUp recall raw p50 / p95 | 13.1 ms / 14.0 ms | — |
| S12 | Repo files / listing bytes | 100000 / 650 KiB | — |
| S12 | `@` warm p50 / p95 | 12.7 ms / 14.0 ms | — |
| S12 | `@` cold runs | 280.9 ms, 228.6 ms, 232.1 ms | — |
| S9 | Steer accept p50 / p95 | 2.1 ms / 2.6 ms | — |
| S9 | Steer click → row painted raw p50 / p95 (vsync wait included) | 33.9 ms / 34.8 ms | — |
| S9 | Second page: POST sent → row painted p50 / p95 | 16.3 ms / 16.6 ms | — |
| S10a | PNG size | 3.39 MiB | — |
| S10a | PNG thumbnail painted p50 / p95 | 23.7 ms / 31.3 ms | — |
| S10a | PNG upload ready p50 / p95 | 40.6 ms / 47.6 ms | — |
| S10b | 12 MP JPEG size / thumbnail runs | 4.81 MiB / 50.9 ms, 40.7 ms, 56.5 ms | — |
| S10b | Real gate: 12 MP HEIC → JPEG on iPhone Safari | not measured: Chromium cannot decode HEIC; needs an iPhone Safari run | — |
| S10c | Web upload runs | 37.4 ms, 44.6 ms, 41.5 ms, 40.5 ms, 49.7 ms | — |
| S10c | Server rate from node, 10 MiB create + 4 MiB PUTs | 28.4 ms / 31.8 ms, 352 MiB/s at p50 | — |
| S10d | Send ack p50 / p95 (3 × 1 MiB images) | 2.2 ms / 7.1 ms | — |
| S10 | 50 MiB upload: RSS before / samples / time | 44.1 MiB / 23 / 87.0 ms | — |
| S17 | Boxes still moving late in a resize |  | — |
| S17 | Parts of the worst task | FunctionCall 1.7 ms, FunctionCall 0.6 ms, Layout 0.6 ms, Paint 0.6 ms | — |
| S17 | Steps, width:pane:chat px | 1400:column:764 1365:column:729 1330:column:694 1295:column:659 1260:column:624 1225:column:589 1190:column:554 1155:column:519 1120:column:484 1085:sheet:769 1050:sheet:734 1015:sheet:967 980:sheet:932 945:sheet:897 910:sheet:862 875:sheet:827 840:sheet:792 805:sheet:757 770:sheet:722 735:sheet:687 700:sheet:652 | — |
| S28 | Label writes per pass (collapsed / expanded) | 20 / 23 | — |
| S23 | Status read p50 | 75.0 ms | — |
| S23 | Refresh p50 | 106.2 ms | — |
| S23 | Progress p50 | 84.2 ms | — |
| S23 | Not measured here | browser paint of the progress row; idle bar hidden (0 calls, 0 timers) via S6 trace | — |
| S19 | Median, 10,000-file repo, 5 files changed | 62.0 ms start, 64.0 ms end | — |
| S19 | Median, 100,000-file repo, 5 files changed | 326.0 ms start, 331.0 ms end | — |
| S19 | Idle cost | none: no watcher and no timer (S6 idle is unchanged) | — |
| S20 | Not measured here | click to fold painted, composer filled, retry click to resend painted, and fork to chat open need a browser run | — |
| S20 | Median, chat only | 7.8 ms rewind, 7.7 ms undo | — |
| S26 | Median, common word / rare word | 2.2 ms / 18.3 ms | — |
| S26 | Common word replies capped at 500 matches | 15 of 16 | — |
| S26 | Replies marked partial (time or byte cap) | 0 | — |
| S26 | Replies marked indexing after the first (should be 0) | 0 | — |
| S26 | Index build, first search until ready | 2457.4 ms for 100,000 files | — |
| S26 | First search answered by the scan fallback while the index built | true | — |
| S26 | Idle cost | no watcher; one 30 s reaper timer only while an index is live | — |
| S22 | The 200 patches the list no longer carries | 309.8 KiB, 27 lines per file | — |
| S22 | Method | client-side fetch time over loopback; reads after the last turn, edits made between turns; first patch is server time, no browser paint | — |
| S33 | First chunk gzip (main @581c2c5: 203.1 KiB) | 245.9 KiB; first load total 264.8 KiB | — |
| S33 | Chunk markdown-parse.worker | 195.9 KiB raw, 63.0 KiB gzip | — |
| S33 | Chunk mermaid.min | 5366.0 KiB raw, 1547.2 KiB gzip | — |
| S33 | Chunk rich-block-chunk | 1.9 KiB raw, 0.7 KiB gzip | — |
| S33 | Chunk rich-copy-button | 0.5 KiB raw, 0.3 KiB gzip | — |
| S33 | Chunk rich-diagram-block | 13.8 KiB raw, 5.6 KiB gzip | — |
| S33 | Chunk rich-diagram-theme | 1.6 KiB raw, 0.7 KiB gzip | — |
| S33 | Chunk rich-footnotes-view | 0.9 KiB raw, 0.4 KiB gzip | — |
| S33 | Chunk rich-image-view | 3.4 KiB raw, 1.4 KiB gzip | — |
| S33 | Chunk rich-math-block | 3.5 KiB raw, 1.6 KiB gzip | — |
| S33 | Chunk rich-math.worker | 204.8 KiB raw, 60.2 KiB gzip | — |
| S33 | Chunk rich-table-tools | 2.4 KiB raw, 1.1 KiB gzip | — |
| S33 | First diagram, cold (script, frame, engine start) | 186 ms | — |
| S33 | Why diagrams failed | none failed | — |
| S33 | Warm draws p50 / p95 | 172.5 ms / 380.8 ms | — |
| S33 | First 200 formulas, cold (chunk and worker start) | 355 ms | — |
| S33 | Local image painted, 2 MiB PNG | not measured: the server has no image read yet (file browser lane) | — |
| S33 | Method | the fake agent echoes each prompt, so replies are known text; diagrams draw one at a time in a hidden sandboxed iframe on the page's thread; images use .invalid hosts aborted at the network | — |
| S31 | Expand p50 / p95 | 2.6 ms / 4.6 ms | — |
| S31 | Filter keystroke p50 / p95 | 4.1 ms / 6.0 ms | — |
| S31 | Text click p50 / p95 | 74.1 ms / 81.8 ms | — |
| S31 | PNG click p50 / p95 | 66.2 ms / 68.8 ms | — |
| S31 | Rows mounted with the full list (virtualised) | 34 | — |
| S31 | Method | expand and filter: input to the painted frame, from the first frame (no vsync wait); text and image: input to the painted frame, vsync included. Files are served over loopback, not a LAN. Each text and image sample opens a different file, so the client cache never answers. On WebKit the heap gate reads WebContent footprint | — |
| S32 | Edit open p50 / p95 | 33.4 ms / 33.7 ms | — |
| S32 | Keypress 1 MiB p50 / p95 | 11.0 ms / 13.6 ms | — |
| S32 | Keypress 50 KiB p50 / p95 | 3.7 ms / 6.0 ms | — |
| S32 | Save request p50 / p95 | 1.2 ms / 1.4 ms | — |
| S32 | Editor code after the first Edit | 17.1 KiB | — |
| S32 | Method | keypress: keydown to the painted frame, vsync included; the save request is the browser's own request-to-response time over loopback, not a LAN. The crash loop kills a child process that saves in a tight loop, 1000 times, and checks the file is whole each time. iPhone WebKit typing was not measured | — |
| S27 | Press → Listening raw p50 / p95 (vsync wait included) | 16.8 ms / 37.3 ms | — |
| S27 | Release → words raw p50 / p95 | 13.5 ms / 28.3 ms | — |
| S27 | Method | a fake shell answers at once, so only the page is timed. Press → Listening on a Mac (≤ 300 ms), release → text (≤ 800 ms), the mic permission prompt and on-device recognition are a manual run on the bundled app | — |
| S29 | Detail read, warm, server side p95 | 13.2 ms | — |
| S29 | Not measured here | detail painted after click and the 300-file list render (browser); both need a PR-aware browser scenario | — |
| S29 | Open-pane gh calls | the 10-minute trace does not run in --quick | — |
| S30 | Writes per post | 20 gh write calls for 20 posts | — |
| S30 | Not measured here | click Post to the comment drawn (browser) and timers with no pane open; the fake gh's thread file is static, so shown means the next detail read answered | — |
| S30 | Write call alone p95 | 684 ms | — |
| S30 | Post to shown p95 | 1026 ms | — |
| S42 | Slowest due-to-queued | 43.0 ms | — |
| S42 | List paint (100 ms target) | not measured: this group runs no browser | — |
| S41 | Not measured here | keystroke to paint, reattach first paint and frame gaps in a browser, and the tailnet legs; echo is POST start to the SSE event over loopback | — |
| S41 | Echo p50 / p95 | 10.3 / 11.5 ms | — |
| S41 | Flood | 20 MB in 0.8 s, longest wait between events 13 ms | — |
| S41 | Cpu clock | ps cputime (centiseconds on macOS) or /proc ticks; other builds were not detected | — |
| S43 | Slowest 4-worktree send | 3190.3 ms | — |
| S43 | Sidebar paint (300 ms) and compare paint (200 ms) | not measured: this group runs no browser | — |
| S44 | Reply to speakable text raw p50 / p95 | 2.77 / 3.20 ms | — |
| S44 | Tap to first word raw p50 / p95 | 0.5 ms / 6.3 ms | — |
| S44 | Method | a fake shell voice answers at once, so only the page is timed. Turn end to first word with the macOS voice (≤ 400 ms) and the real speaker are a manual run on the bundled app | — |
| S44 | Voice mode edit window end to posted, p50 / p95 | 7.0 ms / 9.0 ms | — |
| S44 | Voice mode reply finished to first word, p50 / p95 | 0.2 ms / 3.0 ms | — |
| S44 | Voice mode method | a fake shell recognizer and voice answer at once, so only the page is timed. Speech end to sent with the macOS recognizer and the real speaker are a manual run on the bundled app | — |
| S45 | CLI calls per forced open | 12 (version and sign-in of four agents, pi checks five providers) | — |
| S45 | Cold open p50 / max | 191.7 ms / 197.7 ms | — |
| S45 | Update lag includes the page's 1 s poll | max 957.0 ms; within 1200 ms | — |
| S45 | Page paint | not measured: this group runs no browser | — |
| S40 | Method | loopback, a Node dev server marked for the chat; sign-in is ticket, enter redirect and first byte; the tunnel echoes raw bytes after the 101 with no frame parsing | — |
| S40 | Sign-in p50 / p95 | 4.7 ms / 6.1 ms | — |
| S40 | Not measured here | a browser rendering the frame, Vite HMR end to end, the tailnet legs, Linux /proc scans, and the netstat cpu counted only on macOS (timed by re-running the same command) | — |
| S46 | Per-turn setup (2 ms) and feature-off spawn bytes | cargo tests: minting a token, the config file, spawn args and env | — |
| S46 | Method | fake agent leaves its token in a file; calls go to the real release server over loopback | — |
| S55 | Median, preview and export | 56.6 ms preview, 316.3 ms export | — |
| S55 | Page builder chunk, gzip | 40.8 KiB, loaded on the first HTML preview (it holds the Markdown parser) | — |
| S55 | Not measured here | the page's HTML build is covered by node tests, not timed here | — |
| S55 | Size bound | the spec's 5 MiB assumed a lighter chat; the seed's 1.5 to 4 KB replies make the text itself larger, so overhead is gated instead | — |
| S50 | Median, build and pick to chip | 55.4 ms build, 59.6 ms pick to chip | — |
| S50 | Not measured here | switch back sends only missed turns: covered by server tests that read the fake agent's request, since one fake agent serves this run | — |
| S52 | CLI calls per refresh | 14 (version is not asked; sign-in once per account, pi checks five providers) | — |
| S52 | Refresh p50 / max | 196.0 ms / 198.3 ms | — |
| S52 | Spawn overhead of an account | one env var and one indexed row read per turn; its p95 is gated in-process by the server test an_accounts_folder_lookup_at_claim_costs_under_a_millisecond | — |
| S52 | Page paint | not measured: this group runs no browser | — |
| S51 | Median dry run | 3.5 ms | — |
| S51 | Hub RSS before and at most | 16.3 MiB and 25.7 MiB | — |
| S51 | Not measured here | tailnet throughput and a git remote over the network: this run uses loopback and no repository | — |
| S53 | First reply text, p50 and p95 | fake 14.9 / 19.5 ms, ACP 32.7 / 35.1 ms | — |
| S53 | Per update mapping and idle | cargo: 10,000 chunks p95 under 50 µs (acp_update tests); no acp-agents.json means no acp harness and no process (acp-startup tests) | — |
| S53 | Method | a compiled stub (examples/acp-stub) speaks ACP over stdio to the real release server | — |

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
- **Input group (S9, S10):** Chromium only, a fresh `markhor serve --harness fake` per scenario (the server allows 120 POSTs a minute). Live turns are fake turns sent with `[fake:hang]`; the fake agent takes steers at once.
- **Steer accept (S9):** `performance.now()` in node around one steer POST (fresh `command_id`, `expected_run_id` from the blocks page) until its 201 body is read; 30 steers on one live turn.
- **Steer click → row (S9):** a capture `click` listener on the steer button notes the dispatch time; a `MutationObserver` waits for a `[data-testid=steer-row]` with that sample's unique text, then `requestAnimationFrame` plus a `MessageChannel` turn marks the paint. Frame-aligned = (row in DOM − dispatch) + (paint − that frame's start), as S11. Raw runs from `event.timeStamp`. The sender row comes from the server's `command.accepted` event, so this includes the POST and the SSE hop.
- **Second page (S9):** a second client on the same chat arms the same row watcher; node sends the steer POST; time = row painted (`performance.timeOrigin + now()` in the page) − POST acknowledged (the same clock in node). It includes the SSE hop, so it is stricter than the spec's “after server event”.
- **Server RSS:** `ps -o rss=` on the `markhor` process: once after the 20th steer; during two 25 MiB uploads sent at once from node, every 10 ms and after each 4 MiB chunk (the other upload is mid-chunk then).
- **Tile (S10a), proxy thumbnail (S10b), web upload (S10c):** the file is built in the page (random pixels drawn up to size, or random bytes), set on `[data-testid=attachment-input]` with a `DataTransfer`, then a bubbling `change` event is dispatched; the time starts just before that dispatch. A `MutationObserver` stamps the paint (`requestAnimationFrame` + `MessageChannel`) of the first tile, of its `<img>` thumbnail and of `data-state=ready`. Long tasks come from the page's `PerformanceObserver('longtask')`, counted from the dispatch to the thumbnail paint. The tile is removed before the next run. The web client reaches the server through the bench's loopback proxy.
- **S10b is a proxy:** Chromium cannot decode HEIC, so a 12 MP JPEG goes through the same image worker instead. The real gate (12 MP HEIC → JPEG on iPhone Safari) is not measured.
- **Send ack (S10d):** three 1 MiB PNG-signed images uploaded from node until each is `ready`, then `performance.now()` around the `queue_next` POST with their ids until the 201 body is read.
- **Checkpoints group (S19):** no browser. A fresh `markhor serve --harness fake` per repo, with the repo under `$HOME` (the server opens only folders there) and one committed project chat. Each turn first changes five files, then sends a message; the times are the server's own `checkpoint captured` log lines (`elapsed_ms`: from the hook to the row being written). The first start snapshot is the cold one; the p95 is over the warm turns after it.
- **Store growth:** 100 turns, each rewriting five files with 20 KiB of fresh bytes; the sum of file sizes under `<data>/checkpoints`, with the disk blocks (`st_blocks`, what `du` shows) as a note.
- **Checkout `.git`:** total bytes and entry count of the checkout's `.git` before the first and after the last turn. Any difference fails the gate.
- **Server RSS:** `ps -o rss=` every 10 ms during the turns, against a sample taken before the first.
- **Project search group (S26):** no browser. A fresh `markhor serve --harness fake`, one committed repo under `$HOME` (12 lines per file, the common word on every line, the rare word in five files) and one project chat. Times are node's wall clock from the GET to the whole body read, so paint time is not included. The first search follows the repo write and server start; the page cache is not purged, so it is not the cold gate. It starts the folder index, which the git scan stands in for until it is ready. The warm gates run after the warm call reports ready.
- **Index:** build time is the first search until the warm call says ready (polled every 50 ms, while the aborts run). Index memory is server RSS after the build minus before the first search. Idle cost is the server's CPU time (`ps -o cputime=`) over 5 quiet seconds with the index live.
- **Aborts:** during the build, a scan already running git (aborted at 350 ms, past the index wait) is stopped; 400 ms later `pgrep -P <server>` must list no git process. Any survivor fails the gate.
- **Server RSS:** `ps -o rss=` every 10 ms during the warm searches, against a sample taken once the index is built.
