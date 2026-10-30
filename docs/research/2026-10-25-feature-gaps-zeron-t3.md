# Feature gaps: Markhor vs Zeron and T3 Code

2026-10-25. Read-only look at Zeron (`~/explore/comet` @4443e6b) and T3 Code (`~/practice/t3code`, plus
[the T3 inventory](2026-10-25-t3-feature-inventory.md)), against Markhor `main` @9700660. Zeron paths are under
`~/explore/comet`, T3 paths under `~/practice/t3code`. No code from either was run. Security and sandbox
hardening are out of scope. deesign is derived from Zeron; its markdown, syntax and theme crates are already
covered in [the reuse inventory](2026-10-25-zeron-reuse-inventory.md).

Scoring is for one person running 3–4 projects at once on a VPS and a Mac, from desktop and phone.
Effort: **S** = a day or two, **M** = about a week, **L** = several weeks or needs its own design.

## What Markhor has today

| Area | What works |
|---|---|
| Agents | Claude Code, Codex, OpenCode, pi (plus a fake). Native logins, sessions and billing are kept. |
| Reliability | Durable SQLite journal and queue. A browser outbox means a send is never lost or sent twice. After a crash, leftover agent processes are killed and the outcome is settled from each agent's own history. |
| Machines | The VPS and the Mac each run a Markhor server. Each browser pairs once with each server (a token link). One sidebar shows both, and an asleep Mac shows as offline. Reached over Tailscale, with optional HTTPS. |
| Devices | A React web UI with desktop and phone layouts. Live sync over SSE with replay. Chat snapshots are cached in IndexedDB. |
| Chats | Create, auto-title, rename, archive and unarchive. Grouped by project and environment in the sidebar, with folds. Projectless chats. Ctrl+Tab and ⌘↑/↓ step between chats. |
| Composer | Send, queue the next message while a run is going, Stop. Steer exists in the API but has no button. |
| Agent input | Approval cards (allow or deny) and agent questions as buttons or forms, answerable from any device. |
| Model controls | Model picker per chat with a real Default reset. Sub-agents can be set on or off per chat on the server. The model list carries effort levels, but they can't be picked. |
| Workspaces | Projects with a default agent, read-only reference folders, a folder browser, and worktree chats with safe cleanup in a worktrees view. A diff of the working tree against the merge-base. Publish: commit, push and open a PR, or create a GitHub repo. |
| Session panel | Environment, folder, branch, worktree state and token use for the chat. |
| Usage | A usage and limits page: limit windows with reset times, and tokens by agent and model. |
| Palette and search | ⌘K finds chats, projects, actions, themes and model switches, plus full-text hits in messages, with frecency. |
| Rendering | Streaming Markdown and code highlighting off the main thread. A Run button on shell blocks (asks the agent to run it). |
| Look | 12 themes and VS Code theme import. The favicon changes when something needs you. |
| Ops | Headless Linux install (systemd) and a Mac launchd agent. Local and encrypted off-site backups. 27 speed-bench gates. Secrets masked in errors. |

## Machine sync: what each product does

**Zeron: one list, pilot from anywhere, but sessions never move.**

- **One list of every machine's sessions:** yes.
  - A per-user registry room (`edge/src/registry-room.ts`, `crates/doc/src/registry.rs`) holds a row for every chat with its host `deviceId`.
  - A "space" is a device plus a folder. The sidebar shows all of them, with an "All spaces" filter.
  - Pins, sections and seen marks sync, so reading a chat on the phone clears it on the Mac.
- **Pilot from any device:** yes.
  - Send, steer, stop and answering a question are durable command entries in the chat's Loro doc. They are relayed by a ChatRoom Durable Object on Cloudflare, and only the host device runs them.
  - A send to a host that is offline queues. A durable nudge with retries wakes the host later (`docs/remote-send-delivery.md`).
  - Terminals, files, diffs, worktrees, branches and agent logins go to the owning device through a DeviceRoom relay (`crates/engine/src/rpc.rs` `forwardable()`).
  - Terminals and previews use direct WebRTC. Terminals fall back to the relay; previews have no fallback.
  - You can start a new session on any machine you pick.
