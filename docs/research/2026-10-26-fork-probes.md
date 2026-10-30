# Fork probes (live)

2026-10-26. Approved by Zain (wave 3 decision 4). Run on this Mac in throwaway folders under
`/private/tmp/claude-501/fork-probes/` (not git folders: the fork does not need git). Claude Code 2.1.310,
codex-cli 0.164.0. Prompts were "Reply OK", "Reply TWO" and one question about earlier messages.
Prompts used: 7 of 12 (Claude 4, Codex 3). One more Claude call was refused before any prompt.
No credentials were read. OpenCode and pi were not run (see the end).

## Claude

| Question | Result |
| --- | --- |
| `--resume S --fork-session --resume-session-at <assistant uuid of turn 1>` | Works. A new session file appears, the old file's SHA-1 is unchanged, and the fork has no memory of turn 2 ("Reply TWO" is absent from the new file). |
| Cut at the `parentUuid` of turn 2's user entry | Works. That entry was a `system` entry (turn duration), whose parent was an `attachment`, whose parent was the assistant. A cut at the `system` uuid dropped turn 2 as well. |
| `--session-id NEW` together with `--fork-session` | Accepted. The fork took exactly `NEW`. So Markhor can pick the id and know it before `SessionStarted`. |
| Unknown cut uuid | Exits before any prompt: `No message found with message.uuid of: <uuid>`. |
| `--resume-drops-turn <wrong run uuid>` | Exits before any prompt: `Resume rejected by --resume-drops-turn: ... range does not start with the declared turn prompt`. The guard works. Not tried: the right uuid, and a range holding a steer. |
| Transcript shape | User entries have a `uuid` and `parentUuid`. Between turns come `attachment`, `system`, `queue-operation`, `last-prompt` and other lines, some without a uuid. The parent of a user entry is not always an assistant entry. |

Build choice: the cut is the nearest ancestor of the dropped prompt that is an assistant, user or system entry
(`crates/adapter-claude/src/cut.rs`). Both kinds were proven to work.

## Codex

| Question | Result |
| --- | --- |
| `thread/fork {threadId, lastTurnId}` with `experimentalApi: false` | Works. No experimental flag is needed. The result holds `thread.id` (new), `forkedFromId` (the source) and the model. |
| Cut semantics | `lastTurnId` is inclusive. A fork at turn 1 of 2 had no "Reply TWO" in its rollout file; the source rollout still has it. The forked thread keeps the copied turns' own ids. |
| Source thread | Untouched (its rollout still has both turns). |
| `thread/turns/list` | Newest first. Each turn lists items; a `userMessage` item has `clientId` (null here, because the probe did not send `clientUserMessageId`; Markhor does). |
| `thread/fork` params | From `codex app-server generate-json-schema`: `threadId`, `lastTurnId`, `cwd`, `model`, `excludeTurns` and more. |

Build choice: store the native turn id per run from the `turn/start` reply (`AdapterEvent::NativeTurn`). For runs from
before this change, find the kept turn with `thread/turns/list` by `clientId` = run id.

## OpenCode and pi

Not tested. OpenCode's default model is refused upstream and pi's key is invalid on this Mac, as expected.
OpenCode is built from the spec and T3's adapter (`POST /api/session/:id/fork {before}`, cut exclusive at the
dropped turn's own message id), against a fake server. pi has no fork in Markhor yet (capability off, rewind chat off,
files only).

## Left behind

Native sessions from the probes stay in Zain's agent history (not deleted by us):
Claude `11111111-1111-4111-8111-111111111111`, `ad971698-2f17-466a-a619-5a65131056f4`,
`22222222-2222-4222-8222-222222222222` (folder `/private/tmp/claude-501/fork-probes/claude`); Codex threads
`01a17496-8d74-7be3-86a4-b112635e9cf4` and its fork `01a17496-b3f8-75b3-a1e9-70ea5a49c0ad`.
