# Codex adapter corner cases: appendix

Companion to [the main audit](2026-10-25-codex-adapter-corner-cases.md). Same path shorthands
(`A2`, `CP`, `PR`, `TS`, `ZM`, `ZN`, `ZS`, bare Markhor paths under `crates/adapter-codex/src/`,
`srv/` for `crates/server/src/`).

## Low-severity cases

| Case | What happens | T3 | Zeron | Markhor | Approach |
| --- | --- | --- | --- | --- | --- |
| Legacy v1 approvals | Older or v1 paths send `execCommandApproval` / `applyPatchApproval` | handled, `approved_for_session` / `abort` `A2:5416`, `A2:5486`, `A2:565-578` | -32601 `ZM:2592-2598` | -32601 `approval.rs:39-47` | Leave; only matters on old CLIs, which the version gate should refuse |
| `cancel` decision | Deny and stop the turn in one answer | `cancel` -> `abort` `A2:576-577` | n/a | accept/decline only `approval.rs:51-55` | Add with "always allow" if the card grows a menu |
| Several callbacks per item | zsh-exec-bridge sends many approvals with one `itemId`, distinct `approvalId` | keys by `approvalId ?? itemId` `A2:5145` | n/a | pending keyed by RPC id (fine), but denial marks the whole item `normalize-items.rs:14-26` | Key the denied set by RPC id, not item id |
| Exec-policy / network amendments | `proposedExecpolicyAmendment`, `proposedNetworkPolicyAmendments` | not used | not used | not used | Skip until "always allow this command" is wanted |
| Input images | `localImage` items on `turn/start` | `A2:3152-3205` | attachments on `RunRequest` | text only `wire.rs:128-133` | Add when `TurnRequest` gets attachments |
| Other item types | `collabAgentToolCall`, `dynamicToolCall`, `imageView`, `imageGeneration`, review mode | full projection | review text, compaction text `ZM:1806-1813` | ignored `items.rs:27-37` | Map `imageGeneration` / review text when the UI can show them |
| Compaction progress | Long compaction looks like silence | running item on `item/started` `A2:4613-4665`, `A2:4705-4712` | text on completion `ZM:1806-1813` | event on completion only `normalize-items.rs:53-55` | Emit a "compacting" status on `item/started` |
| Command output streaming | Output only appears at the end | `item/commandExecution/outputDelta` `A2:4272` | opted out `ZM:894-898` | not streamed | Keep it that way and opt out (main doc) |
| Reasoning summary parts | Parts run together | n/a | `summaryPartAdded` `ZM:1759-1767` | ignored `normalize.rs:79-84` | Paragraph break on `summaryPartAdded` once summaries are on |
| Sub-agents when on | Child items hidden, child usage unknown, approvals unattributed | lineage interrupt `A2:6857-6960`, `thread/closed` `A2:4668-4695` | explicit child routing table `ZN:825-900`, ownership `crates/harness/src/codex/subagents.rs:1-60` | off by default `srv/conversation/conversation-settings.rs:25-28`; children dropped `normalize.rs:57-66` | Before turning it on: route by child thread id, and never park while a child runs |
| Model rerouted | Codex swaps the model mid-thread | `model/rerouted`, `thread/settings/updated` `A2:4421-4431` | ignored | model from `thread/start` reply only `session.rs:173-176` | Update the reported model on `model/rerouted` |
| Model list cursor | Empty or repeating `nextCursor` | n/a | `seen_cursors`, empty means end `ZM:305-340` | loops 20 pages, then errors `model-list.rs:26-35` | Treat `""` as end; stop on a repeated cursor |
| Catalog fallback | Discovery fails | cached catalog `CP:425-438` | static fallback `ZM:678-689` | probe error | Server can keep the last good list |
| `CODEX_HOME` with `~` | Spawn passes a literal `~` | expands it `CP:468-477` | n/a | env passed through | Expand `~` if Markhor ever sets `CODEX_HOME` |
| Originator env | Pre-initialize refresh overwrites shared `models_cache.json` | `CODEX_INTERNAL_ORIGINATOR_OVERRIDE` `CP:440-446` | n/a | none | Set it at spawn; cheap |
| String or float response ids | Valid JSON-RPC, never matched | string ids kept `PR:286-303` | `response_id` tolerant `crates/harness/src/jsonrpc.rs:293-306` | `as_u64` `wire.rs:46`; stalls to handshake timeout | Accept `"5"` and `5.0` |
| Background terminals on interrupt | Commands survive a turn stop | `thread/backgroundTerminals/terminate` `A2:7135-7165` | prunes via list `ZM:2355-2391` | group kill covers it `interrupt.rs:36-45` | Fine while interrupt ends the process; revisit if interrupt keeps it warm |
| Config edits while warm | `config.toml`, `AGENTS.md`, MCP list read once at spawn | shared server, same issue | binary/credential only | same | Optional: config file mtime in the warm fingerprint |
| MCP startup failures | A broken MCP server is silent | `mcpServerStatus/list` | n/a | `mcpServer/startupStatus/updated` ignored | Log failed servers; show one notice per turn |
| Skills, `/review`, fork, rollback, service tier, titles | Product features on the same wire | `skills/list` `CP:538`; fork/rollback `A2:991-1074`; tier `apps/server/src/codexModelOptions.ts:6-14` | `/review` `ZM:699-712`; tier `ZM:364-410`; ephemeral title thread `ZM:1285-1310` | none | Product choices, not corner cases |
| Delta coalescing | Many tiny deltas | 50 ms flush `A2:209-211` | none | none | Server-side if it ever matters |

## Where Markhor already matches or beats both

- Whole process group dies, with SIGTERM then SIGKILL escalation (`launch.rs:98-131`,
  `interrupt.rs:36-45`).
- Pending approvals and questions are answered before `turn/interrupt`, which Codex needs
  (`approval_pending.rs:79-84`).
- The silence watchdog pauses while an approval or question waits on a person (`drive.rs:154`).
- `serverRequest/resolved` is handled before the other-thread filter (`messages.rs:90-92`). Zeron
  cites a T3 bug where swallowing it left approvals stuck (`ZN:838-845`).
- Permission approvals grant exactly what was asked, for this turn only (`approval.rs:57-73`),
  same as Zeron (`ZM:2584-2591`).
- Secret questions are refused instead of stored in plain text (`question.rs:35-44`).
- Writes into read-only reference folders are denied before asking (`approval_reference.rs`).
- Resetting the model to Default on a resumed thread reads `config/read`, then the `model/list`
  default (`session.rs:112-157`). Neither reference handles this.
- Crash recovery reads the thread with `thread/read` and gives a verdict (`reconcile.rs`,
  `reconcile_history.rs`). T3 re-runs with "Continue where you left off"; Zeron resumes. Markhor's
  verdict approach is sound once the prompt matching in the main doc is fixed.
- Usage splits cached input from fresh input and reports per-turn deltas on warm turns
  (`usage.rs:14-64`).

## To check live before building

1. Does `codex app-server --disable multi_agent_v2` fail on a CLI that lacks that feature?
2. Does `optOutNotificationMethods` require `experimentalApi: true`? T3 and Zeron always set both.
3. Does `approvalsReviewer: "auto_review"` (sent with `experimentalApi: false`) work on the
   minimum version Markhor picks? Same question for `item/tool/requestUserInput`.
4. How fast does a parked process's unread stdout fill in practice (limit updates, background
   command output with no opt-out)? A dev server started by the agent is the likely worst case.
5. Does `turn/interrupt` sent between the `turn/start` reply and `turn/started` still fail on
   0.164 the way Zeron saw on 0.159.3?
