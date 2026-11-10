# Test checklist

These are checks that need a real device, a live agent, a VPS or a bench run. Run them before a release and remove a line once it passes (git keeps history).

## Real iPhone

- 2026-11-09 · P3 · **Phone images**: Not tried by hand on a device or simulator: image thumbnails and viewer, and Edit with files.
- 2026-11-09 · P3 · **iOS shell**: Not seen on screen: the first suggestion chip no longer cut to "Yes, ...", and the Stop dialog closing when the run ends.
- 2026-11-08 · P2 · **Phone wave 2**: Not tried in the app: the picker shrinking an oversize photo, a refused send with its reason, Edit and Discard, the unsaved model note, recovery evidence and the cancel note rows.
- 2026-11-02 · P3 · **Android several servers**: Not built on the iPhone: a filter by server, renaming a server, going through the hub.
- 2026-11-02 · P3 · **Android several servers**: Merge, launch and background budgets are not measured on the phone.
- 2026-11-01 · P2 · **iPhone new chat**: The iPhone model and branch pick was never tried against a real server.
- 2026-11-01 · P3 · **Comments**: Phones got regenerated colour tokens from the web palette, not checked on a device.
- 2026-10-31 · P2 · **Phone reconnect**: Whether a Tailscale drop changes the path iOS reports is unproven.
- 2026-10-31 · P3 · **First real iPhone run**: The New chat sheet has no offline project list.
- 2026-10-31 · P3 · **Phone core**: The Set aside button and Deck note were built on both apps but never seen on screen.
- 2026-10-31 · P3 · **Clean UI pass**: Touch reveal on attachment-only messages needs a real phone.
- 2026-10-30 · P2 · **Native mobile phase 3**: Nothing ran on a device: no real BGTaskScheduler, WorkManager, process kill or notification channel (also Android).
- 2026-10-29 · P2 · **Native mobile phase 2**: Nothing ran on a real phone: S15 not run (simulator 600-turn scroll p50 16.7 ms, p95 27 ms, about 4% of frames over 32 ms).
- 2026-10-29 · P2 · **Native mobile phase 2**: T1 (drop the Tauri mobile shells) waits for S15.
- 2026-10-29 · P2 · **Native mobile phase 2**: Not exercised in either app: Queue/Steer from its menu, applying settings from the sheet, attach upload, the "new" pill, a real on-screen keyboard (also Android emulator).
- 2026-10-29 · P2 · **Native mobile phase 1**: Nothing run on a real phone: S15 speed gates, haptics, keyboard, Keychain and Keystore, QR scan, live pairing against a real server (also Android).
- 2026-10-29 · P2 · **iOS app shell**: Nothing verified on a device: simulator taps, packaged plist, real Keychain.
- 2026-10-29 · P2 · **Debt batches A to C**: Retire mobile-only batch items after S15/T1; retain desktop Tauri debt.
- 2026-10-26 · P3 · **Sharing export**: Web Share API with files was not tried in iOS Safari or the desktop WKWebView.
- 2026-10-26 · P3 · **Onboarding**: 60 fps on a real phone and the 500 ms fade on repeated Back were not judged by hand.
- 2026-10-26 · P3 · **Shortcut editor**: Browser key lists and the WKWebView pass-through of Cmd+W, Cmd+N, Cmd+1 to 9 are unverified.
- 2026-10-26 · P3 · **Preview bench S40**: iOS Safari SameSite=Strict cookies in an iframe on another port, Next.js, Rails and Django behind the Host rewrite, and the desktop pop-out window are manual runs not done.
- 2026-10-26 · P2 · **Voice mode**: Nothing ran with a real mic or speaker (macOS recognizer, real voice, silent switch, Media Session, a phone call, iOS screen lock).
- 2026-10-26 · P2 · **Voice mode**: The headset button is not wired, since Media Session handlers fire only while media plays.
- 2026-10-26 · P2 · **Voice mode**: A browser recognizer that ends silently is reopened up to 30 times in one listen; iOS Safari and Chrome continuous mode were not tried.
- 2026-10-26 · P3 · **Terminal bench S41**: iOS Safari and WKWebView renderer behaviour, and iOS keyboard (Ctrl combos, autocorrect), were not run.
- 2026-10-26 · P2 · **File editor**: iPhone WebKit typing and selection handles, and files over 200 KiB read-only on phones, were not built or measured.
- 2026-10-26 · P3 · **File browser**: S31 was measured under load, over loopback, not on an iPhone.
- 2026-10-26 · P3 · **Rich replies**: Pinch zoom and the sandboxed frame were driven in Playwright only, not on a real iPhone.
- 2026-10-26 · P2 · **Dictation**: WKWebView exposure of the browser speech API is untried.
- 2026-10-26 · P2 · **Dictation**: Mixed typing and dictation on iOS must not duplicate the last word: untested.
- 2026-10-26 · P2 · **Checkpoints**: Not live-checked: huge real repos, split index. Sparse checkout is tested on synthetic sparse repos only.
- 2026-10-26 · P3 · **Reply comments**: A real iPhone long-press is untried.
- 2026-10-25 · P2 · **Layout parity**: Needs a device check (not run): iPhone keyboard (`visualViewport` sizing, scroll reset), safe-area insets on a notched device, the composer budget, overlay heights, drawer bottom padding.
- 2026-10-25 · P2 · **Phone push**: Unverified: Apple accepting the VAPID `sub` (`mailto:push@example.com`), the iOS Home Screen install and permission flow, a tap opening the chat on iOS.
- 2026-10-25 · P3 · **Run notifications**: Run notifications use `new Notification` (`apps/web/src/notifications/run-notifier.ts`) and were not checked with a real permission prompt.
- 2026-10-31 · P2 · **Phone reconnect**: Reconnect on network change is tested only in core tests, a simulator launch and an Android compile. No real phone, no Airplane Mode or Tailscale toggle, no Android run.
- 2026-10-31 · P3 · **First real iPhone run**: Not yet run on the phone: the Deck note, new chat failure, tool row masking.
- 2026-10-31 · P2 · **Ship pass**: The phone keyboard fix needs a real iPhone. Long-press and touch retests were emulated. VoiceOver is unchecked.
- 2026-10-30 · P3 · **iOS simulator first use**: Not tried: permission approval, attachments, Queue, a project chat, chat moves, sending from the desktop.

