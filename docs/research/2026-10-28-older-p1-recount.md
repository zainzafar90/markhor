# Older P1 recount

2026-10-28. Read-only check of every fix-before-deploy P1 in the debt rows opened before wave 3, against main
@e77124c1. 43 checked: **16 still open, 27 fixed.** "Retained" in the contract-fixes review means the bug
pre-dates that fix, not that it was accepted.

## Still open

| Row | P1 | Evidence |
|---|---|---|
| Live activity line | thought extraction can bypass secret masking (tail cut before masking) | `apps/web/src/transcript/activity-text.ts:77,118` |
| Contract-level fixes | OpenCode runs a steer twice after a 5xx | `adapter-opencode/src/steer-retract.rs:35` |
| | `SteerUnknown` does not fence the session | `server/src/run/run-steer-unknown.rs:30` |
| | a "hung" shared server is killed with live leases | `adapter-opencode/src/server.rs:41,136` |
| | committed denials dropped before the steer (`try_send`) | `server/src/dispatch/active-runs.rs:75` |
| | OpenCode posts the steer after a failed denial | `adapter-opencode/src/approval_drive.rs:50,79` |
| | different Send-now bodies both succeed | `server/src/queue/queue-steer.rs:66,113` |
| | retrying an older saved steer deletes its text | `apps/web/src/steer/steer-replay.ts:78` |
| | Claude recovery stops at the steer | `adapter-claude/src/verdict.rs:112`, `steer-ledger.rs:34` |
| | reconcile-spawned OpenCode server escapes ownership | `adapter-opencode/src/server.rs:148` |
| | shared-process table cannot hold overlapping servers | `server/src/store/store-schema-shared.rs:8` |
| Turn diffs | "so far" reads pile objects into the durable checkpoint store | `checkpoint/checkpoint-turn-diff.rs:111` |
| Project search | git fallback has no thread or file-size bound | `project-search/project-search-args.rs:5` |
| Per-agent hardening | OpenCode reports Interrupted without an interrupt | `adapter-opencode/src/drive.rs:161`, `turn.rs:144` |
| Dictation (wave 3) | P1 3 native capture not tied to the page lifetime | `apps/desktop/src-tauri/src/speech/speech-bridge.rs:26` |
| | P1 4 mic entitlement missing (approved, decision 29) | `apps/desktop/src-tauri/tauri.conf.json:28` |

## Batches (disjoint files)

- **A, adapters:** OpenCode steer 5xx, hung server leases, denial-before-steer, interrupt, Claude recovery ledger.
- **B, server:** steer-unknown fence, ordered decline delivery, Send-now fingerprint, shared-process ownership
  table (schema), turn-diff scratch store, project-search bounds.
- **C, web and desktop:** activity masking, steer replay keeps text, native capture lifetime, mic entitlement.