- **Pairing:** none. Every device signs in to the same WorkOS account and trusts every other device fully. There is no QR code and no pairing code.
- **Moving a session:** no.
  - A `SetChatHost` op exists (`crates/engine/src/workspace_host.rs`), but only tests use it. Its comments say "device migration later". It would rewrite the host id without moving the checkout or the agent's state.
  - Cloud sandboxes are picked only when a session is created.
  - Zeron is local-only unless you sign in. Self-hosting the edge is described as "not a promised compatibility surface".

**T3 Code: also one list and remote piloting, also no moving.**

- **Connecting machines:** three ways.
  - T3 Connect, a cloud relay with sign-in.
  - LAN or tailnet pairing with a one-time QR code or link (`t3 pair`).
  - The desktop app installs T3 on a host over SSH by itself.
- **One list:** every paired environment shows in one sidebar, and projects are grouped across machines.
- **Load balancing:** can pick the machine for a new thread. "Existing threads stay where they started" (`docs/user/remote-access.md`).
- **"Portable handoff":** switches the agent provider, not the machine.

**Markhor today:**

- Each browser pairs once with each server (a token link), and both servers need each other's `--peer-origin`.
- The browser talks to each server directly over Tailscale, with no relay. So the phone can't reach the Mac through the VPS.
- Chats can't move between machines.
- Moving a chat would put Markhor ahead of both (see #15).

## Gaps, ranked by value then effort

Who: Z = Zeron, T = T3, Z+T = both.

| # | Gap | Who | How they do it | Markhor now | Value | Effort |
|---|---|---|---|---|---|---|
| 1 | Desktop browser notifications when a run finishes, fails or needs you | Z+T | Z: engine banners even with the app closed (`crates/notify`, `engine/src/desktop_notify.rs`). T: notify, sound or both (`apps/web/src/threadNotifications.ts`, `NotificationSettings.tsx`) | Missing (favicon only) | High | S |
| 2 | Unread / "done, not seen" marker, synced across devices | Z+T | Z: synced `last_seen_at` drives the dot (`crates/proto/src/entities.rs`). T: Active/Settled sections | Missing (problems log) | High | S |
| 3 | Effort / reasoning picker | Z+T | Z: traits picker "High · 1M · Fast" (`crates/ui/src/pickers.rs`). T: per-thread effort, mod+shift+e | Partial: efforts in the model list, no UI | High | S |
| 4 | Permission mode per chat (ask / auto-accept edits / full) | T | Supervised, Auto-accept edits, Auto, Full access (`apps/web/src/components/chat/runtimeModeConfig.ts`, `docs/user/permission-modes.md`). Z auto-approves everything | Partial: approve/deny cards; Codex starts read-only, so every write asks | High | S |
| 5 | Steer button and editable queue (reorder, edit, send now) | Z+T | Z: queue docked above the composer, shared with the phone (`crates/ui/src/queue.rs`). T: `chat/QueuedRunsControl.tsx` | Partial: queue next + Stop; steer only in the API | High | S |
| 6 | Pin chats; sidebar sections; snooze/settle | Z+T | Z: synced pins and named sections (`shell/sidebar_pins.rs`, `sidebar_sections.rs`). T: Pinned/Active/Snoozed/Settled, drag between, 5s undo (`Sidebar.tsx`, `Sidebar.snooze.ts`) | Missing | High | S–M |
| 7 | Phone push notifications | Z+T | Z: APNs from the edge (`edge/src/apns.ts`), iOS only. T: push, Live Activities, Android cards through T3 Connect | Missing | High | M (Web Push + service worker over Tailscale HTTPS) |
| 8 | Pair a device once (QR / one-time link); one phone reaches every machine | Z+T | T: `t3 pair` QR links (`routes/pair.tsx`). Z: account sign-in, every device sees all | Partial: one token link per server per browser, plus `--peer-origin` on both servers | High | M (auth change: Zain signs off) |
| 9 | Image and file attachments (paste, drop, pick) | Z+T | Z: chunked upload to the host (`crates/ui/src/attachments.rs`). T: up to 100 files, HEIC conversion, large paste becomes a file | Missing | High | M |
| 10 | Context meter + Compact button | Z+T | Z: ring under the composer, amber 75% / red 90% (`docs/context-usage.md`). T: meter with "Compact context" (`chat/ContextWindowMeter.tsx`) | Partial: per-chat token totals only | High | M |
| 11 | Diff line comments sent to the composer as context | Z+T | Z: `crates/ui/src/comments.rs`. T: diff and file comments become composer chips | Missing (diff is read-only) | High | M |
| 12 | Per-turn diffs and "rewind to here" (keep or revert files) | T | Checkpoints per turn (`apps/server/src/checkpointing/CheckpointStore.ts`); "Edit from here" in `docs/user/composer.md`. Z has a "Latest turn" diff scope | Missing: one working-tree-vs-base diff | High | M |
| 13 | Project run actions + a setup script on worktree creation | Z+T | Z: per-project actions, `zeron.json` (`engine/src/project_actions.rs`). T: `t3.json` scripts, `runOnWorktreeCreate` (`ProjectScriptsControl.tsx`) | Missing | High | M |
| 14 | Integrated terminal (tabs, per chat, works from the phone) | Z+T | Z: alacritty + PTY, WebRTC to remote devices, typing prediction (`crates/term`, `crates/term-link`). T: Ghostty web terminal, splits (`ThreadTerminalDrawer.tsx`) | Missing (phase 6, needs a security design) | High | L |
| 15 | Move a chat to another machine (push the branch, continue there) | Neither | Z has an unused `SetChatHost` op; T keeps threads where they started | Missing (roadmap wish) | High | L |
| 16 | Phone reaches Mac projects through the VPS | Z | DeviceRoom relay on Cloudflare forwards RPCs to the owning device | Missing (browser talks to each server directly) | High | L |
| 17 | Thread jumps Mod+1–9, back/forward | Z+T | Z: hold-modifier hints. T: `thread.jump.1-9` (`packages/contracts/src/keybindings.ts`) | Partial: adjacent chat only | Medium | S |
| 18 | Worktree auto-cleanup policies (idle N days, merged, no commits) | T | `apps/server/src/storageCleanup.ts`, Settings → Storage | Partial: manual safe cleanup | Medium | S |
| 19 | Slash commands and skills in the composer (`/`, `$`) | Z+T | Z: lists each provider's commands and skills (`docs/harness-skill-completion.md`). T: /model /plan /compact plus provider commands | Missing | Medium | S–M |
| 20 | Plan mode (propose a plan, then run it) | T | `interactionMode` default/plan; `ProposedPlanCard.tsx` | Missing | Medium | M |
| 21 | Agent todo list panel | Z+T | Z: tray above the composer (`crates/ui/src/todo_panel.rs`). T: tasks badge | Missing | Medium | M |
| 22 | Sub-agent view (live count, open the child's transcript) | Z+T | Z: running pill and lanes card (`shell/session_lanes.rs`). T: `ProviderSubagentBar.tsx` | Partial: on/off setting, no UI to see children | Medium | M |
| 23 | Fork / side chat from a reply | Z+T | Z: `ForkSideChat`. T: "Fork from this response", merge back (`ThreadRelationshipsControl.tsx`) | Missing | Medium | M |
| 24 | File tree, file viewer/editor, @file mentions | Z+T | Z: explorer, editor, Markdown/Mermaid/image preview (`crates/ui/src/files/`). T: `FileBrowserPanel.tsx`, editable | Missing | Medium | M–L |
| 25 | Find a file / search file contents | Z+T | Z: host-side warm index (`engine/src/workspace_search.rs`). T: file picker, content search dialog | Missing (chat search only) | Medium | M |
| 26 | Branch picker / switch branch, git history graph | Z+T | Z: `SwitchRef`, history pane (`crates/ui/src/history.rs`). T: `BranchPicker.tsx` | Partial: branch shown, worktree branch made for you | Medium | M |
| 27 | Several accounts per agent + quick switch; "resume at limit reset" | Z+T | Z: account cards, credential swap (`engine/src/agent_accounts.rs`). T: provider instances; schedules resume at reset | Missing | Medium | M |
| 28 | Update servers and agent CLIs from the UI | Z+T | Z: in-app update, remote agent updates (`crates/update`, `engine/src/harness_updates.rs`). T: updates remote servers too (`DesktopRemoteUpdates.ts`) | Missing (git pull, rebuild, rerun installer per host) | Medium | M |
| 29 | Agents can create and drive other chats (Markhor as an MCP server) | Z+T | Z: `zeron mcp`, auto-injected (`crates/mcp`, `docs/mcp.md`). T: orchestrator toolkit `create_threads`, `delegate_task` | Missing (phase 5 decided handoff doesn't pay yet) | Medium | M |
| 30 | Dev-server preview (finds ports, works from another device) | Z+T | Z: `http://<device>.<project>.localhost:7331` over WebRTC (`crates/preview`). T: port scan, element picking, PiP (`preview/PreviewPanel.tsx`) | Missing (Tailscale reaches ports by hand) | Medium | L |
| 31 | PR page: review, comments, "fix checks", "address feedback" | Z+T | Z: PR board and handoff prompts (`pull_request_handoff.rs`). T: full PR review route (`components/pullRequest/*`) | Partial: Publish opens a PR | Medium | L |
| 32 | Native phone app | Z+T | Z: UIKit/Compose on a Rust core (`crates/mobile`, `apps/ios`). T: Expo app with terminal, widgets | Partial: phone web layout | Medium | L |
| 33 | Prompt history (ArrowUp), prompt stash | T | `composerPromptHistory.ts`, `ComposerStashMenu.tsx` | Missing | Low | S |
| 34 | Mermaid diagrams and LaTeX math in replies | Z | `markdown/mermaid.rs`, `crates/zatex` | Missing | Low | S–M |
| 35 | First-run wizard (connect machines, check agents, import projects) | Z+T | Z: `crates/ui/src/onboarding.rs`. T: `WelcomeWizard.tsx` | Missing (installer prints a link) | Low | S–M |
| 36 | Rebindable shortcuts | Z+T | Z: click-to-record with conflicts (`settings/shortcuts.rs`). T: `keybindings.json` with `when` clauses | Missing (⌘N clashes with browsers) | Low | M |
| 37 | Send one prompt to several models at once (fan-out) | T | Shift-click models; one thread and worktree each | Missing | Low | M |
| 38 | Scheduled / recurring prompts | T | `apps/server/src/scheduledTasks/*` | Missing | Low | M |
| 39 | Voice dictation | Z+T | Z: on-device Parakeet, Codex realtime voice. T: iOS on-device | Missing (the phone keyboard's mic works) | Low | M |
| 40 | More agents (Cursor, Devin, Grok, Hermes, Antigravity, any ACP agent) | Z+T | Z: shared `AcpHarness`. T: `AcpRegistryDriver` | Missing | Low | M each |
| 41 | Window capture into the composer | Z+T | Z: Appshots. T: SnapShots | Missing | Low | M |
| 42 | Hosted cloud sandbox per session | Z | Boat sandbox per session, credits (`docs/design/cloud-device.md`) | Missing (the VPS does this job) | Low | L |
| 43 | Load-balance new chats across machines | T | Settings → Connections → Load balancing | Missing | Low | M |

Neither product has a UI to attach or manage your own MCP servers. T3 offers only "Restart agent session" after
an MCP config change. Markhor's phase 6 "attached connectors" item would be first.

## Corrections (checked in source, 2026-10-25)

The first draft claimed Markhor leads on approvals and on several other points. Checked against the code, that was wrong:

- **Permission modes:** both have them, and Markhor doesn't. T3 has four per chat: `approval-required`, `auto-accept-edits`,
  `auto` and `full-access` (its default), plus a separate plan mode (`packages/contracts/src/providerPolicy.ts`). Zeron
  sets a sandbox level per chat (`read-only`, `workspace-write` (its default) or `danger-full-access`) plus an
  `auto_approve` switch (`crates/proto/src/agent.rs`).
- **Compaction:** Markhor does nothing with it. Each agent compacts inside its own process; Markhor doesn't show when it
  happens, doesn't measure context fill and has no Compact button. Zeron passes the agent's own `/compact` command
  through.
- **Usage:** T3 has a usage page. Zeron shows rate-limit meters.
- **Browser client:** T3 is a web app too. Only Zeron lacks a browser client.
- **Not re-checked, so not claimed:** read-only reference folders, the enforced sub-agent switch, crash recovery from
  agent history. Treat them as unverified differences, not leads.
