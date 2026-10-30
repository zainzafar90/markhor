# Overnight build: 2026-10-24

Everything is committed on `master` and pushed. After your OK, each real agent ran harmless live turns (see below).

## What works now

You can run one `markhor` binary, open it in a browser on desktop or at phone width, pick an agent per chat,
and chat. Sends survive a bad network and a server crash without being lost, duplicated or silently re-sent.

| Piece | State |
|---|---|
| Contract (`crates/contract`) | Types plus 31 golden JSON fixtures that Rust and TypeScript both parse |
| Server (`crates/server`) | SQLite journal, idempotent sends, queue, dispatcher, SSE replay, search, single-owner lock |
| Claude adapter | `claude -p` stream-json, session id + resume, interrupt, process-group kill |
| Codex adapter | `codex app-server` JSON-RPC, thread + resume, interrupt, approvals declined |
| OpenCode adapter | One headless `opencode serve` (v2), queue delivery, stream-drop reconcile, permissions rejected |
| Web UI (`apps/web`) | Chat, streaming, offline-safe sends, unknown-outcome actions, agent picker, ⌘K search, phone drawer |

## Checks I ran myself on `master`

- Rust: fmt clean, clippy `-D warnings` clean, **196 tests pass**, 0 fail.
- Web: typecheck, lint, format and build clean, **120 tests pass**, 0 fail.
- No source file is over 200 lines.
- Perf gates in release:

| Gate | Target | Measured |
|---|---|---|
| Recent page, 50k messages | p95 ≤ 100 ms, ≤ 256 KiB | 0.43 ms, 104 KiB |
| Search, 50k messages | p95 ≤ 300 ms | 14.7 ms |
| Server memory, 5 idle chats | ≤ 250 MiB | 7.5 MiB |
| Streamed update painted (headless Chromium, mock) | p95 ≤ 50 ms | 12.4 ms (builder's number) |

## Browser checks against the real server (fake agent)

- Send → streamed reply. A second tab saw the first tab's message and reply live.
- `kill -9` during a run, then restart:
  - the run shows **Outcome unknown** with *Mark done / Send again / Cancel*;
  - the queue is **paused**, and the queued follow-up was **not** sent;
  - *Mark done* resumed the queue, and the follow-up ran exactly once.
- Agent picker lists the enabled agents. ⌘K search found and highlighted messages.
- A hostile search query (`"pel* OR NEAR(walrus:`) is treated as plain text. The console was clean.

## Live agent runs (after your OK)

Harmless prompts in empty scratch folders, through `markhor serve`, with your normal logins:

| Check | Claude | Codex | OpenCode |
|---|---|---|---|
| Two turns, the second resuming the same native session | pass | pass | pass |
| Tool call shown with its result | pass (`Bash ls`) | pass (shell) | pass (`read`) |
| Interrupt mid-stream: ends `interrupted`, queue paused | pass, 1.0 s | pass, 0.5 s | pass, 0.5 s |
| No agent processes left afterwards | pass | pass | pass |

**Bug found and fixed:** a message queued during a run showed above that run's reply (Q1, Q2, A1, A2).
- A message now takes its place when it starts running, and queued messages stay pinned at the bottom.
- The newest page always includes queued messages.
- Tests fail without the fix and pass with it, and the live rerun shows Q1, A1, Q2, A2.

Still open:
- Codex streams no reasoning without `summary: auto`, which I left unset to respect your config.
- One unexplained test failure in 17 full runs; it did not repeat in 15 more runs.

## Approvals (built after the live runs)

When an agent needs permission, an **Allow / Deny** card appears on every device. The first answer wins, and a
conflicting second answer gets 409. Nothing is auto-approved.
- When the run ends, unanswered requests expire.
- There is no "always allow", so nothing is written into the agents' own config.
- Agent questions (Claude's `AskUserQuestion`, OpenCode forms) are declined with a message.

| Live check | Result |
|---|---|
| Claude: `touch` allowed in the browser, then via API | card shown, tab title "(1) Markhor", file created |
| Claude: denied | tool shows "Denied in Markhor", Claude reports it, no file |
| Codex: `touch` allowed (its sandbox is read-only, so it asked) | card shows command, folder and Codex's reason; file created |
| OpenCode | **not tested live:** your OpenCode config allows everything, so it never asks; proven against its fake only |
| Database upgrade (format 2 → 3) on the live data | ran cleanly on startup |

Codex "wider permissions" requests also become cards; Allow grants exactly what was asked, for that turn only.

## Calls I made that you should check

1. **Agent permissions:** superseded by approvals (below). Anything your own agent settings don't already allow
   now asks in Markhor.
2. **The workflow changed:** AGENTS.md and CLAUDE.md now point at ENGINEERING.md, the README and the new
   contract. The old plan and `.legacy/` are background only.
3. **Parallel work ran as subagents in worktrees, not separate sessions,** so I could merge without waking you.
   Their branches (`worktree-agent-*`) and worktrees under `.claude/worktrees/` are still there; all are merged.
4. **The schema v1 → v2 migration rewrites old `conversation.created` journal rows** to add `harness`.
   Only tonight's test databases were ever v1.
5. **The web app's lint config turns off `react/incompatible-library`.** It's a React Compiler rule that flags
   `useVirtualizer`, and the app doesn't use the compiler. It is a weakened lint rule.
6. **Rust file naming is mixed:** the server uses kebab-case files with `#[path]` (your rule); the adapters
   use single-word snake files. Pick one and I'll align the rest.
7. **`markhor serve` with no `--harness` enables Claude only.**

## Debt (deferred, with the reason)

- The search index is keyed on the blocks rowid; a future `VACUUM` would need an index rebuild.
- A single assistant text block over 256 KiB makes its page exceed the 256 KiB cap.
- There is no HTTP header-read timeout (`axum::serve` doesn't expose one).
- **OpenCode:**
  - a still-running earlier execution in the same session could end our turn early;
  - reconcile reads one page of 200 messages;
  - after a reconnect, text arrives in one burst instead of streaming.
- Codex input tokens include cached tokens, but Claude's don't, so usage totals aren't comparable across agents.
- The tool input blob link exists in the API, but the UI doesn't fetch large tool inputs yet.
- `.legacy/` is deleted (its lessons live in `docs/legacy-learnings.md`). The old `agent-workspace-plan/` can go too.

## Suggested next steps

1. VPS: a Linux ARM64 build, systemd unit and Tailscale bind; then test from your real phone.
2. Approvals UI (lets agents edit files safely), then projects/worktrees, then the Claude → Codex review loop.
3. Tauri desktop window around the same UI.
