# Markhor domain model

The durable model behind the code. Words are defined in [GLOSSARY.md](GLOSSARY.md). Code rules are in
[ENGINEERING.md](ENGINEERING.md). Where a spec and this file disagree, the code and the contract in
`crates/contract` win; fix this file.

## Entities

```text
Server (environment_id, one data folder, one SQLite journal)
 |-- Device*            token, owner?, terminal?, hub?      (data_dir/devices.json)
 |-- Peer*              other servers a hub can drive       (peer store)
 |-- Project*           folder, default agent, references
 |    '-- Worktree*     folder or branch, state active|merged|abandoned|removed
 '-- Chat* (conversation_id, one agent, never changes agent without a switch)
      |-- Command*      one per send; status below
      |    '-- Run      one agent turn, run_id, ends once
      |         |-- Checkpoint start + end
      |         |-- Approval*, Question*
      |         '-- Todo list
      |-- Block*        ordered transcript, gapless ordinal
      '-- Marks         seen, pinned, snoozed (shared by all devices)
```

- A chat belongs to one server. A chat move creates a new chat on the target and archives the source
  (`crates/contract/src/transfer-link.rs`).
- A chat has at most one active run. Different chats run at the same time
  (wave 1 contract, "Queue").
- Agent identity is `AgentRef { harness, model, account }`; the native session belongs to the agent,
  not to Markhor (`crates/contract/src/handoff.rs`).
- IDs: the client makes `conversation_id` and `command_id` (UUIDv7). The server makes `run_id`,
  `seq` (gapless per server), `environment_id` and `journal_generation`.
  See [wave 1 contract, IDs](docs/superpowers/specs/2026-10-24-markhor-contract-design.md).

## Life of a send

```text
browser                     server                                   agent
draft -> sending
  | save {command_id,text} locally, then POST /v1/conversations/{id}/commands
  |------------------------> intake: one transaction
  |                            fingerprint check, receipt, journal event
  |                            COMMIT (WAL, synchronous=FULL)
  |<------------------------ 201 / 200 replayed
accepted                     command: queued
                             claim: one transaction -> dispatching, run_id
                             start_turn ------------------------------->
                             run.started (native_session_id)   <-- events
                             command: running; each event journaled, then sent on SSE
                             Ended { completed | failed | interrupted | unknown }
                             run.ended -> queue drains (completed) or pauses (any other end)
```

Client states: `draft -> sending -> accepted`. Any unknown reply (timeout, network error, 503) goes to
`unconfirmed` and retries with the same `command_id` with backoff 1 s up to 30 s. The unaccepted send is
kept in `localStorage` before the first POST, so a reload resumes it.

Reply handling (`docs/superpowers/specs/2026-10-24-markhor-contract-design.md`, "Commands"):
- 201 or 200 `replayed`: accepted.
- 409 `command_id_conflict`: same ID, different fingerprint. Never reuse the ID.
- 401, 404, 422, 400: nothing stored.
- 429: nothing stored; retry the same ID after `Retry-After`.
- 503, timeout, network error: unknown. Retry with the same ID.

Server command status (`crates/contract/src/command.rs`):

```text
queued -> dispatching -> running -> completed | failed | interrupted
queued -> cancelled
dispatching|running -> dispatch_unknown        (outcome unknown)
steering -> delivered                          (steer into an active run)
```

### Unknown outcome

A command is `dispatch_unknown` when the agent may have started the turn and the server has no proof.
- It happens when the adapter ends `unknown` (prompt written, nothing came back), or when the server
  restarts with a `dispatching` or `running` command that has no `run.ended`
  (`crates/server/src/run/run-boot.rs`).
- At boot the server asks the agent's own history what happened (`Reconciled`: not started, completed,
  interrupted, unknown). A proven answer ends the run; an unproven one stays unknown
  (`run/run-reconcile-apply.rs`). A user choice made first wins.
- Nothing is re-sent automatically. The user picks Mark done, Send again or Cancel. Either resolution
  resumes the queue (`POST /v1/commands/{id}/resolve`, `.../send-again`).
- The UI says: "The agent may or may not have run this. Nothing is re-sent on its own."
  (`apps/web/src/transcript/run/unknown-actions.tsx`).

## Rules that must not break

Each rule names where it is enforced or specified.

1. **A send is stored once or not at all.** One command per `command_id`; the fingerprint is
   SHA-256 of kind, text, model, expected run and attachments. Same ID with a different fingerprint is
   409. `crates/contract/src/command.rs`.
2. **Accepted means committed.** The server replies only after COMMIT with WAL and `synchronous=FULL`.
   `crates/server/src/store/store-open.rs`.
3. **No automatic re-send after an unclear outcome.** A timeout is an unknown outcome, not a failure.
   ENGINEERING.md, "Server"; wave 1 runtime, "Server dispatch order", step 5.
4. **Journal before wire.** Every adapter event is journaled before it goes out on SSE. SSE carries
   events only; it never starts, resumes or re-sends anything. Wave 1 contract, "Reading and sync".
5. **The server drains the queue, not the browser.** The queue pauses on any end except `completed`
   and on an unresolved unknown outcome (`crates/server/src/queue/queue-ready.rs`).
6. **One run per chat.** One chat never has two active runs; Interrupt names `expected_run_id` and a
   stale one gets 409 `run_mismatch`.
