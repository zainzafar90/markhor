# Head-to-head plan: Markhor vs Zeron vs T3 (this Mac)

Same machine, same agent (Claude Code, default model), same prompts, same project copy.

| App | Build | How it runs |
|---|---|---|
| Markhor | `main` release build | `markhor serve` on a temp port and data folder + one Chrome window with its own profile |
| Zeron | v0.2.122 (`~/explore/bench-apps/zeron/Zeron.app`, checksum matches GitHub) | native GPUI app + its engine process |
| T3 | v0.1.2 (`~/explore/bench-apps/t3/t3-0.1.2-darwin-arm64/t3`, checksum matches GitHub) | Node server + one Chrome window with its own profile |

Measured by `sample-tree.sh` (scratchpad): every process of the app and its children, every 2 s:
physical footprint (Activity Monitor's "Memory"), RSS, CPU%. Browser apps are reported twice: server only, and
server plus their dedicated Chrome window.

## Tasks

1. **Cold start:** launch to a usable chat list (seconds); then 60 s idle footprint and CPU.
2. **One chat:** in the test project, ask Claude "Explain this repository's structure in about 300 words." Time to
   first text on screen; footprint and CPU while streaming.
3. **Five chats at once:** same prompt in 5 chats started back to back. Peak footprint, average CPU, any UI stalls.
4. **Long chat:** open the longest chat each app has, scroll top to bottom. Smoothness (observed) and CPU.
5. **Crash:** quit the app mid-stream, reopen. Did the run finish, recover, or get lost?
6. **Phone:** open the same chat from the phone. Does it work, and how?
7. **Features (pass/fail per app):** permission modes, model switch mid-chat, effort, queue next message, steer,
   approvals, agent questions, diff, worktree chat, unread and notifications, pins, search, usage/limits.

## Rules

- Real prompts are small; total spend a few dollars.
- No app gets credentials from me; Zain signs in where an app asks.
- Results go to `docs/perf/2026-10-25-head-to-head.md` with raw CSVs, and every claim says how it was measured.