## Real Android

- 2026-11-09 · P3 · **Phone images**: Not tried by hand on a device or emulator: image thumbnails and viewer, Edit with files, the New chat layout with model and branch menus, and ACP agents in New chat.
- 2026-11-08 · P2 · **Phone wave 2**: Not tried in the app: the picker shrinking an oversize photo, a refused send with its reason, Edit and Discard, the unsaved model note, recovery evidence and the cancel note rows.
- 2026-11-02 · P3 · **Android several servers**: No emulator run of a real pairing, a 401 on one server, or a notification tap.
- 2026-10-29 · P2 · **Native mobile phase 2**: Android X8 cover only works on API 33 and up.
- 2026-10-29 · P2 · **Android shell (Tauri 2)**: Not verified: a real Keystore key invalidation (only a corrupt record was simulated), haptics and external links in the system browser, whether a redirect to `http://tauri.localhost` always serves bundled content on a device, a physical device and the release APK at runtime.
- 2026-10-29 · P2 · **Android shell (Tauri 2)**: The pair page in dark mode and on iOS 16 is not verified.
- 2026-10-29 · P3 · **Android shell (Tauri 2)**: Status and navigation bars show a faint window tint and keyboard avoidance is unchecked.
- 2026-11-02 · P2 · **Phone several servers**: A busy vault on a lone secondary Android slot can still cancel Android's checks.

## Real Mac