7. **One server per data folder.** An exclusive `flock` on `<data_dir>/markhor.lock` is taken before the
   database opens; a second server exits non-zero. `crates/server/src/store/store-lock.rs`;
   [contract v2](docs/superpowers/specs/2026-10-24-markhor-contract-v2-design.md).
8. **A chat keeps its agent.** Changing agent is an explicit switch that is journaled
   (`AgentSwitched`); the native session never silently changes.
9. **Only owners change devices.** Pairing links, rename, revoke, owner, hub and terminal switches need an
   owner device (`OwnerOnly`, `crates/server/src/http/gateway/device-guard.rs`). The last owner cannot be
   removed without `--force` (`access/device-admin.rs`).
10. **Pairing links are single use and expire in 10 minutes**, and a link for another server is refused
    (`access/device-pairing.rs`, `PAIRING_TTL_SECS`). The server keeps token hashes, never tokens.
11. **The hub drives chat moves.** Hub-only routes need the hub capability (`http/gateway/capability-gate.rs`).
    A move is idempotent by transfer ID. A timed-out step leaves state `unknown`, and the hub asks the
    target before retrying (`crates/contract/src/transfer.rs`).
12. **A chat leaving its machine takes no new output.** Reconcile answers are refused for a leaving chat
    (`run/run-reconcile-apply.rs`, `refuse_if_leaving`).
13. **Approvals and questions settle once.** Statuses end at allowed, denied, answered, skipped or
    expired (`crates/contract/src/question.rs`, `event-status.rs`).
14. **Bad paging is repaired by reload, not guessed.** A cursor that is too old or a
    `journal_generation` mismatch gets `resync_required`; the client reloads the page.
15. **Secrets stay out.** Tokens live in mode-0600 files and are refused if readable by others
    (`access/access-token.rs`). Agents use their own login; Markhor never reads it (AGENTS.md).

## What lives where

| What | Where |
|---|---|
| Journal, chats, commands, runs, blocks, approvals, projects, worktree rows, checkpoint rows | SQLite `<data_dir>/markhor.sqlite3` (WAL) |
| Single-owner lock | `<data_dir>/markhor.lock` |
| Bearer token, device list and hashes | `<data_dir>/token`, `<data_dir>/devices.json` (mode 0600 for the token) |
| Checkpoint file trees | `<data_dir>/checkpoints` |
| Uploaded attachments | `<data_dir>/attachments` |
| Scratch folder for a chat with no project | `<data_dir>/scratch/{conversation_id}` (wave 1 contract) |
| Worktree folders | `<project>/.markhor-worktrees/`, excluded from git and from search |
| Agent conversations | The agent's own store, owned by the agent (native session) |
| Drafts and unaccepted sends | The browser, `localStorage`; the server owns durability |
| Server list and tokens per server | The browser or the desktop app, per paired server |
| Installed program, web UI, settings | `~/.local/bin/markhor`, `~/.local/share/markhor/web`, `~/.config/markhor/markhor.env` |

Restore bumps `journal_generation`, which invalidates old cursors
(`store/store-restore-stage.rs`).

## Two servers

Each server keeps its own chats and device list. A phone pairs with each server separately. A hub is one
server whose hub token another server holds as a peer; it lists peers and drives chat moves. Peer status
is `online`, `offline` or `rejected` (`crates/contract/src/peer.rs`). Chats on a sleeping Mac stop;
chats on a VPS keep running.

## Lessons that still hold

From the first attempt, which is in git history only:

- Steer, queue-next and interrupt are three different commands. One never falls back to another.
- Queue-next is an append. Only edits need an exact revision match.
- Received, stored and finished are three facts. Never acknowledge a send before commit, and never treat a
  stored send as a finished run.
- Native identity comes from the agent's stdout only, never from logs or debug output.
- A group leader can exit while its children run, so clean up the whole process group. EPERM means
  "unverified", not "gone". A PID alone is not a process identity.
- A late heartbeat starts a diagnosis, not a takeover.
- Check an existing SQLite database before any write: `IF NOT EXISTS` DDL and `PRAGMA journal_mode` both
  change the file. Inspect with a read-only handle.
- Long chats page the history and virtualize the blocks. Measure bytes loaded, not just DOM size.

## Decisions

- **The desktop client stays web.** A GPUI spike was slower to first paint (149 ms against 92 ms) and the
  web already scrolls at 120 fps, so a native client is not planned.
- **Million.js is on hold.** Adopt it only if a bench gate shows React rendering itself is the bottleneck.
- **Measure under load.** Fast database reads don't prove smooth scrolling, so perf gates run end to end,
  while streaming, across five chats.
- **Prompt cache hits are the provider's.** Markhor records the cache tokens each agent reports and promises
  no savings.

## Specs

- [Wave 1 contract](docs/superpowers/specs/2026-10-24-markhor-contract-design.md): IDs, writes, command and
  queue states, events, paging and sync.
- [Wave 1 runtime](docs/superpowers/specs/2026-10-24-markhor-runtime-design.md): adapter boundary,
  dispatch order, access, gates.
- [Contract v2](docs/superpowers/specs/2026-10-24-markhor-contract-v2-design.md): agent per chat, search,
  single owner of a data folder.
- Later specs in the same folder cover approvals, recovery, workspaces and delegation. The Rust types in
  `crates/contract/src` are the current source for the wire shapes.
