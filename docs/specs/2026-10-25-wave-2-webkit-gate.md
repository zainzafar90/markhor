# Wave 2: WebKit speed gate

2026-10-25. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @999cb85.

## Goal
Run the Markhor bench on WebKit (Safari engine: Tauri on Mac, every iPhone browser) next to Chrome, in one report, with
pass/fail gates. A change that is fast in Chrome but slow or broken in WebKit must fail the bench.

## Behaviours
B1 (Must). One command runs the same scenarios (S1 to S8) on Chromium and WebKit against the same seeded server, and
writes one report with a Chrome column, a WebKit column and a ratio column per gate.
Source: Markhor `tools/bench/src/bench-main.ts:139` launches only `chromium`; `bench-main.ts:4` imports only `chromium`.

B2 (Must). Every bench measurement is classified in the report as shared (same code, both engines), engine-specific
(different method per engine) or Chrome-only (marked "n/a on WebKit", never silently skipped). See the table below.
Source: Markhor `tools/bench/src/bench-browser.ts:74` (CDP session) has no WebKit equivalent.

B3 (Must). Functional gates are shared and absolute. S8 (frames off the bottom, shrink frames, overlap, drift) and S5
(reconnect bytes) have the same target on both engines. A WebKit failure here fails the run.
Source: Markhor `tools/bench/src/bench-gates-follow.ts:32-40` (`framesOffBottom === 0`).

B4 (Must). Timing gates have two checks on WebKit: the existing absolute target AND a ratio to Chrome measured in the
same run on the same machine. Either failing fails the gate. Ratios are warn above 1.5x, fail above 2.5x (see budget).

B5 (Must). A WebKit gate that cannot be measured is "not measured" and fails the run unless it is on the allowlist in
this spec. No gate may pass because a metric was missing.
Source: Markhor `bench-browser.ts:33` already throws on a missing CDP metric; keep that rule.

B6 (Must). The report states which WebKit was used: Playwright WebKit build, OS, and "not Safari, not WKWebView".
Source: Markhor `bench-machine.ts:28` records only the Chromium version today.

B7 (Should). A second, slower path runs the same page in the real WKWebView window and in iOS Simulator Safari. It
reports memory and the shared in-page numbers (S1, S6, S7) only. It is manual or nightly, never per commit.
Source: Markhor `docs/perf/head-to-head/webview-host.swift` (WKWebView host), `docs/perf/2026-10-25-head-to-head.md:50-65`
(docs; memory only, "smoothness and input latency were not measured").

B8 (Should). Engine-specific CSS and API behaviour has a one-time WebKit check in the bench (list under Edge cases), so a
regression shows as a failed gate, not as a user report.

B9 (Later). Compare against T3 and Zeron on iPhone. Neither ships a Safari-measured number to compare with.

## Measurements: Chrome today, WebKit equivalent
| Measurement | Chrome today | WebKit equivalent | Class |
|---|---|---|---|
| JS heap (S3, S4) | CDP `HeapProfiler.collectGarbage` + `Performance.getMetrics` `JSHeapUsedSize`, `bench-browser.ts:96-98` | None in Playwright WebKit (no CDP, no `performance.memory`). Use the WebContent process footprint (`ps`/`footprint`), as `measure-webview.sh` does | Engine-specific, different unit |
| Bytes on reconnect (S5) | CDP `Network.dataReceived`, `bench-browser.ts:43-51` | Count bytes in the loopback proxy that already sits in the path, `bench-proxy.ts:14-30` | Shared once moved to the proxy; keep CDP in Chrome as cross-check |
| Offline (S5) | `context.setOffline` plus proxy cut, `bench-browser.ts:101-105`, `bench-proxy.ts:3` | Proxy cut works on any engine. `setOffline` on Playwright WebKit: not verified | Shared via proxy |
| Long tasks (S2) | `PerformanceObserver` `longtask`, `page-probe.ts:31-35` | Safari has no Long Tasks API (from memory, not verified here). Substitute: rAF gap over 50 ms in the S2 window | Engine-specific |
| Scroll FPS (S2) | rAF count over scripted scroll, `page-actions.ts:127-130`, `scenario-scroll.ts:62` | Same code. Headless WebKit rAF may cap at display rate: not verified | Shared |
| Event to paint (S3) | `MutationObserver` + rAF + `MessageChannel`, `page-probe.ts:114-123` | Same code | Shared |
| Cold open (S6) | init-script observer + rAF + `MessageChannel`, `page-first-rows.ts:9-21` | Same code. IndexedDB snapshot write wait (500 ms) may need to be longer | Shared |
| Warm and preloaded switch (S7) | click inside rAF, `page-switch.ts:1-45`; comment assumes "Chrome delivers input at a frame's start", `bench-report.ts:36` | Same code; the frame-start assumption must be checked on WebKit | Shared, assumption to verify |
| Follow / shrink (S8) | `page-paint-sampler.ts:148-159` | Same code | Shared |
| Server RSS (S3) | `ps` on the markhor process | Same | Shared (engine-free) |