- 2026-11-09 · P3 · **Desktop editor bridge**: Not run on a Mac: Open in editor from the transcript, search and files, and Cmd+W repeat closing one window.
- 2026-10-31 · P3 · **Mac over Tailscale HTTPS**: A real chat move between machines was not run (needs two machines).
- 2026-10-31 · P2 · **Ship pass**: The real Mac app window is still unseen.
- 2026-10-31 · P2 · **Apple design pass**: Real Mac title bar unseen.
- 2026-10-27 · P3 · **Move a chat**: Not verified: patch apply across git versions on macOS and Linux, tailnet throughput, the UI in a browser, any live agent (needs two machines).
- 2026-10-26 · P3 · **Onboarding**: The desktop connect flow with setup inside was not run.
- 2026-10-26 · P2 · **Read aloud**: The macOS voice ignores the dictation language, `say` uses the system voice.
- 2026-10-26 · P2 · **Read aloud**: The speaker, real `localService` voices, WKWebView `speechSynthesis` and turn-end to first word on the Mac are a manual run not done.
- 2026-10-26 · P3 · **File editor**: A case-only difference between the opened name and the real name on macOS opens the file read-only as a link.
- 2026-10-26 · P2 · **Open in editor**: Tauri custom-scheme open is unverified.
- 2026-10-26 · P2 · **Read aloud**: Keep SIGSTOP provisionally; check buffered playback and resume on real speakers.
- 2026-10-25 · P2 · **Tauri shell**: Notifications unverified, macOS refused them for the unsigned build.
- 2026-10-25 · P2 · **Tauri shell**: Real sleep, Dock Quit and a shortcut taken by another app are untested.
- 2026-10-25 · P2 · **Mac install**: launchd may not stop an agent that detaches from Markhor's process group (systemd's `KillMode=control-group` covers it on the VPS).
- 2026-10-25 · P2 · **Mac install**: Start at login and wake after sleep are untested.
- 2026-10-26 · P2 · **Dictation**: Nothing ran with a real mic or audio: macOS permission prompts, on-device recognition, press to Listening (300 ms) and release to text (800 ms) are the manual S27 half. The window hooks were not run in a live app. Developer ID signing was not tried (the ad-hoc bundle showed the microphone entitlement). The bundled app was not built, so the `Info.plist` merge is unverified. macOS Dictation in Chrome, Safari and the app, and the iPhone and Android keyboard mic, were not tried on a device or with Fn Fn.

## Live agent

