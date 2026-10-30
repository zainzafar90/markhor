# Wave 3: Rewind and fork

2026-10-25. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @18460f7. Local CLIs probed with
`--help` and `strings` only: Claude Code 2.1.310, codex-cli 0.164.0, OpenCode 2.1.4, pi 1.4.0. No live agent was run.

## Goal
Go back to before any turn: the later turns fold away, the agent continues from the conversation as it was, and files
can go back too (with [checkpoints](2026-10-25-wave-3-checkpoints.md)). Fork starts a new chat from any finished turn,
carrying the agent's memory up to that point. Retry and Edit ([message actions](2026-10-25-wave-3-message-actions.md))
are a rewind followed by a send.

## Behaviours

B1 (Must). A rewind target is a user turn: a user message that started a run. Steers inside a turn and queued messages are not targets. "Rewind to here" means "as if this message was never sent".
Source: T3 offers "Edit from here" only on user rows that map to a turn count (`t3code/apps/web/src/components/chat/MessagesTimeline.logic.ts:1408-1416`).

B2 (Must). The confirm has two choices: "Rewind chat and files" and "Rewind chat only". The files choice is disabled with a reason when the checkpoint isn't ready, or when the folder isn't git. It shows the file list from the checkpoints dry run (checkpoints B8).
Source: T3 "Revert and keep changes" / "Revert files too" (`t3code/apps/web/src/components/chat/useTimelineRewind.ts:131-134`).

B3 (Must). Rewound turns stay in the journal. A new rewind event hides them. The transcript shows one row, "4 turns rewound · Show", where they can be read again. The minimap, find counts, palette search and the activity line skip hidden turns.
Source: Markhor's journal and receipts are append-only (`crates/server/src/store/store-schema.rs:25-28`). T3 keeps rolled-back runs as audit rows and filters them out (`t3code/apps/server/src/orchestration-v2/CheckpointRollbackService.ts:260-266`).

B4 (Must). The agent side is lazy and never destroys anything. A rewind stores a durable "cut" on the chat. The next turn starts a new native session forked at the cut. The old native session file is never edited. Before turn 1, the cut means "fresh session". See the table below.
Source: T3 also applies the Claude cut on the next turn (`t3code/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts:9244,9336-9342`). Codex `thread/revert` and OpenCode `revert` change history in place, so we skip them (Left out).

B5 (Must). Rewind is refused while a run is active in the chat: "Stop the run first". The queue pauses for the rewind. Queued messages stay queued and run after the cut, in order.
Source: T3 "Interrupt the current turn before reverting checkpoints." (`useTimelineRewind.ts:97-134`).

B6 (Must). A parked warm agent for the chat is released before the cut is stored, so the next turn can't reuse a process that remembers the dropped turns.
Source: Markhor `release_warm` (`crates/contract/src/adapter.rs:174`). T3 closes the live query first (`ClaudeAdapterV2.ts:10396,10473`).

B7 (Must). Rewind is one server command with a command id. It carries the chat's last ordinal as `expected`. A retry with the same id is a no-op. A stale `expected` returns `rewind_stale` and nothing changes. The reply holds the new state, so the client never waits for a later event to see it.
Source: T3 polls for up to 120 s and can fail with "The thread has changed. Select a message to rewind again." (`t3code/apps/web/src/components/ChatView.logic.ts:1068-1098`).

B8 (Must). "Undo rewind" brings the turns back, drops the cut and puts files back from the safety snapshot. It is offered until the next send in that chat.
Source: Markhor. T3's rollback "cannot be undone" (`useTimelineRewind.ts:178-227`).

B9 (Must). When the agent can't cut (pi until its adapter work lands, or a cut the agent refuses), "Rewind chat" is off, with the reason. "Rewind files only" stays.
Source: T3 hides the action when the provider lacks rollback (`useTimelineRewind.ts:113-119`).

B10 (Must). "Fork from here" on a finished turn's reply creates a new chat with: the same folder, project, environment, agent and model; the title "<title> (fork)"; a read-only copy of the earlier blocks; and a seam row linking back. The first send forks the native session at that turn (B4). Files are not copied. The fork shares the folder.
Source: T3 `thread.fork` copies the thread and shares the workspace (`t3code/apps/server/src/orchestration-v2/ThreadForkService.ts:75-146`). Zeron copies doc entries and writes a `Fork` seam, and only from the latest completed reply (`comet/crates/engine/src/rpc.rs:2672-2800`).

B11 (Must). Fork works from completed, failed or stopped turns. It doesn't work from running or rewound turns. In wave 3 the source chat must be idle.
Source: T3 forkable statuses (`ThreadForkService.ts:35-49`). OpenCode copies partial runs if forked while busy (T3 `t3code/packages/provider-opencode/src/server/v2/adapter.ts:2817-2840`).

