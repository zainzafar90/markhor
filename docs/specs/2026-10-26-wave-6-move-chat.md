# Wave 6: Move a chat between machines

2026-10-26. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @17d6416. Nothing was run live.

## Goal
Move an idle chat from the VPS to the Mac, or back, and keep working there: same history, same agent, the work's
branch checked out in a fresh worktree, uncommitted changes carried over. The source chat is archived read-only with
a link forward; nothing is deleted. Neither T3 nor Zeron can do this.

Depends on: [continue in another agent](2026-10-26-wave-6-continue-in-agent.md) (owner of the brief builder; a move
seeds the target's new native session with it), wave 3 [git actions](2026-10-25-wave-3-git-actions.md) (Push) and
[rewind and fork](2026-10-25-wave-3-rewind-fork.md) (block copy and seam).

## Behaviours

B1 (Must). "Move to <machine>…" in the chat header menu and the palette. Targets are the other environments the
hub reaches. The hub is the mover: it reads from the source and writes to the target, so the phone only sends one
command and never carries the data. Without a hub (only direct pairings), the action is off with "Moving needs the
hub. See docs/vps-operations.md".
Source: Markhor's hub forwards to peers with a token each peer minted for it (`crates/server/src/peer/peer-store.rs:13-20`,
`peer-proxy.rs:40-89`); a peer holds no token for the hub, so the hub must drive. Zeron's re-home RPC is "tooling/seeds;
device migration later" (`comet/crates/engine/src/rpc.rs:681-683`).

B2 (Must). A dry run comes first and lists, in two columns:
- Moves: messages and replies (all blocks, as fork copies them), title, model, effort, permission mode, sub-agent
  setting, bookmarks, pins and snooze, the to-do snapshot, attachments up to 200 MiB in total, queued messages.
- Stays on <source>: the agent's native session, checkpoints (rewind with files only works for turns after the
  move), the source folder and its worktree, terminals and script runs.
It also shows the target folder (B3), the branch state and the agent's status on the target. Then "Move".
Source: Zeron's re-home keeps space, cwd, branch and native session id unchanged (`comet/crates/engine/src/workspace_host.rs:1336-1346`),
which breaks its rule "the space fixes their host device and base cwd" (`comet/crates/proto/src/entities.rs:105-108`).

B3 (Must). The target folder:
- The project is matched on the target by its git remote URL; if none matches, the move is refused with "Add this
  repo on <target> first" and an Add project button (clone stays local-only, `peer-route.rs:20`).
- The chat lands in a new Markhor worktree on the target, on the chat's branch. Never the target's main checkout.
- The branch must exist on the remote. If it has unpushed commits, the dry run offers "Push first" (git actions).
- Uncommitted changes and untracked, non-ignored files (≤ 50 MiB, ≤ 5,000 files) are carried as a binary patch and
  applied in the new worktree. If the patch does not apply, the worktree is removed and the move fails cleanly.
- Projectless chats move the conversation only; the dry run says "No folder: files stay on <source>".
Source: T3 lets only a projectless draft change machine before its first send (`t3code/docs/user/thread-sidebar.md:21-24`).

B4 (Must). On the target the agent starts a new native session. Its first turn is prefixed with the brief from
continue-in-agent (B3 to B5 there), same agent, with the header "This conversation moved from <source>". The seam
row says "Moved from VPS · native session not carried · brief 9.8k tokens · View brief".
Source: native resume is tied to the source machine's files and paths (`comet/crates/engine/src/sessions.rs:2560-2565`);
T3's nearest feature attaches a transcript file with visible history only (`t3code/docs/user/composer.md:284-288`).

B5 (Must). A move is one durable transfer on the hub with a transfer id and states: `preflight`, `locked`,
`copied`, `committed`, `failed`, `unknown`. The source chat is locked while moving ("Moving to Mac…", sends refused).
The target chat stays hidden until `committed`. Then the source is archived read-only with "Moved to <target> · Open".
Every step is resend-safe by transfer id. A timeout is `unknown`: the hub asks the target by transfer id before any
retry. A failure unlocks the source and removes the hidden target chat and worktree.
Source: ENGINEERING.md (a timeout is an unknown outcome; every effect has a durable state).

