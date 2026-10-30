# Markhor roadmap

Adopted 2026-10-24 after the external review. Mobile (the web UI) keeps evolving in every phase; it never waits
for the end. Steer and branching stay deferred: neither is needed for a dependable daily driver.

## Done

Rust server with durable journal and queue, one owner per data folder, native Claude Code / Codex / OpenCode
adapters (live-tested), React web UI (desktop + phone), two-device sync and replay, search, approvals,
headless Linux install with local and encrypted off-site backups.

## Known limits after phase 1

- A process started between spawn and its record write, or a reconcile-only OpenCode server, can outlive a
  `kill -9` on a Mac; systemd's `KillMode=control-group` covers both on the VPS.
- Reconcile against the real CLIs (Claude history file, Codex `thread/read`, OpenCode messages) is proven only against
  their fakes; the first real crash on the VPS is the live test.

## Known limits after phase 2

- One very long reply is rendered whole (it isn't virtualized inside itself): a 160 KB reply costs about 9 MiB.
- Per-chat stores are never dropped, and each reconnect reloads all of them (0.64 MiB for 5 chats today).
  Fixed in phase 3: only the viewed chat and 4 recent ones stay loaded.

## Phases

| # | Phase | Delivers | State |
|---|---|---|---|
| 1 | **Recovery and correctness** | Kill leftover agent processes after a crash, settle "outcome unknown" from each agent's own history, projections rebuildable from the journal, fault-injection tests through every adapter | **done** (327 Rust tests; real `kill -9` through all three adapters) |
| 2 | **Performance foundation** | Markdown and code rendering off the main thread, projection caching, sustained five-session streaming benchmarks, huge-chat tests on real hardware | **done**: every gate passes on the full run ([report](perf/2026-10-24-markdown-full-fixed.md)) |
| 3 | **Desktop UX** | T3-style conversation flow, Codex-level polish; a GPUI spike benchmarked against the optimized React client on the same fixtures, then a decision (plus a license audit of any Zeron-derived crates) | **done**: switching, titles, HTTPS and agent questions done; **web first**; a GPUI client is optional phase 7 ([audit](research/2026-10-24-gpui-audit.md)); wave A (sidebar, cards, Run button, polish) done; questions live-checked with real Claude, Codex and OpenCode on the VPS |
| 4 | **Workspaces** | Repositories, worktrees, projectless chats with explicit scratch folders, an optional local Mac environment beside the VPS | **built**: projects, worktree chats with safe cleanup, read-only references, diff, publish, archive, Mac environment; live-checked with real Claude, Codex and OpenCode on the VPS and the Mac (2026-10-25) |
| 5 | **Orchestration (optional)** | Per [the decision](research/2026-10-25-orchestration-decision.md): first show and control each agent's own sub-agents (an enforced off switch, visible children, honest usage); then pilot explicit handoff between agents and one fresh-review recipe; promote only what wins by ≥ 30% on 30 paired tasks. No swarms | |
| 6 | **Product completion** | Artifacts, diffs and previews, desktop/mobile parity, install and operations testing; a rich session view: context use and compaction, attached connectors (MCP), remote control, branch name and worktree state; a terminal pane with tabs, and a Run button on shell code blocks (a shell on the box through the web: needs its own security design first) | |
| 7 | **Native desktop (optional)** | A GPUI Mac client beside the web UI, on the same HTTP API; starts from `spikes/gpui-client` and deesign's markdown, syntax and theme crates. Only after phase 6, and only if the web still feels short | later |

## Found on the live VPS (2026-10-24)

All three agents, the queue and Tailscale access work on the CAX41. Queued for the phases above:
- Phase 2: Markdown and code rendering (replies show raw `**bold**` today).
- Phase 3: name chats from their first message; answer agent questions (Claude `AskUserQuestion`,
  OpenCode forms) as buttons instead of declining them; HTTPS through `tailscale serve`, since some
  phone browser features need a secure origin.

## Seamless across environments (Zain's wish, 2026-10-25)

Working across the VPS and the Mac should feel like one place. Candidates, to design after the current UI, picker and
usage work: pair a device once and receive every environment; the phone reaching Mac projects through the VPS while
the Mac is awake; moving a chat between machines (its branch pushed and pulled for you); one project present on both
machines kept in step through git, choosing per chat where it runs; one usage view across both. Pairing changes are
auth changes and need Zain's sign-off.

## Ideas on hold

- **Million.js** (faster React rendering through a compiled "block" virtual DOM). Last release 3.1.11 on
  2024-06-04, with no stated React 19 support. Adopt only if a bench gate shows React rendering itself is the
  bottleneck; today switching, scrolling and streaming all pass with room to spare.

## Notes that change how we measure

- Fast database reads don't prove smooth scrolling: phase 2 measures end to end, during streaming, across five sessions.
- Reusing a native session gives the provider a chance to hit its prompt cache; actual hits are the provider's.
  Markhor records the cache tokens each agent reports and shows them, but promises no savings.