B12 (Must). Fork is one command. Its reply holds the new chat's summary, so every device can open it at once.
Source: T3 can end with "The fork was created, but its thread data did not reach this client" (`useTimelineRewind.ts:229-267`).

B13 (Should). The cut is checked at rewind time when that is cheap. For Claude the uuid must be in the transcript. For Codex the turn id must be listed. If the agent rejects the cut at the next turn (for example past a compaction), that turn fails before the prompt goes, the composer keeps the text, and the chat offers "Start a fresh session from here".

B14 (Should). The source chat shows "Forked to <chat>" on the turn it was forked from.

B15 (Later). Fork into a new worktree seeded with that turn's files. Fork while the source is running. Edited-message versions with ‹ 1/2 › paging.

## Agent support
| Agent | Cut | Native call on the next turn | Markhor has | Markhor needs |
| --- | --- | --- | --- | --- |
| Claude | The `parentUuid` of the user entry whose `uuid` = turn N's `run_id`, read from `~/.claude/projects/**/<sid>.jsonl` | `--resume <sid> --fork-session --resume-session-at <uuid>`; when exactly one turn is dropped, add `--resume-drops-turn <run_id>` as a guard | `run_id` is the prompt uuid (`crates/adapter-claude/src/wire-control.rs:57-65`, `turn.rs:107`); transcript reader (`transcript.rs:39`); launch (`launch.rs:78-85`) | Fork args in `launch.rs`; read `parentUuid`; record the new id from `SessionStarted` (`crates/server/src/run/run-record.rs:80-84`) |
| Codex | Native turn id of turn N−1 (inclusive) | `thread/fork {threadId, lastTurnId}`, then `turn/start` on the new thread | Turn id held in memory only (`crates/adapter-codex/src/session.rs:91-93`); `clientUserMessageId = run_id` (`wire.rs:134`) | Persist the turn id per run; for old runs, find it with `thread/turns/list` by `clientUserMessageId` |
| OpenCode | `prompt_message_id(run_id)` of turn N (cut is exclusive) | `POST /api/session/:id/fork {before}`, then prompt | Deterministic user message id (`crates/adapter-opencode/src/prompt-id.rs:6-19`) | A fork call in `api.rs` |
| pi | pi's entry id of turn N's user message (cut is before it) | RPC `fork {entryId}`; pi writes a new session file and switches the process | Session UUID only (`crates/adapter-pi/src/launch.rs:86-107`) | Capture entry ids after each turn (`get_entries`), store the session file path, resume a session whose id pi chose. Should, after the adapter work. Until then: files only (B9) |

Evidence:
- Claude flags. Help and `strings` of 2.1.310 show `--fork-session` (public), plus `--resume-session-at` and `--resume-drops-turn` (hidden, print mode only). An unknown uuid exits 1 with "No message found with message.uuid of".
  - T3 rewinds by passing `resumeSessionAt` (`ClaudeAdapterV2.ts:10387-10460`) and forks with `forkSession` (`:10462-10520`).
  - Sidechain (sub-agent) uuids can't be targets (`:7757`).
- Codex.
  - `thread/fork` has `lastTurnId`, "inclusive" (`t3code/packages/effect-codex-app-server/src/_generated/schema.gen.ts:54671-54735`).
  - `thread/revert` exists but only for paginated threads loaded in that app-server (`schema.gen.ts:401-414`; T3 `CodexAdapterV2.ts:7380-7383`).
  - Markhor starts app-server with `experimentalApi: false` (`crates/adapter-codex/src/wire.rs:100`), and T3 uses `true` (`CodexAdapterV2.ts:231`). Whether fork needs it is unknown.
- OpenCode. The v2.1.4 binary route table has `session.fork {before?}` ("copying projected history before a message"). T3 forks with it (`v2/adapter.ts:3933-4010`).
- pi.
  - `fork {entryId}` requires a user `message` entry. An unsaved session can't fork: "Send a message before cloning or forking it." (pi 1.4.0 `dist/core/agent-session-runtime.js:174-255`).
  - T3 rolls back with `fork`, then reads `get_state` for the new file (`t3code/packages/provider-pi/src/server/adapter.ts:2806-2931`).
- Zeron forks at the app level. It primes the new chat by replaying history as prompt text (`comet/crates/engine/src/sessions.rs:2662-2720`) and uses no native fork in any harness.