- 2026-11-08 · P2 · **OpenCode resume**: A resumed OpenCode run can pass on an orphan `ToolResult` from the earlier run; how the server handles it was not checked.
- 2026-11-08 · P3 · **Agent MCP server**: The Codex MCP config and `MARKHOR_ORIGIN` passed through thread config are unverified on a real Codex.
- 2026-11-07 · P2 · **Details panel**: Codex sign-in was never run against a real OAuth flow, only schema and the fake adapter.
- 2026-10-31 · P3 · **Picker model lists**: Switching a chat to a Pi or ACP picker model was not run live.
- 2026-10-31 · P2 · **Antigravity**: The first real install must confirm the archive layout, `oauth-personal` and the browser opening.
- 2026-10-31 · P2 · **Cursor adapter**: A live proof (target outside the system temp folder, without `--force`) is needed before reference folders can be offered for Cursor.
- 2026-10-31 · P2 · **Cursor adapter**: Unverified live: `--model auto`, plan mode on a never-trusted folder, `--resume` with an account folder, stdin prompt delivery on a newer CLI, which rests on the 2025.09.12 source.
- 2026-10-31 · P2 · **Cursor adapter**: Cursor runs full-access only; live-check plan mode before calling it read-only.
- 2026-10-29 · P2 · **Native mobile phase 2**: Real chat paths ran only against the fake adapter, never a live agent.
- 2026-10-28 · P2 · **OpenCode models without a server**: Only a fake `opencode` script was tested.
- 2026-10-27 · P2 · **Accounts**: Not verified live: that `claude auth status --json`, `codex login status` and `pi auth check` honour the folder variable, and Claude's per-folder Keychain name.
- 2026-10-27 · P3 · **Continue in another agent**: Unverified live: how each CLI treats a 16k-token first message, whether Claude and Codex resume cleanly after another agent changed files, `thread/inject_items` on codex-cli 0.164.0.
- 2026-10-26 · P2 · **ACP agents**: A server crash mid-turn settles as unknown with Send again.
- 2026-10-26 · P3 · **ACP agents**: Never run against a real agent: Gemini's flag (`--acp`, from the ACP registry) is unverified, protocol version and usage and model reporting are unverified.
- 2026-10-26 · P2 · **Agent MCP server**: The Codex `tool_timeout_sec=1900` key follows Codex's config reference and is unverified on a real Codex.
- 2026-10-26 · P2 · **Agent MCP server**: Nothing ran live: Claude's `--mcp-config` http entry and `--allowedTools` come from help text.
- 2026-10-26 · P2 · **Agent MCP server**: Codex gets no per-tool approval keys, so its read tools follow Codex's own prompts.
- 2026-10-26 · P2 · **Agent CLI management**: `codex update` for npm, Homebrew and pnpm installs was never verified.
- 2026-10-26 · P2 · **Agent CLI management**: No real `claude`, `codex`, `opencode` or `pi` status command was run; the parsers follow help text.
- 2026-10-26 · P2 · **Chat group (multi-model send)**: RAM of 4 parallel agents, Codex and OpenCode quirks with a fresh worktree, and live agents were not run.
- 2026-10-26 · P3 · **Retry and edit**: Nothing ran against a live agent.
- 2026-10-26 · P2 · **Rewind and fork**: No live agent ran, it was not verified in a browser, and a fresh session on a first-turn rewind (including pi) is not covered.
- 2026-10-26 · P3 · **Reply comments**: Agents honouring "reference, not instructions" is unverified live.
- 2026-10-25 · P3 · **Live agent checks**: From the 2026-10-25 live run.
- 2026-10-25 · P2 · **Agent hardening**: A pi run ending without `agent_settled` after compaction or retry, and `pendingMessageCount` idle, need a live check.
- 2026-10-25 · P2 · **Agent hardening**: Not verified against live agents: Claude root and `IS_SANDBOX=1` exits, `.oauth_refresh.lock` on 2.1.x, plan tools in wake turns, init with slow MCP; Codex `error.willRetry` (the other Codex items passed live on 2026-11-11; a turn interrupted right after a steer reads back with no items, so it shows as not sent); OpenCode `GET /api/session/active` shape while busy, heartbeat cadence, child `interrupt`, 5xx after a stored prompt, 10 min idle stop, `session.retry.scheduled` shapes; pi extension-started run order while parked, id-less prompt refusal, `get_session_stats.sessionId` after a session switch, `compaction` entry type, `auto_retry_start` fields.
- 2026-10-25 · P3 · **Attachments**: Not verified live: Claude image blocks, Codex `image` data URLs and `clientId` echo, OpenCode `DELETE /inbox/{id}` and `files` reaching the model, pi id-less steer replies, 12 MP HEIC on iPhone Safari.
- 2026-10-25 · P3 · **Session import and to-do panel**: Not verified live: Claude `ai-title` and `custom-title` records, Codex rollout fields, OpenCode `todowrite` statuses, Claude sub-agent `Task*` frames, Codex `turn/plan/updated` shape.
- 2026-10-25 · P3 · **Composer power**: Not verified live: Claude's `initialize` reply shape, pi `get_commands` on a real install.
- 2026-10-25 · P2 · **Warm chats**: Not verified live: Claude `command_lifecycle`, `set_model`, `apply_flag_settings`; Codex per-turn `turnId` on every notification.
- 2026-10-25 · P2 · **Usage and limits**: The Markhor usage routes were not run against real agents.
- 2026-10-25 · P2 · **Usage and limits**: Whether Codex `cacheWriteInputTokens` sits inside `inputTokens` is unverified live.
- 2026-10-25 · P3 · **Usage**: Sub-agent usage: Codex child threads and OpenCode child sessions are not counted (marked `children_unknown`), and the child usage format is unverified without real agents.
- 2026-10-25 · P2 · **Session import and to-do panel**: Validate a real task-file/list-identity fixture before adopting an import-time read; never request TaskList from the agent.
- 2026-10-24 · P2 · **Recovery (roadmap)**: Reconcile against the real CLIs (Claude history file, Codex `thread/read`, OpenCode messages) is proven only against their fakes; the first real crash on the VPS is the live test.
- 2026-11-07 · P2 · **Timeline fold**: Claude Code sends only elapsed seconds for tool output (CLI design), and Cursor's live tool text was not checked, so it may arrive only at the end (spec docs/superpowers/specs/2026-11-07-timeline-fold-design.md).
- 2026-10-31 · P2 · **Antigravity**: Not run against Google's real binary. `gemini-api-key` and `agent-platform` need credentials that were never handled
- 2026-10-31 · P2 · **Cursor adapter**: `--sandbox enabled` is not used.
- 2026-10-25 · P2 · **pi adapter**: Not run against a real pi: the guard extension loading (`--extension`, `import type`), `get_commands` listing it, `--session-id` resume, `agent_settled` and `abort` order. Only the fake proves them. Gaps are in `crates/adapter-pi/PROTOCOL.md`.
- 2026-10-25 · P2 · **Usage and limits**: Claude `rate_limit_event` with utilization and `unifiedWindows` is fixture-tested only, not seen live.