B6 (Must). Refused, with the reason, when: a run is active in the chat; the target is offline or asleep ("Mac is
asleep; nothing was moved"); the target doesn't have the agent enabled or wave 5 reports it Signed out or Too old;
the attachments or patch pass their caps; the chat is already moving.
Source: Markhor's peer errors already say "offline or asleep; nothing was sent" (`crates/server/src/peer/peer-proxy.rs:142`).

B7 (Must). Queued messages travel in order and arrive paused: "Queue paused: moved from VPS. Resume". They never
run before the user looks.
Source: Markhor `queue_paused_reason` (`crates/server/src/store/store-schema.rs:41`).

B8 (Should). "Move back" from the archived source re-runs the same flow in the other direction (new chat, new
worktree), not an undo.

B9 (Later). Moving the native session file with paths rewritten, so the agent resumes with full native state. It
edits native session files, which AGENTS.md forbids without Zain's OK. Moving a running chat. Moving checkpoints.

## Markhor today
- Hub: `markhor peer add` stores peers in `peers.json` with a token the peer minted (`docs/vps-operations.md:12-13`).
  The hub forwards an allowlist of routes (`crates/server/src/peer/peer-route.rs:4-20`), streams replies without
  buffering (`peer-proxy.rs:116-132`), and the browser shows each peer as an environment (`apps/web/src/environments/use-hub-peers.ts`).
- Fork copies blocks inside one server (`crates/server/src/rewind/rewind-fork-copy.rs`). Session import reads native
  sessions on one server (`/projects/{id}/sessions/import`, `crates/server/src/import/`). Nothing crosses servers.
- Worktree chats and safe removal exist (`crates/server/src/worktree/`).

## Edge cases
- Hub is the source (VPS → Mac): reads locally, writes to the peer. Hub is the target: writes locally. Both peers:
  the hub relays, streaming, never holding a whole chat in memory.
- Mac sleeps mid-move: the step times out, the transfer is `unknown`, and the hub resolves it when the Mac returns.
  The source stays locked with "Waiting for Mac to finish the move · Cancel". Cancel removes the target chat if it
  exists and unlocks.
- Path differences (`/Users/zain/...` vs `/home/zain/...`): only the project match and the worktree path matter;
  absolute paths inside old messages stay as text.
- Two devices: the lock is server-side; another device sees "Moving…" through the journal.
- Phone: the dry run is a sheet; the move runs on the hub, so closing the phone does not stop it.
- Agent quirks: Codex's default read-only mode and pi's provider state are per machine; the dry run shows the target's
  values. OpenCode's per-chat server is started fresh on the target.
- Large chats: blocks stream in pages of 1,000; 10,000+ blocks follow fork's truncation rule with a link back.
- Secrets: blocks move between two of Zain's own servers over the tailnet; nothing goes elsewhere.

## Performance budget (S51)
| What | Target | How measured |
| --- | --- | --- |
| Dry run | p95 ≤ 1 s (hub to peer on loopback pair) | S51, two local servers, fake adapter |
| Move a 1,000-turn chat with 20 MiB attachments | ≤ 10 s on loopback | S51 |
| Hub memory during a relay | +≤ 32 MiB RSS | S51 RSS sample |
| Source after a failed move | byte-identical journal and folder | S51 kills the target mid-copy |

## Their bugs to avoid
- Zeron's re-home moves the host id only, leaving cwd, branch and native session pointing at the old machine
  (`workspace_host.rs:1336-1346`). Lesson: B2 and B3 move or drop each part explicitly.
- T3: "A project and its threads belong to one environment" (`t3code/docs/internals/remote.md:14`); "Existing threads
  stay where they started" (`t3code/docs/user/remote-access.md:121`). Lesson: this is the gap to fill.

## Left out on purpose
Zeron's CRDT sync of every chat to every device and its cloud relay (`docs/research/2026-10-25-zeron-relay-study.md`).
T3's load balancing for new threads (`t3code/packages/client-runtime/src/load-balancing.ts:4-40`). Moves without a hub.

## Hard constraints
- Never delete the source chat or edit any native session file. The source folder is never written.
- New hub routes (transfer start and status) and a peer import endpoint widen the hub's forwarding allowlist
  (`peer-route.rs:4-20`), a security-relevant change: Zain's OK before building (AGENTS.md).
- Transfer commands, the `moved_from`/`moved_to` links and the locked state are contract changes for the integrator.
- Files named `transfer-*`, under 200 lines.

## Acceptance checklist
- [ ] Dry run lists what moves and what stays, with target folder and agent status (B2).
- [ ] VPS → Mac and Mac → VPS moves land in a new worktree on the branch with uncommitted changes applied (B3).
- [ ] The first target turn carries the brief; the seam says the native session was not carried (B4).
- [ ] Kill -9 of the target mid-move leaves the source unchanged and unlocked after resolution (B5, S51).
- [ ] Each refusal in B6 shows its reason. Queued messages arrive paused (B7).

## Not verified
- Patch apply across different git versions on macOS and Linux. Tailnet throughput for the 10 s target.
- Whether every agent behaves well with a large first message after a move.