## Markhor today
- No rewind, fork, retry or edit anywhere (grep of `apps/web/src`, `crates/server/src`, `crates/contract/src`). A turn is one command with a run id. Blocks carry both (`crates/contract/src/block.rs:25-45`).
- `TurnRequest` has `native_session_id` and `resume` but no cut (`crates/contract/src/adapter.rs:28-44`). `Capabilities` is `{steer, interrupt, model_in_place}` (`adapter.rs:21-25`). Both are contract changes for the integrator.
- Queued messages can already be edited (`crates/server/src/queue/queue-claim.rs:44-47`).

## Edge cases
- Crash after a rewind and before the next send: the cut is durable and the next send uses it. Crash during the forked first turn, before `SessionStarted`: the retry forks again from the same cut. That is safe, because the old session is untouched. It may leave an unused native session behind (accepted).
- Two devices: the stale check (B7) stops a rewind against a view that is out of date. The other device sees the fold through the journal.
- VPS vs Mac: the native transcripts are on the server's machine. Rewind works the same on both.
- Offline client: rewind and fork are disabled with "Not connected".
- Steers: rewinding to turn N drops its steers too. Claude's `--resume-drops-turn` refuses ranges that hold absorbed queued messages. That is the safety we want, so we skip the guard when several turns go.
- Sub-agents: cuts are only at top-level turns.
- `dispatch_unknown` turn as target: allowed, because the cut is before it. Its "Send again" stays as it is.
- Attachments (wave 2): an edited message gets its attachment ids back. If a file was already removed, it says "re-add".
- Large chats: a fork copies up to 10,000 blocks in one transaction. Larger ones copy the last 10,000, plus the first message and a "earlier history in <source>" link.

## Performance budget (S20)
| What | Target | How measured |
| --- | --- | --- |
| Rewind chat only: click to fold painted and composer filled | p95 ≤ 300 ms | S20, fake adapter, 1,000-turn chat |
| Rewind with files, 50 files | p95 ≤ 1 s | S20 on the S19 repo |
| Undo rewind | p95 ≤ 1 s | S20 |
| Fork of a 10,000-block chat to new chat open | ≤ 1 s | S20 |
| Extra latency of a forked first turn vs a plain resume | ≤ 500 ms (live check only) | Manual, needs Zain's OK for live agents |

## Their bugs to avoid
- T3's client waits up to 120 s for the rollback to show (`ChatView.logic.ts:1068-1098`). Lesson: B7.
- T3 has two rewind entry points with different copy (`useTimelineRewind.ts:131-134` and `:178-227`). Lesson: one.
- OpenCode 2.0.18 runs even an unstaged revert clear (T3 comment `v2/adapter.ts:2857`). Lesson: use fork, not revert.
- Claude's cut flags are hidden and may change. Lesson: on "unknown option", turn the capability off and show why; never fall back silently.
- Zeron's history replay costs tokens and loses tool state (`sessions.rs:2662-2720`). Lesson: native fork only.

## Left out on purpose
- Codex `thread/revert`, OpenCode `revert/stage|commit`, Claude `--rewind-files`: in-place or agent-only, and covered by checkpoints.
- T3's context-transfer strategies between providers (`t3code/packages/contracts/src/orchestrationV2.ts:146-170`), nested sub-agent rollback, and merging forks back.

## Hard constraints
- Never edit or delete a native session file. Never run a live agent in tests without Zain's OK (AGENTS.md). The fake adapter gets a cut.
- Contract changes go through the integrator: the cut on `TurnRequest`, a fork capability, the rewind and fork commands and events, and the hidden-turn flag.

## Acceptance checklist
- [ ] Rewind folds later turns into one row; Show reveals them read-only (B1, B3).
- [ ] Both confirm choices work; files is disabled with reason when not ready (B2).
- [ ] The next turn starts a forked native session; the old file's bytes are unchanged (B4), per agent: Claude, Codex, OpenCode (pi: files only, B9).
- [ ] Rewind is refused while running; queued messages run after the cut (B5).
- [ ] A warm process is released (B6). Stale `expected` returns `rewind_stale` (B7).
- [ ] Undo rewind restores turns and files (B8).
- [ ] A fork opens on every device with copied history and a seam; its first send forks natively (B10 to B12).
- [ ] Minimap, find and search skip hidden turns (B3). The S20 gates pass.

## Not verified
- No cut was tried live on any agent. That `--fork-session` combines with `--resume-session-at` is from the binary's SDK mapping, not a run. Whether Claude accepts `--session-id` with `--fork-session` (to pick the new id) is unknown.
- Whether Codex `thread/fork` needs `experimentalApi: true`. Codex behaviour past a compaction.
- pi fork from an RPC process launched with `--session-id`. Where OpenCode keeps forked sessions.