## VPS and Linux

- 2026-11-09 · P3 · **Process containment**: Not run on Linux: cgroup run leases and the boot sweep, Cursor systemd scopes and their crash cleanup, and the `/proc` preview peer check.
- 2026-11-02 · P2 · **iPhone agent switch**: The VPS may offer only Claude until Codex and OpenCode are set up there, and `opencode` is not installed.
- 2026-10-26 · P3 · **ACP agents**: Nothing ran on Linux.
- 2026-10-26 · P2 · **Onboarding**: Real VPS and hub scan time is unmeasured, S57's 2 s is checked against the mock.
- 2026-10-26 · P2 · **Preview browser**: The Linux scan (`/proc`) was never run on Linux.
- 2026-10-26 · P2 · **Project search index**: The VPS git version and RAM were not checked.
- 2026-10-25 · P2 · **VPS security**: The `gh` login on the VPS is stored in plain text (`~/.config/gh/hosts.yml`, no keyring), readable by agents running as the same user.

## Bench

- 2026-11-08 · P2 · **Layout shift**: The desktop mock still shifts on first load (`BODY` 0.0137 at about 1 s, then deck cards or the composer dock 0.01 to 0.03), also on main before the debt pass; phone width measures 0.
- 2026-11-07 · P3 · **Timeline fold**: OpenCode `approval_gate` test flaked once under load, passed 7 runs alone.
- 2026-11-07 · P2 · **Fast panes**: Keep the static mock; bench reuse against the real gateway.
- 2026-11-02 · P2 · **Phone secret masking**: A URL followed by a long dot run still takes about 0.5 s per 32 KB.
- 2026-11-02 · P2 · **Phone secret masking**: Masking 1 MB of secret-dense output takes about 45 ms on the render thread.
- 2026-10-30 · P2 · **Bench S16 import group**: WebKit could not launch because host libraries are missing.
- 2026-10-29 · P2 · **Phone send recovery**: Other `server-*` tests share the FIFO scripts.
- 2026-10-29 · P2 · **Worktree server**: The strict perf test (under 400 ms cold, under 100 ms warm, create under 2 s) is ignored by default; the enforced debug gate is 5 s.
- 2026-10-29 · P2 · **Debt batches A to C**: WebKit find performance not re-measured.
- 2026-10-29 · P2 · **Bench v0.1.0**: Re-measure on an idle machine.
- 2026-10-29 · P2 · **Lazy API clients**: Chrome typing-to-count (one 705 ms outlier) and S3 event to paint (23 ms vs 20) need an idle-machine rerun.
- 2026-10-28 · P2 · **Speed work**: WebKit find Enter to match and switch sit at about 21 ms.
- 2026-10-28 · P3 · **Speed work**: WebKit S7 click-at-frame-start sits at its 16 ms limit (1 ms clock, 16.7 ms frame).
- 2026-10-28 · P2 · **Handoff and move speed**: A full handoff brief is built inside the write transaction on every queued send during a switch, only for a too-long check (`command-submit.rs:106`).
- 2026-10-28 · P2 · **Handoff and move speed**: The brief loads and redacts the whole chat to emit about 64 KB.
- 2026-10-28 · P2 · **Handoff and move speed**: A move builds and writes the patch three times with about 9 serial git spawns each.
- 2026-10-27 · P2 · **Strip cache and tab sync (needs owner OK)**: S3 client B on Chrome sits at 27 to 33 ms against the 20 ms gate, cause not isolated.
- 2026-10-27 · P2 · **Bench regressions**: S22 "now" diff opens in 244 ms (gate 150, was 99): every read hashes and writes the changed files into a fresh scratch store with a fresh index (`checkpoint-snapshot.rs`, `checkpoint-scratch.rs`); `core.fsync=none` did not help.
- 2026-10-27 · P2 · **Bench regressions**: S41 flood RSS growth 8.7 MiB (gate 8).
- 2026-10-27 · P2 · **Bench regressions**: S43 four worktrees in parallel take 6.1 s.
- 2026-10-27 · P2 · **Bench regressions**: S40 gateway is 17% over direct with 2 sockets and no pane open.
- 2026-10-27 · P3 · **Move a chat**: A dry run with a real remote fetch is unmeasured, S51 runs on loopback with no repository.
- 2026-10-27 · P2 · **Strip cache and tab sync**: Keep the covering index provisionally; bench disk, RSS and timeline latency together.
- 2026-10-26 · P3 · **Onboarding**: S57 numbers come from a dev build (upper bound), and the mock flag `?mock=1&onboarding=1` restarts setup on every load with no step saved.
- 2026-10-26 · P2 · **Shortcut editor**: S11 (composer keystroke) was not re-run.
- 2026-10-26 · P3 · **Shortcut editor**: S54 page-open numbers come from the dev server (upper bound).
- 2026-10-26 · P3 · **Preview browser**: One slot can hold 128 connections and ten slots 1,280, over macOS's default 256 open files, so accept errors back off for 100 ms.
- 2026-10-26 · P3 · **Preview bench S40**: Timings were taken under load (upper bound).
- 2026-10-26 · P2 · **Agent CLI management**: Main bundle growth from the Agents entry points was not measured.
- 2026-10-26 · P3 · **Chat group worktrees**: Re-measure idle, then re-decide the target, rec: lower it to 4 s.
- 2026-10-26 · P3 · **Terminal bench S41**: Browser echo paint p95, frame gaps under flood and the 80 ms tailnet echo were not run.
- 2026-10-26 · P2 · **Scheduled tasks**: List paint (100 ms) is not measured.
- 2026-10-26 · P2 · **Scheduled tasks**: `jiff` (bundled tz database) is a new dependency and binary size was not compared.
- 2026-10-26 · P2 · **PR review web**: The browser half of S30 (click to painted comment) and WebKit are not measured.
- 2026-10-26 · P2 · **PR read**: S29 browser gates (detail painted after click, 300-file list render) are not measured.
- 2026-10-26 · P2 · **PR read**: Inline thread cards call `useNow` each and are not measured at 500 files.
- 2026-10-26 · P2 · **File editor**: Past 60,000 characters the editor drops colours and line numbers (a plain textarea); a virtual layer would restore them.
- 2026-10-26 · P2 · **Rich replies**: The S2 gate with 50 diagrams runs on a 50-reply echo chat, not the 50k seed.
- 2026-10-26 · P3 · **Retry and edit**: The S20 retry gate measures the server only; click to resend painted needs a browser run.
- 2026-10-26 · P2 · **Checkpoints**: The 1 GiB cap is only unit-tested.
- 2026-10-26 · P2 · **Rewind and fork**: Fork takes 809 to 1,053 ms against a 1,000 ms target, FTS triggers.
- 2026-10-26 · P2 · **Project search index**: A cold page cache was not measured.
- 2026-10-26 · P2 · **Live activity line**: The S28 derivation bench runs once in Node and is copied into both browser reports, and its paint gate drops slow transitions.
- 2026-10-26 · P2 · **Turn diffs**: First patch paint in a browser is not measured.
- 2026-10-26 · P2 · **Rich replies**: Benchmark the current initial chunk and rendering costs before waiving the +0 budget.
- 2026-10-25 · P3 · **Bench composer group**: WebKit S4 footprint growth swings 8 to 44 MiB across quick runs on the same code (budget 35 MiB), so it fails at random.
- 2026-10-25 · P2 · **WebKit speed**: S7 frame-aligned warm switch is 19 ms in a real WKWebView (target 16).
- 2026-10-25 · P2 · **WebKit speed**: WebKit sits at 1.5 to 2.5 times Chrome on S1 warm switch, S6 with snapshot, S7 preloaded switch and S14 click to page load.
- 2026-10-25 · P2 · **Find and minimap**: Rescans of unchanged text while streaming were listed by the review.
- 2026-10-25 · P2 · **Find and minimap**: SQLite counting across unrelated chats was listed by the review: the MATCH scan reads all chats and filters in Rust, and the cost is not benched.
- 2026-10-25 · P2 · **Layout parity**: S17 runs on Chromium only.
- 2026-10-25 · P2 · **Tauri shell**: `pnpm bench:desktop` (the S18 port to TypeScript) was never run.
- 2026-10-25 · P3 · **Git actions**: S23 browser paint and the idle bar are not measured, the bench times the server only.
- 2026-10-25 · P3 · **Motion**: S3 event to paint p95 varies by about 4 ms between runs of one build.
- 2026-10-25 · P3 · **Bench S8**: No per-frame screenshot or CDP frame-stepping check backs it.
- 2026-10-30 · P2 · **Bench S16 import group**: S16 misses its 8 ms p95 target on Chromium (45.6, 25.3, 27.0 ms, one long task each). Investigate separately.
- 2026-10-29 · P2 · **Bench v0.1.0**: S13 count after typing swings 111 to 620 ms and fails on Chrome and WebKit. Small WebKit and Chrome misses at the time: S1 warm switch p95 21 ms (gate 20), S3 event to paint 22 to 31 ms (20), S7 18 ms (16), S13 Enter to match 21 ms (20) and two 56 ms long tasks while scrolling with highlights.
- 2026-10-28 · P2 · **Speed work**: A second tab's event to paint is about 23 ms on Chrome (S3 B, cause not isolated).
- 2026-10-27 · P2 · **Bench regressions**: None diagnosed.
- 2026-10-26 · P3 · **Preview bench S40**: The bench measures the server over loopback with a Node stand-in for a dev server (no browser, no Vite HMR, no tailnet hop). The tunnel gate does not parse WebSocket frames. The asset gate (+10%) held at 8%.
- 2026-10-26 · P2 · **Read aloud**: No network-silence script (S18) was run for reading.
- 2026-10-26 · P3 · **Terminal bench S41**: The bench measures the server side only.
- 2026-10-26 · P2 · **File editor**: S32 WebKit miss: a 1 MiB file keypress is 41 ms p95 on desktop WebKit (target 16 ms desktop, 33 ms iPhone; Chrome 13.8 ms). A virtual text layer would be the next step.
- 2026-10-26 · P2 · **Open in editor**: S25 browser gates not run.
- 2026-10-26 · P2 · **Turn diffs**: A 200-file "to now" diff is folder-read bound (114 to 417 ms against 150 ms, by machine load).
- 2026-10-25 · P3 · **Bench S8**: S8 reads each frame's last layout pass (a ResizeObserver tick), not painted pixels.

