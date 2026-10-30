# Debt recheck, 2026-10-28 (main @ 2280b29c)

Read-only check of the T-tagged (unverified) findings in `2026-10-28-p2-triage.md` and the open P2/P3s in
`docs/debt.md` against today's code, after PRs #58-#70. Three Sonnet 5.5 checkers, no builds, no live agents.

| Area | Checked | Fixed | Still open | Unsure | Gone |
|---|---|---|---|---|---|
| Server | 55 (+~10) | 28 (+~10 per #69/#70 tests, code not read) | 21 | 6 | 0 |
| Adapters, contract | 73 | 29 | 37 | 7 | 0 |
| Web, bench, desktop | 146 | 56 | 72 | 15 | 3 |
| **Total** | **274 (+~10)** | **113 (+~10)** | **130** | **28** | **3** |

Unsure items need a live CLI, a real iPhone or mic, a signed build, or an owner decision.

## Recheck: server (2026-10-28), paths under crates/server/src
Totals: FIXED 28 (code read) + ~10 FIXED per #69/#70 tests (not read), STILL OPEN 21, UNSURE 6, GONE 0.

### FIXED (code read)
transfer applied inbox restaged transfer/transfer-resume.rs:10-19; sparse staged file transfer/transfer-files.rs:104-111; full access on move sheet apps/web/src/transfer/transfer-plan-text.ts:11; progress erases cancel transfer/transfer-hub-state.rs:15; manual send stops pending resume schedule/schedule-send.rs + schedule-guard-facts.rs:146; duplicate reset resumes schedule/schedule-resume.rs:127; run pruning worktree owners schedule/schedule-run-row.rs:151; account removed with session account/account-change.rs:49; sign-out later-parked agent account/account-service.rs; signed-out cache dispatch/dispatch-signed-out.rs:28; crash reuses fresh session queue/queue-claim-session.rs:36; same agent fresh session handoff/handoff-plan.rs:161; fork/rewind account folder rewind/rewind-fork-cut.rs:48; rewind hold atomic dispatch/dispatch-claim.rs:19, folder-locks.rs:121; truncated checks pull-request/pull-request-checks.rs; prune temp refs checkpoint/checkpoint-prune-pin.rs; expired undo GC roots checkpoint/checkpoint-prune-rows.rs; queued save after switch off http/file-write-routes.rs:78; terminal input after revoke terminal/terminal-session-input.rs:56; archive error terminal shutdown http/worktree-routes.rs:86; preview close one device preview/preview-registry.rs:114; MCP unknown tool before rate limit mcp/mcp-call.rs; removed ACP create replay conversation/conversation-create.rs:66, conversation-project.rs:53; Codex 60 s tool timeout adapter-codex/src/spawn-extras.rs:24; approval behind slow steer dispatch/active-run-delivery.rs:50; is_github_remote git/git-remote.rs:60; hub forwards schedule/* peer/peer-route-table.rs:18; DispatchUnknown settle schedule/schedule-settle.rs:21
FIXED per PR tests (#69/#70, code not read): WS cap, preview reload table, ticket-route Close, PTY background jobs, open records first, peer add token shape, peer idle pool timer, OpenCode env provider parse, VAPID temp write, same_folder worktree

### STILL OPEN
1. MCP switch-off race, unjournaled flip mcp/mcp-project-setting.rs:25-45, mcp/mcp-sessions.rs:127
2. Move patch check lossy paths, skips on metadata error transfer/transfer-patch-apply.rs:95,118
3. Crash between patch apply and Applied row (non-idempotent retry) [#59 admission]
4. Create replay compares current harness conversation/conversation-existing.rs:29-108
5. Resume lost at run time sends delta handoff/handoff-build.rs:114-137
6. Queued ACP->ACP keeps old model queue/queue-claim.rs:58
7. Peer deadline only to headers peer/peer-client.rs:48
8. No 406 paged-files fallback pull-request/pull-request-diff-read.rs
9. PR reads no rate-limit cooldown pull-request/pull-request-failure.rs:6; cache by slots not bytes pull-request-cache.rs:122
10. Quarter-window brief budget unused handoff/handoff-build.rs:136
- hook_failed guessed git/git-failure.rs:58; write failure text pull-request/pull-request-write-stop.rs:48; first accounts list probes account/account-service.rs; new-chat schedule reads Default limits schedule/schedule-guard-facts.rs; ACP refused in schedule/MCP create/project defaults/fan-out (refuse_bare_acp sites); worktree add failure leaves worktree worktree/worktree-add.rs:71; handoff brief inside write txn handoff/handoff-admit.rs:29
- From #59/debt (not re-read): staged files no content hash; 10,000-block truncation no link back; any bearer device can lock/unlock/finish any chat transfer/transfer-source-routes.rs:151

### UNSURE
rebuild drops inherited fork permissions; "Rewind interrupted" notice (string absent, maybe GONE); old hub.token cleanup; 400 ms server find-cancel tail; folder blocked after failed restore repair, no reason; deadlines bound whole PR detail read

## Recheck: adapters + contract (2026-10-28)
Totals (73): FIXED 29, STILL OPEN 37, UNSURE 7, GONE 0.

### FIXED
- ACP/contract (#64): incremental tool output acp-update.rs:93-111; 16 MiB frame acp-inbound.rs:10; other-session notifications acp-prompt-incoming.rs:71; failed stdin write acp-io.rs:117-137; 32 MiB budget acp-inbound.rs:12-24; stop during setup acp-turn.rs:~128; JSON-RPC 2.0 check acp-wire.rs:41; discovery refuses fs/terminal acp-commands.rs:118, acp-call.rs:54; version probe deadline+cap contract/agent-version-run.rs:8-45; stderr line cap contract/stderr-line.rs:6; create replay after ACP agent removed server/conversation/conversation-create.rs:66-73
- Adapters (#67): OpenCode SSE stall drive-quiet.rs:19; prompt id recovery anchor recover.rs:85-87; Claude non-string uuid tail.rs:62-72; Codex reset latest window normalize-errors.rs full_window_reset; Pi open tool holds watchdog watchdog.rs:6; Pi retry storm retry.rs:51; Claude fresh start spawn_blocking process-owner.rs:37; stderr drains aborted on drop agent-process.rs:126, codex-live.rs:74, server_start.rs:60; non-UTF-8 stdout lossy agent-stdout-lines.rs
- Older rows: Claude command probe flake (40 s) command-probe-refresh-tests.rs:26; Codex tool_timeout_sec spawn-extras.rs:10; Claude parked wake reply parked-agent.rs:127; recovered text \n\n verdict-unseen.rs:25; interrupt escalation settles refresh lock escalation.rs:20; Codex adapter.rs 177 lines; Codex raw JSON errors normalize-errors.rs; group-signal EPERM noise group.rs:78; Pi steer in Settling drive-steer.rs (inferred)

### STILL OPEN
1. Agent stdout no line cap contract/src/agent-stdout-lines.rs:20
2. Parked readers unbounded held requests adapter-claude/src/parked-observe.rs:57, adapter-codex/src/codex-parked.rs:161; stdin unbounded_channel claude stdin.rs:52, codex stdin.rs:38, pi stdin.rs:46 (#67 product call)
3. OpenCode SIGKILL between spawn and ownership row server_start.rs:34-63 (design call)
4. Claude images over inline cap become path notes turn-input.rs:74-80
5. OpenCode lost session between lookup and prompt setup.rs:109-120
6. ACP mode watch ignores sessionId acp-watch.rs:15-27
7. ACP CancelTimedOut recorded Interrupted not Unknown acp-turn.rs; stderr drain detached on timeout acp-turn.rs:49,67; outgoing channel unbounded acp-io.rs:33
8. Failed `opencode models` not cached server/src/models/model-catalog.rs:83
9. OpenCode ask reply blocks drive loop form_drive.rs:55; no /api/session/active never idle-stops server-idle.rs:120-127
10. Warm: busy parked agent evicted warm-policy.rs:121-137; fingerprint lacks MCP/settings/mtimes warm-policy.rs:20-36; Claude Drop kill ignores OAuth refresh lock group.rs:83
- ACP: setup waits not cancellable; later tool title/input updates ignored; tool state uncapped acp-update.rs:26; Hermes identity spoofable acp-mode.rs:22; fixed caps, Default-only model acp-adapter.rs:72; own pgroup/waitid copy acp-exit.rs:28; row 35 not-built items
- OpenCode: fork no kept run id contract/session-cut.rs:35 + inherits instruction state; database-locked retry + compaction.failed; no MCP tools; idle model list no efforts; only /compact adapter.rs:188 (Codex adapter.rs:147 same)
- Claude: recovery drops tail past 64 KiB verdict.rs:7,125; parked tool calls not shown; compact_result I1; steer uuid 74 bits steer-uuid.rs
- Contract/other: no AdapterError::Unsupported contract/adapter.rs:72; shown_text Claude-only; Codex rollout walk no entry budget session-walk.rs:50; flaky tests (opencode approval_gate); no parent-death watchdog

### UNSURE (live CLI or owner)
ACP write-failure vs final reply race; Codex tool_timeout_sec on real Codex; Claude J1 thinking summaries + G3 sub-agent frames; Pi end without agent_settled + pendingMessageCount; OpenCode inbox during SSE outage recover.rs:173; 4 h parked Claude pin (owner); unverified-live lists rows 119-129

## Recheck: apps/web, tools/bench, apps/desktop (main @ 2280b29c, read-only)

Paths: `web/` = `apps/web/src/`, `bench/` = `tools/bench/src/`, `desk/` = `apps/desktop/src-tauri/src/`, `perf` = `docs/perf/2026-10-28-after-p2.md` (phase bench on aa2e878b, load 6.35 on 14 cores, so timings are upper bounds).
Verdicts: FIXED, OPEN (still open), GONE, UNSURE. Line numbers are today's.

| debt row | finding | verdict | evidence |
|---|---|---|---|
| Move a chat (L25) | Sheet does not say Full access carries over (T) | FIXED | web/transfer/transfer-plan-text.ts:11-20 |
| Move a chat (L25) | Mock resolve leaves source locked on failed commit | FIXED | web/mock/mock-transfer.ts:31-37, mock-transfer-run.ts:28-30 |
| Composer power (L131) | Cmd/Ctrl/Alt+Enter with open menu sends | FIXED | web/composer/composer-keys.ts:92-94 (Enter picks, any modifier but Shift) |
| Composer power | Recall cursor shifts on prepend | FIXED | web/composer/history/prompt-history.ts:7-9,52-66 (cursor is block id) |
| Composer power | Phone Recall ignores pending question | FIXED | prompt-history.ts:70-83, use-prompt-history.ts:54-59 |
| Composer power | Edit does not leave history mode (T) | FIXED | use-prompt-history.ts:34-39 (reset during render) |
| Composer power | Code spans/fences open menus | FIXED | web/composer/trigger/composer-trigger.ts:12-59 |
| Composer power | Pick with caret inside token corrupts it | FIXED | composer-trigger.ts:117-121 (end covers rest of token) |
| Composer power | Truncation note hidden when search misses cut part | FIXED | web/composer/mention/mention-notes.ts:21-33 |
| Find and minimap (L128) | Escape dead after focus leaves input (T) | FIXED | web/find/find-keys.ts:15-22, find-bar.tsx:87-93 |
| Find and minimap | Editing query keeps old matches/target (T) | FIXED | web/find/find-store.ts:99-108 (target=null, SEARCHING) |
| Find and minimap | Loading full tool output drops highlights (T) | FIXED | web/transcript/tool-block.tsx:53 (FullOutput is data-find-text) |
| Find and minimap | Dense row crashes paint (T) | FIXED | web/find/find-append.ts:2-6 |
| Find and minimap | Timeline preview caches incomplete opening (T) | FIXED | web/timeline/timeline-preview-stale.ts:4-6, timeline-preview.tsx:20 |
| Retry and edit (L91) | Edit text lost when scrolled out of window | FIXED | web/transcript/message-edit-drafts.ts, used in user-message.tsx |
| Retry and edit | Cancel during slow preview still runs the edit (T) | FIXED | web/retry-edit/resend-run.ts:36-38, use-resend.ts:56 |
| Batch C leftovers (L106) | Steer restore (b): comment folded twice / newer cleared | FIXED | web/steer/steer-restore.ts:20-28 (carried leading run only) |
| Import/to-do (L126) | Late GET overwrites newer to-do list | FIXED | web/todo/todo-model.ts:88-93, use-todo-list.ts:24 |
| PR review (L66) | Truncated PR description edit destroys tail | FIXED | web/pull-requests/pr-manage-model.ts:28-33 |
| PR review | Title-only edit overwrites concurrent description edit | FIXED | pr-manage-model.ts:37-50 |
| PR review | Hand-off link filter bypassable; commands omit repo | FIXED | pr-handoff-text.ts:82-92, pr-handoff-common.ts:27-30 |
| PR review | "Safe to retry" copy on lost replies (web half) | FIXED | pr-write-copy.ts:17-18 (server text in crates, out of scope) |
| File editor (L73) | Clean tab deletes another tab's draft | FIXED | web/file-editor/file-editor-draft.ts:17-30 |
| File editor | Restore deletes durable copy before replacement stored (T) | FIXED | use-file-draft.ts:44-50, file-editor-panel.tsx:130-131 |
| File editor | Compare can mount 1M rows (T) | FIXED | file-editor-compare.tsx:13, file-editor-diff.ts:125 (2000 shown; the diff itself is still computed first) |
| File browser (L74) | Markdown links/parent-relative images wrong root | FIXED (lightly read) | web/file-links/file-link-folder.ts:1-8 climbs ".."; PR #61 table. Did not read file-viewer-markdown.tsx end to end |
| Rich replies (L79) | Math preprocessing corrupts link URLs | FIXED | web/markdown/markdown-parse-inline.ts:89-98 |
| Rich replies | Setting change shows stale parse | FIXED | web/markdown/markdown-client.ts:40,83 |
| Rich replies | TeX dimensions unbounded | FIXED | web/markdown/rich-math-engine.ts:29 |
| Rich replies | Streamed tables never show Wrap | FIXED | web/markdown/rich-table-clipped.ts:6-17 |
| Phone setup (L12) | Token box rejects pairing link | FIXED | web/auth/pair-input.ts:8-30, token-screen.tsx:53 |
| Phone setup | Docs: pair inside the home-screen app | FIXED | docs/mac.md:56, docs/vps.md:135 |
| Onboarding (L36) | Two tabs do not hear setup finish | FIXED | web/onboarding/onboarding-store.ts:19-21, web/settings/device-setting-store.ts:27 |
| Onboarding | Disabled agents counted Ready; PATH repair hidden | FIXED | web/onboarding/onboarding-agents-model.ts:30-31,64 |
| Onboarding | Unknown projects shown "None yet" | FIXED | web/onboarding/onboarding-summary.ts:52 |
| Voice mode (L49) | `reconnecting` treated as online | FIXED | web/voice/voice-mode-rules.ts:14-16 |
| Voice mode | Edit tap loses to send deadline | FIXED | web/voice/voice-mode-bar.tsx:55 (onPointerDown) |
| Dictation (L85) | Recording a shortcut fires the shortcut | FIXED | web/shortcuts/shortcut-record.ts:35, use-action-hotkey.ts:28, conversations/use-chat-shortcuts.ts:61, voice/use-voice-mode-guards.ts:27 |
| Dictation | IME 229 / AltGr events match | FIXED | web/shortcuts/shortcut-match.ts:12-18 |
| Dictation | Swap/reset leave conflicting map | FIXED | web/shortcuts/shortcut-swap.ts:26-52, shortcut-store.ts:104-113 |
| Dictation | One corrupt saved value drops all (T) | FIXED | web/shortcuts/shortcut-storage.ts:21-33 |
| Dictation | Draft lost on storage failure; anchor lost; late finalize overwrite | FIXED | web/dictation/dictation-deliver.ts:25-52 (functional update, notice on failure) |
| Dictation | Focus stolen from Find | FIXED | web/dictation/use-dictation.ts:91, dictation-deliver.ts:17-23 |
| Dictation: entitlement (L87) | audio-input entitlement missing | FIXED (signing itself UNSURE) | desk/../Entitlements.plist (apps/desktop/src-tauri/Entitlements.plist), tauri.conf.json:30 |
| Phone push (L138) | Click can lose destination | FIXED | web/push/push-click-route.ts:60-80, use-push-device.ts:55 |
| Scripts/favourites (L134) | Delayed favourite; starred custom model vanish; script edits during save | FIXED | web/models/model-favourites.ts:41-60, web/scripts/use-script-editor.ts:65 |
| Layout parity (L132) | Fractional widths fall between modes | FIXED | web/styles/sidebar-drawer.css:2, pr-list.css:19, terminal.css:143 |
| Layout parity | Open drawer leaves right pane clickable | FIXED | web/shell/app-shell.tsx:146 (inert), right-pane.tsx:100 |
| Main bundle growth (L52) | No main-chunk gate | FIXED | bench/bench-gates-main-chunk.ts; perf row "Main chunk" 248.7 KiB pass |
| Bench under load (L84) | No load-average flag | FIXED | bench/bench-load.ts; perf line 7 |
| Onboarding left out (L37) | S57 rows-on-arrival | FIXED | bench/scenario-onboarding.ts:22,106 |
| Layout parity | S17 passes with unusable chat | FIXED | bench/bench-gates-layout.ts:67 (frames > 0, off-bottom 0) |
| Bench regressions (L18/L92) | S21 WebKit bookmark mark never shows | FIXED | perf line 64 (WebKit 20.0 ms pass) |
| WebKit gate (L125) | S6 reopen never paints from snapshot | FIXED | perf S6 row, 3 of 3 from snapshot |
| Bench regressions (L18) | S17 WebKit follow pin drops | FIXED | PR #55/#58 bench notes ("S8 and S17 scroll gates all pass"), docs/perf/2026-10-28-webkit-scroll-find-after.md. Not re-run today |
| Tauri shell (L136) | Tracker SSE parse fails on newer event enum | FIXED (event side) | desk/tracker/sse-lines.rs:86-89 falls back to Refresh. Probe side still strict, see OPEN |
| Layout parity | S17 runner hardcodes Chromium (WebKit path) | GONE | bench-layout-main.ts no longer exists; bench/bench-layout.ts:11 runs eachEngine (both engines) |
| Layout parity | S17 startup failure skips cleanup | GONE | same file removed; bench/bench-engine.ts:51-62 closes lanes on failed launch |
| Rich: smaller than spec (L82) | S33 2 KiB first-chunk tolerance | GONE | no tolerance in bench/bench-gates-rich-replies.ts; main-chunk gate covers it |
| Batch C leftovers (L106) | Steer restore (a): another tab saves between read and write | OPEN (skipped, design) | web/steer/steer-restore.ts:56-70 (no cross-tab lock) |
| Find and minimap | Painting not bounded to visible text | OPEN | web/find/find-paint.ts:65-90 builds ranges for every row; perf line 57: WebKit long task 95 ms with highlights (FAIL) |
| Speed work (L14/L15) | S3 client B event to paint over 20 ms | OPEN | perf line 21: Chrome 25.3 ms, WebKit 25.0 ms (FAIL) |
| Speed work | WebKit S7 warm switch 18 ms (16 target), S13 Enter to match 22 ms (20 target) | OPEN (load 6.35, maybe noise) | perf lines 33, 52 |
| Onboarding (L36) | Refused write of the done record not shown to user | OPEN (skipped) | web/onboarding/onboarding-store.ts:24-26 keeps it in memory, no notice |
| Onboarding left out (L37) | "Import N projects" (B6) not built | OPEN | no import code in web/onboarding/ |
| Voice mode (L49) | 90 s cap counts words not playback time | OPEN (skipped) | web/voice/voice-mode-rules.ts:36-55 |
| Voice part 2 (L50) | Headset button not wired | OPEN | no `mediaSession` anywhere in web/ |
| Voice part 2 | Recognizer reopened up to 30 times in one listen | OPEN | web/voice/voice-mode-reopen.ts:3 |
| Voice part 2 | Idle 2 min rule counts one listen | OPEN (not read) | row text; no change in #60 |
| Multiple accounts / limits | Continue on X starts no continuation | OPEN (skipped) | web/accounts/limit-end.tsx:52-54 (`fresh: false`, only a switch) |
| Multiple accounts / limits | Limit banner relabels old run; Default never offered | OPEN (skipped) | web/accounts/account-limits-model.ts:86-101 (siblings only, no Default option) |
| Read aloud (L57) | Per-chat "Read replies aloud" (B4) not built | OPEN | no such string in web/ |
| Read aloud | Highlight not scrolled into view | OPEN | no scrollIntoView in web/voice/ |
| Read aloud review (L56) | Speech starts after navigation/Escape during preparation | OPEN | web/voice/voice-read-aloud.ts:51-64 (only a newer click bumps `latest`) |
| Read aloud review | Browser Pause then Stop then Read stays silent | OPEN | web/voice/voice-synth-browser-api.ts:50-58 (cancel never resumes) |
| Read aloud review | Pagination truncates spoken reply | OPEN | voice-read-aloud.ts:41 reads loaded blocks only |
| Read aloud review | Any window's pagehide stops global speech; no reading id on completions | OPEN | desk/window/page-bridge.js:109, desk/platform/speech-out-commands.rs:66 |
| Dictation partials (L87) | Partial words not inline at cursor | OPEN | row text; no change in #60 (web/dictation/dictation-strip.tsx) |
| Shortcut editor (L39) | New action whose default a saved key holds should start Unassigned | OPEN | web/shortcuts/shortcut-store.ts:25-58 (no known-actions list) |
| Shortcut editor | Rebind is global: Save file and Stash both fire on ⌘S | OPEN | web/shortcuts/use-action-hotkey.ts:24-36 (scope not a gate) |
| Shortcut editor | Ctrl+Enter alias on Mac lost | OPEN (owner call) | web/shortcuts/shortcut-actions.ts:60, shortcut-defaults.test.ts:21 |
| Terminal (L63) | Add to chat; Open in terminal on code block; "Also open on" | OPEN | no such code in web/terminal or web/markdown |
| Terminal review (L58) | Size does not follow last typist | OPEN | web/terminal/use-terminal-screen.ts:54-65 (size sent only when it changes) |
| PR review (L66) | Confirm buttons ignore offline disabling (P3) | OPEN | web/pull-requests/pr-state-actions.tsx:55-60 |
| File browser (L76) | No symlink mark in list | OPEN | no symlink bit in web/file-tree or web/files listing types |
| File browser | "Search in this folder" not built | OPEN | no such string in web/ |
| File editor (L75) | New file / rename (B10); Tab does not indent | OPEN | no code for either in web/file-editor/ |
| File browser (L74) | Markdown position links (`README.md:200`) | OPEN | PR #61 "Not done" |
| Rich replies (L82) | Table Copy as Markdown escapes only `|` | OPEN | web/markdown/rich-inline-text.ts:50 |
| Rich replies review (L79) | Code wrap is global not per block (P3) | OPEN | web/markdown/markdown-code-view.tsx:42 |
| Rich replies review | SVG output cap counts chars not bytes (P3) | OPEN | web/markdown/rich-diagram-guard.ts:45 |
| Rich replies (L83) | Find/selection inside diagram or formula; footnote link sets no URL | OPEN | row text; no change in #61 |
| Retry and edit (L93) | Retry/Edit off for messages with files | OPEN | web/retry-edit/resend-route.ts:31-36 |
| Retry and edit (L94) | No usage-limit reset time before retry | OPEN | nothing in web/retry-edit/ |
| Retry and edit (L95) | Confirm always shows when files "unavailable" | OPEN | web/retry-edit/resend-route.ts:61-68 |
| Composer power (L133) | Stash does not sync to another open device | OPEN | web/composer/stash/use-draft-stash.ts:70 (local invalidate only) |
| Composer power | Popup does not follow visualViewport | OPEN | web/ui/menu-follow-anchor.ts, placement.ts (no visualViewport) |
| Composer power | File ranking/indexing in typing render, no debounce | OPEN | web/composer/mention/use-mention-rows.ts (useMemo, no debounce) |
| Composer power | Listing stale for whole open chat | OPEN | use-mention-rows.ts:46-52 (`asked` never resets) |
| Composer power | Space-containing path closes picker; quote kept in query | OPEN | composer-trigger.ts:125-127 (trailing space ends token); mention-index.ts:114-118 |
| Composer power | No fuzzy (subsequence) match | OPEN | no matcher in web/composer/ |
| Composer power | Failed refresh shows stale commands as current | OPEN | web/composer/slash/use-agent-commands.ts:33-47 |
| Composer power | Escape dismissal survives edits to command (P3) | OPEN | web/composer/use-composer-text.ts:46-55,125 |
| Composer power | History walks loaded pages only | OPEN | web/composer/history/use-prompt-history.ts:12-18,67 |
| Find and minimap | Matches in nested scrollers cannot be revealed | OPEN | web/find/use-find-paint.ts:73 (outer scroll only) |
| Find and minimap | Unicode normalization (cafe vs café) differs from server | OPEN | web/find/find-match.ts:43-51 (no normalization) |
| Find and minimap | Matches in collapsed code fences not revealed | OPEN | web/find/use-find-reveal.ts (tool groups only) |
| Find and minimap | No offline minimap fallback | OPEN | web/timeline/use-timeline-turns.ts:58-66 |
| Find and minimap | Query words past 32 dropped silently (false match) | OPEN | web/find/find-match.ts:3,33 |
| Scripts/favourites (L134) | Removed/renamed running script hides Stop | OPEN | web/scripts/scripts-card.tsx:72-76 (rows only from current list) |
| Scripts/favourites | Another device's start invisible; polls only while running | OPEN | web/scripts/script-queries.ts:48-50 |
| Scripts/favourites | Launch errors accumulate for session (P3) | OPEN | web/scripts/script-launch-errors.ts:2 |
| Multi-send (L53/L55) | Group-list failure silently shows plain chats | OPEN | web/fan-out/fan-out-queries.ts:33 (no error branch) |
| Multi-send (L55) | Start stagger; base picker; "N setup runs" in spend line | OPEN | no matches in web/fan-out/ |
| Layout parity (L132) | Resize discards edited commit message | OPEN | web/git/commit-box.tsx:35 (`edited` is local state; pane unmounts) |
| Layout parity | Visual viewport pan (offsetTop) not corrected | OPEN (device) | web/shell/visual-viewport-height.ts:28-48 |
| Layout parity | Auto sidebar collapse loses focus | OPEN | web/shell/shell-sidebar.tsx:25-40 (inert only) |
| Layout parity | Focus-return misses pane content replacement | OPEN | web/shell/right-pane.tsx:42-53 (unmount-only cleanup) |
| Layout parity | Escape does not close sheet opened from header toggle | OPEN | web/shell/right-pane.tsx:58-71,101 (handler on pane only) |
| Layout parity | Escape in a native dialog also closes the drawer | OPEN | web/shell/use-drawer.ts:23-30 |
| Layout parity | 44 px targets incomplete (iPad, composer pickers 22 px) | OPEN | web/styles/touch-targets.css:2, composer-controls.css:30-40 |
| Layout parity | Perf gate measures tasks not frame budget | OPEN | bench/bench-gates-layout.ts:100-107 |
| Layout parity | Width-only resize starts redundant scroll commands (P3) | OPEN | web/transcript/use-transcript-scroll.ts:178-184 |
| Phone push (L138) | Lost "away" report; tabs overwrite presence | OPEN | row text; web/push/push-presence.ts, needs contract change |
| Tauri shell (L136) | Keychain token mode off | OPEN (owner OK) | desk/shell/shell-state.rs:69, desktop-settings.rs:77 |
| Tauri shell | No `markhor://pair` link | OPEN | desk/shell/deep-link.rs:17-30 (chat only) |
| Tauri shell | Menu bar follows only the window's server | OPEN | desk/tracker/event-follow.rs:58-68 (one origin) |
| Tauri shell | Probe parses with strict contract types (newer enum = "another service") | OPEN | desk/server/server-probe.rs:46 |
| Tauri shell | Held ⌘W can close several windows (P3) | OPEN | desk/window/app-menu.rs:83 (predefined close, no repeat guard) |
| Bench (L64/L47/L82/L18) | S41 browser legs, S40 end to end, S33 workloads, S55 5 MiB gate, S22, S30 | OPEN (skipped with reason in #63) | PR #63 table; not built or needs idle bench |
| ENGINEERING nits (L112) | Long comments, exports without return types (P3) | OPEN | PR #63: ~800 long comments, 43 web exports remain; debt row open |
| Layout parity | Composer Send behind keyboard; overlays use app height; drawer safe-area | UNSURE | CSS applied (web/styles/composer.css:6,24, right-pane-sheet.css:7, shell.css:174) but needs a real iPhone |
| Composer power (L133) | Stash menu steals focus, keyboard drops on iOS | UNSURE | needs iPhone |
| Voice mode review (L49) | Transcript stall treated as silence; startup failure holds mic claim/wake lock; reload loses unsent transcript | UNSURE | web/voice/voice-mode-session.ts:30-60, voice-mode-controller.ts:45-50; needs live mic to confirm |
| Shortcut review (L38) | Recent-chat keyup commits on wrong modifier | UNSURE | web/conversations/chat-shortcuts.ts:57-62 now keys off base modifier; not exercised |
| Onboarding review (L36) | Archived chats do not prevent onboarding | UNSURE | web/onboarding/onboarding-gate.ts:21-28 counts listed chats only; unknown if list includes archived |
| PR review (L66) | In-flight autosave undoes discard/submit | UNSURE | web/pull-requests/pr-draft-state.ts:74-110; partly addressed by debt row text |
| Rich replies review | Offscreen diagrams retain work and results | UNSURE | web/markdown/rich-diagram-hooks.ts:26 not read |
| Scripts review (L134) | Large file preview can create 1M React fragments | UNSURE | web/files/file-viewer-dialog.tsx / file-viewer-lines.ts, no cap seen, not read closely |
| Move a chat (L26) | Queue banner wording; 10,000-block link back | UNSURE | web banner not checked |
| Tauri shell | Notifications, sleep/wake, Dock Quit, deep link during load | UNSURE | needs signed build; desk/window/window-actions.rs:33-35 and main-window.rs:183 queue a pending chat |
| Tauri shell | `pnpm bench:desktop` never run | UNSURE | not run today (no builds) |
| Open in editor (L102) | Desktop allowlist needs dedicated bridge | UNSURE | desk/window/external-links.rs:3-20 has scheme/host allowlist, no bridge |
| Bench regressions (L18) | S24 reply popover never appears | UNSURE | not in the phase group; no bench since |
| Flaky tests (L11/L124) | Web timing tests under cargo load; WebKit S4 footprint swing | UNSURE | perf S4 footprint +12.7 MiB pass in one run |
| Voice/dictation/read aloud | Everything needing a real mic, speaker, WKWebView | UNSURE | hardware |

### Skipped with reason by #58-#70 (not re-judged)
Read-aloud secret masking (PR #60), failed onboarding persistence notice (listed OPEN above for coverage), P3 accepted rows in L21 (web P1 batch), PR patches bypass redaction (won't fix).