## Markhor today
- Bench is Chromium only: `bench-main.ts:4`, `bench-main.ts:139`, `bench-shrink-main.ts:4,32`. Playwright is 1.64.0
  (`tools/bench/package.json`).
- Playwright WebKit is not installed here: `~/Library/Caches/ms-playwright` holds only chromium-1248,
  chromium_headless_shell-1248, ffmpeg-1013. Installing it is a download (not done; needs the user's yes).
- 27 gates, 0 failed on Chrome 156 (docs `docs/perf/2026-10-25-full.md`).
- The only WebKit data is memory in a WKWebView window: 303 MiB idle, peak 660 MiB with 5 streaming chats (docs
  `2026-10-25-head-to-head.md:57-60`). No timing, no smoothness.
- No CI for the bench: no `.github` directory in the repo.
- Missing: any WebKit timing number, a per-engine report, a ratio, a heap substitute.

## Their testing on WebKit
- T3: none for its own UI. Web tests run in headless Chromium only (`t3code/.github/workflows/ci.yml:299-312`). Its
  `playwright-core` (`t3code/apps/server/package.json:62`) drives its preview browser feature, not its own test. No perf
  benchmark in any workflow (rg for "benchmark|perf" in `.github/workflows`: only "transfer measurements",
  `t3code/.github/workflows/ci.yml:559`, which is not a UI timing).
- Zeron: no web UI to test. WebKit appears only as the embedded browser on macOS (`comet/crates/ui/src/browser/macos.rs:20`
  WKWebView). Perf work is native: iOS `comet/apps/ios/ZeronUITests/ScrollPerformanceTests.swift`, Rust profile scripts, `docs/performance-*.md`
  (docs). Nothing compares engines.
- So neither has a WebKit speed gate. Markhor would be first. Their users do hit it:

## Their bugs to avoid
- `pingdotgg/t3code#22350` (open): scrolling up a long thread on iPhone jerks backwards because scroll corrections are
  overwritten during a touch drag and applied twice during momentum. Lesson: S8 "scrolled up, row holds position" must run on
  WebKit, and touch momentum is not covered by scripted `scrollTop`.
- `pingdotgg/t3code#19512` (open): iOS Safari keyboard hides the composer and pushes the header off-screen. Lesson: needs a
  real-Safari check (B7); Playwright WebKit has no on-screen keyboard.
- `pingdotgg/t3code#16549` (open): iPad Safari reconnect-loops although the first snapshot arrives in 250 ms. Lesson: S5 on
  WebKit must assert the connection reaches `connected`, not only bytes.
- `pingdotgg/t3code#14869` (open): Shift+Enter inserts no newline in iPad Safari. Lesson: out of scope for a speed gate;
  note for the composer spec.
- `zeronsh/comet` issues: search failed ("repositories cannot be searched": private or no access). Not checked.

## Edge cases
- Offline: proxy cut must end WebKit's open SSE stream; WebKit may keep it alive like Chrome does. Gate: reconnect
  reaches `connected` within the Chrome time x 2.5.
- Crash/restart, server: S4 reconnect cycles run on WebKit, 100 cycles, no growth beyond the footprint gate.
- Crash/restart, browser: WebKit content-process kill mid-stream; page reloads and S6 cold open (with snapshot) still
  passes. Playwright cannot kill the process; use `kill` on the WebContent pid.
- Phone: Playwright WebKit with an iPhone device profile gives viewport and touch only, not iOS memory limits or the
  keyboard. Real numbers need B7 on a simulator or device. Mid iPhone = the target; none measured today.
- Two devices on one chat: S3 already runs clients A and B; both run on WebKit, one engine per client pair in the first
  version, plus one mixed pair (Chrome A, WebKit B) as a smoke test.
- Large inputs: S2 (2000 blocks) and the 50,000-message seed run unchanged on WebKit.
- Known WebKit differences that touch Markhor (each needs a pass on WebKit, "pass" meaning the S8 gates hold):
  - Scroll anchoring: Safari lacks `overflow-anchor`. Markhor turns it off anyway (`apps/web/src/styles/transcript.css:6`)
    and holds position in code, so S8 "row holds position" is the real test.
  - `content-visibility`: not used in Markhor today (rg found none). If added, WebKit support and scroll-height jumps must
    pass S8 first.
  - ResizeObserver timing: the follow-pin runs on a `ResizeObserver` (`use-transcript-scroll.ts:170`). Delivery order
    versus paint differs by engine; S8 "stays at bottom, 0 frames off" covers it.
  - IndexedDB: snapshots use IDB with a timeout and a null fallback (`sync/snapshot-idb.ts:68-85`). Safari private mode
    or eviction means a missing snapshot; S6 "without snapshot" target must still hold.
  - Workers: markdown parse runs in a module worker (`markdown/use-parsed-markdown.ts:14`, `type: "module"`), 5 s timeout
    and 2 attempts. Module workers need Safari 15+. No OffscreenCanvas use found in `apps/web/src`.
  - `color-mix`, `:has()`, `dvh` are used (`styles/markdown.css:97`, `styles/question-field.css:60`,
    `styles/queued-message.css:11`); all need modern Safari. Minimum supported Safari version is not stated in code: not found.

## Performance budget
Absolute = the existing gate, unchanged. Ratio = WebKit median / Chrome median, same run. Chrome values from
`docs/perf/2026-10-25-full.md`. A gate fails if absolute fails or ratio exceeds the fail line.

| What | WebKit absolute | Ratio warn / fail | How measured |
|---|---|---|---|
| S1 warm switch p95 | <= 100 ms | 1.5x / 2.5x (Chrome 17.8 ms, so fail near 45 ms) | existing S1 |
| S1 first page blocks / KiB | <= 100 / <= 256 KiB | 1.0x (server, must be equal) | existing S1 |
| S2 scroll FPS average | >= 55 | n/a (absolute only) | existing S2 |
| S2 frames over 50 ms in rAF | 0 in steady state | n/a | new: rAF-gap stand-in for long tasks |
| S3 event to paint p95, A and B | <= 50 ms | 1.5x / 2.5x (Chrome 40.8 ms) | existing S3, same method |
| S3 server RSS max | <= 250 MiB | 1.0x (not browser) | existing S3 |
| S3 client footprint (WebContent process) | <= 700 MiB peak with 5 streams | n/a (units differ from JS heap) | new gate: process footprint, from the 660 MiB measured in the WKWebView window |
| S4 footprint growth after 10 cycles | <= +17 MiB x 2 slack (<= +35 MiB) | n/a | new: same footprint method |
| S5 reconnect bytes after 60 s offline | <= 2x missed bytes + 16 KiB | 1.0x, same limit | existing S5, bytes from proxy |
| S6 cold open with / without snapshot | <= 400 / <= 800 ms | 1.5x / 2.5x (Chrome 56.6 / 70.3 ms) | existing S6 |
| S7 warm switch p95 | <= 16 ms | 1.5x / 2.5x (Chrome 8.6 ms, so fail near 21 ms) | existing S7 |
| S7 preloaded switch p95 | <= 50 ms | 1.5x / 2.5x (Chrome 23.4 ms) | existing S7 |
| S8, all 7 gates | same as Chrome | 1.0x (equal) | existing S8 |
| Phone (iPhone Safari), S1/S6/S7 | same absolute as above | n/a | B7, manual, first numbers to record |

Allowlist of "n/a on WebKit" (B5): JS heap (replaced by footprint), CDP bytes (replaced by proxy bytes), long tasks
(replaced by rAF gap). Nothing else.

## Hard constraints
- No new dependency except Playwright's own WebKit browser (same package, 1.64.0). Installing it is a download and
  needs the user's approval first.
- The bench must not change app behaviour or add test hooks to the app for WebKit only; probes stay in the page init
  script (`page-probe.ts`).
- Files stay under 200 lines (`ENGINEERING.md`), so engine-specific code goes in its own file per engine, shared
  scenarios stay engine-free.
- Per-commit run uses Playwright WebKit only. Real Safari and WKWebView runs are separate and never block a merge.
- Seeds, sizes and run counts are identical across engines so ratios mean something.

## Acceptance checklist
- [ ] One command produces a report with Chrome, WebKit and ratio columns (B1, B4).
- [ ] Each measurement carries a Shared / Engine-specific / Chrome-only label in the report (B2).
- [ ] Break S8 on purpose (set `overflow-anchor` handling off); the WebKit run fails (B3).
- [ ] Slow the app by 3x on WebKit only; S7 ratio fails the run (B4).
- [ ] Remove the proxy byte counter; the run fails as "not measured", not pass (B5).
- [ ] Report header names engine build, OS and "not Safari" (B6).
- [ ] WKWebView and iOS Simulator run produce S1/S6/S7 and footprint numbers and are marked non-blocking (B7).
- [ ] Each difference in the Edge cases list has a passing WebKit run recorded (B8).
- [ ] Chrome results are unchanged by the refactor: same 27 gates, same pass (B1).

## Not verified
- Playwright WebKit is not installed; nothing was run on WebKit. Every WebKit target above is a budget, not a
  measurement, except the 303/660 MiB WKWebView memory (docs).
- Whether Playwright WebKit supports `context.setOffline`, runs rAF at 60 Hz headless, delivers clicks at frame start, or
  exposes the WebContent pid.
- Safari lacking the Long Tasks API and `performance.memory` (from memory, not tested here).
- Which Safari version Playwright 1.64.0 WebKit matches, and the minimum Safari Markhor supports.
- Whether Playwright WebKit's timings track real Safari on iPhone. They will not on memory or touch scrolling.
- Comet issues (no access).