## Real browsers and services

- 2026-11-09 · P3 · **First load speed**: First load on a throttled phone over the real Markhor server with precompressed files is unmeasured (2.05 s LCP was measured only on a Node stand-in).
- 2026-10-30 · P2 · **iOS simulator first use**: The desktop Connect screen refused its own server's `#pair=` link with "That link is for another server" although the origin looked the same, cause not found.
- 2026-10-26 · P2 · **PR review writes**: Not run live: the REST review and edit calls (`gh api repos/{repo}/pulls/N/reviews`, PATCH), the GraphQL reply and resolve mutations, `gh pr ready --undo`, `gh run rerun --failed` on fork PRs.
- 2026-10-26 · P3 · **PR read**: Checked against real GitHub on 2026-11-11 (list, view, checks, conversation, files, diff), no mismatch. Not seen live: a changes-requested review, a renamed file, a team review request, a non-null `viewerLatestReviewRequest`.
- 2026-10-26 · P2 · **Shortcut registry**: The reserved OS and browser key lists are a starter set; per-browser behaviour is untested.
- 2026-10-25 · P2 · **WebKit speed**: The iOS Simulator Safari path is not built; it needs a simulator with Web Inspector automation.
- 2026-10-25 · P2 · **Git actions**: `gh pr merge` with branch protection or merge queues was only run against a fake gh.
- 2026-10-25 · P2 · **Phone push**: Web Push is proven only by RFC 8291 vectors, unit tests and a local service worker in Chromium; no push went through a real push service or device.
