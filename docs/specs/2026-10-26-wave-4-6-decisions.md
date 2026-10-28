# Waves 4 to 6: Zain's decisions

2026-10-26. Answers to the open questions in the wave 4, 5 and 6 indexes. These win over any "pick" in a spec.

| # | Wave | Question | Decision |
|---|---|---|---|
| 1 | 4 | File editor save model | Explicit Save and Cmd-S, autosave off (Zeron's way) |
| 2 | 4 | Save conflicts | Refuse, then offer Compare, Reload or Overwrite after a confirm |
| 3 | 4 | File writes from any paired device | Allowed, with a per-environment "Allow file edits" switch, on by default |
| 4 | 4 | Diagram engine | Mermaid.js in a sandboxed frame, lazy-loaded, must pass S33 |
| 5 | 4 | PR data source | `gh` CLI only; Zenro never reads or holds a GitHub token |
| 6 | 5 | Terminal access | Per-device switch, off by default; hub does not forward Mac terminals |
| 7 | 5 | Phone preview of a VPS dev server | Zenro's gateway on the tailnet, one port per preview with a cookie sign-in; no server-side browser streaming |
| 8 | 5 | Voice on the phone | Browser recognizer only after the dictation opt-in that names where audio goes |
| 9 | 5 | Agent MCP server | Build it: off by default per project, loopback only, as a pilot |
| 10 | 5 | CLI updater and login | T3's way (each CLI's own updater, its own login) plus login from a terminal tab; Zenro never reads credentials |
| 11 | 6 | Continue in another agent | **Same chat** (like T3 and Zeron), not a new linked chat. The continue spec must be rewritten: an in-place agent switch between turns, a "Switched to <agent>" divider, the new agent starts a fresh native session seeded with a summary. This reverses the phase 5 non-goal. |
| 12 | 6 | Move a chat between machines | Build it: uncommitted changes as a patch into a new worktree, new native session seeded from Zenro's own transcript; copying the native session file stays Later (B9) |
| 13 | 6 | Multiple accounts | T3's way: a config folder per account (CLAUDE_CONFIG_DIR, CODEX_HOME), the CLI's own login fills it; never Zeron's swap of the live login |
| 14 | 6 | Sharing | File export only (Markdown or HTML, redacted); no links, no public route |
| 15 | 6 | Spaces | Dropped: projects already cover it. Remove the spaces lane from wave 6. |

## Round 3: picks accepted, review later

Zain accepted these picks on 2026-10-26 and wants to review them later. Treat them as decided; flag any that
real use proves wrong. Items 16 to 21 are wave 3.

| # | Wave | Question | Decision (review later) |
|---|---|---|---|
| 16 | 3 | Idle "This chat" turn-diff end | Stops at the newest finished turn's end, not now |
| 17 | 3 | Turn-diff `too_large` flag | Whole-file adds and deletes only, for now |
| 18 | 3 | Client patch cache | Add a cap |
| 19 | 3 | 200-file "to now" gate | Widen to 250 ms |
| 20 | 3 | Merge split button | Pick a method, then tap Merge (two taps, GitHub style) |
| 21 | 3 | Rewind and Fork buttons | Stay on the user's message |
| 22 | 6 | Shortcuts | Per device |
| 23 | 6 | ACP agents first | Hermes and Gemini CLI, configured through the CLI |
| 24 | 6 | Hub routes | One named transfer prefix in `peer-route.rs`, with tests (spaces dropped) |

## Round 4: spec picks taken by Claude, review later

Not put to Zain separately; taken from the wave 4 index picks so wave 4 can build. Review later.

| # | Wave | Question | Decision (review later) |
|---|---|---|---|
| 25 | 4 | Single-dollar math | Off by default, with a setting |
| 26 | 4 | PR review drafts | Stored by the Zenro server, one table |
| 27 | 4 | Delete in the file tree | Left out of wave 4 (agent or wave 5 terminal; checkpoints cover agent turns) |

| # | Wave | Question | Decision |
|---|---|---|---|
| 28 | 4 | Diagram engine after S33 (main-thread tasks of 52-85 ms vs 50 ms) | Keep Mermaid. Switch to Zeron's WASM renderer only if diagrams feel slow in real use (Zain, 2026-10-26) |
| 29 | 3 | Microphone entitlement for signed desktop builds | Approved; add it with the deploy fix round (not urgent) |
| 30 | 4 | S30 PR post-to-shown target | 1,200 ms instead of 600 ms: keep the head pin (three sequential gh calls). Taken by Claude, review later |
| 31 | 5 | Agent-made scheduled tasks | Saved paused until the user enables them (spec pick). Taken by Claude, review later |
| 32 | 5 | Multi-model send limits | At most 4 targets, a worktree each; same folder only when every target is in Ask mode (spec pick). Taken by Claude, review later |
| 33 | 5 | Host token and the terminal (fix round, PR #39) | The host token gets no terminal; a terminal needs a paired device with its switch on (`zenro device terminal <id> on`). OK'd by Zain, 2026-10-28, if checks and review pass |
| 34 | 5 | Tauri 2.12.2 (wry 0.57) for the preview pop-out | Upgrade so the pop-out denies mic, camera and screen natively. OK'd by Zain, 2026-10-28, if checks and review pass |
| 35 | 6 | Who can lock a chat for a move | Hub only: user devices are refused lock, unlock and finish (Zain, 2026-10-28) |
| 36 | 6 | Symlinked account folders | Keep following them; your own machine and folders (Zain, 2026-10-28) |
| 37 | 5 | Preview idle timeout | Stays fixed at 30 minutes; it only closes an unused preview (Zain, 2026-10-28) |
| 38 | 4 | Uploads in flight | One server-wide budget of 512 MiB across concurrent uploads (Zain, 2026-10-28) |
