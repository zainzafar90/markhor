# Markhor recovery contract (phase 1)

Status: **approved to build** (roadmap phase 1, 2026-10-24). Adds to the wave 1, runtime, v2 and approvals contracts.

## Why

A crash must never run work twice, never show unfinished work as done, and never leave an agent running that
nobody owns. Today a server crash leaves "outcome unknown" for the user to settle by hand, and on a Mac a
`kill -9` of the server leaves the agent process running (no destructor runs on SIGKILL).

## States (unchanged names, now all reachable from evidence)

| Server state | Meaning |
|---|---|
| `queued` | Accepted and durable |
| `dispatching` | The server asked the adapter to start it |
| `running` | The agent confirmed it started (`SessionStarted`) |
| `completed` / `failed` / `interrupted` | The agent's own end, or reconciled from its history |
| `dispatch_unknown` | Still undecidable after reconciliation; the user decides. **Never re-sent automatically** |

## 1. Owned processes

- `TurnHandle.process_group: Option<u32>` is the agent's process group (its leader's pid).
  OpenCode reports its shared server's group.
- Right after `start_turn` returns, the server stores `(run_id, process_group, start_marker)` in the same
  transaction that moves the run to `dispatching`. `start_marker` is the process start time read by the server
  (`/proc/<pid>/stat` on Linux, `ps -o lstart= -p` on macOS).
- **On boot, before anything else:** for every stored group of a run without an end, if a process with that pid
  exists **and** its start marker matches, SIGTERM the group, wait 3 s, SIGKILL it. A marker mismatch means the
  pid was reused: leave that process alone. A run's record is cleared when it ends.
- Known window: a crash between spawn and that commit leaves an unrecorded process. systemd's
  `KillMode=control-group` covers it on the VPS. It is documented, not hidden.

## 2. Reconciliation from the agent's own history

New adapter method (object-safe, default answers `Unknown("not supported")`):

```text
fn reconcile(&self, ReconcileRequest) -> Result<oneshot::Receiver<Reconciled>, AdapterError>
ReconcileRequest { native_session_id, cwd, prompt, dispatched_at (RFC 3339), resume }
Reconciled = NotStarted { evidence } | Completed { evidence, text? } | Interrupted { evidence } | Unknown { reason }
```

- **Read-only.** It never starts a turn, sends a prompt or changes the session. Timeout 30 s → `Unknown`.
- It looks for **our prompt text** in the native history at or after `dispatched_at`, minus 5 s of clock slack:
  - missing → `NotStarted`;
  - present and followed by a finished agent turn → `Completed`;
  - present without a finish → `Interrupted`.
- Per agent:
  - **Claude:** read `<CLAUDE_CONFIG_DIR or ~/.claude>/projects/*/<session>.jsonl`. A missing file on a first turn means `NotStarted`.
  - **Codex:** `codex app-server`, then `thread/read` or `thread/turns/list` for the thread, read-only. Never `thread/resume`.
  - **OpenCode:** the session message list.
- Anything unparseable or ambiguous → `Unknown`. Ambiguous includes two identical prompts in the window.

## 3. Boot order and events

1. Kill verified leftover groups (section 1).
2. Mark unfinished runs `dispatch_unknown` (as today), journaling `run.dispatch_unknown`.
3. For each, if its harness is enabled, reconcile and journal **`run.reconciled`** with
   `{ outcome: not_started | completed | interrupted | unknown, evidence }`, then apply it:

| Outcome | Command | Block |
|---|---|---|
| `not_started` | `failed` | `run_status` failed, error "never reached the agent (checked its history)" |
| `completed` | `completed` | the recovered `text`, if any, as an assistant block marked recovered; then `run_status` completed |
| `interrupted` | `interrupted` | `run_status` interrupted |
| `unknown` | stays `dispatch_unknown` | unchanged; the user decides as today |

4. Queues touched by recovery stay **paused** with reason "recovered after restart". The user resumes.
   Nothing is re-sent automatically, ever.

## 4. Rebuildable projections

`markhor rebuild [--data-dir D]` (offline; takes the folder lock) rebuilds blocks, conversation summaries, command
states, approvals and the search index from the journal plus blobs. Test: after a scripted workload, every page,
summary and search result is identical before and after a rebuild.

## 5. Tests that matter

- A real-binary `kill -9` with a fake Claude, a fake Codex and a fake OpenCode mid-turn: after restart, the leftover
  agent group is gone, and the run ends in the outcome its fake history implies.
- A reused pid (marker mismatch) is not killed.
- Each adapter's reconcile has tests for not started, completed, interrupted, unknown and a duplicate prompt,
  against its fake history.
- Rebuild parity.
- The web UI shows reconciled outcomes and offers *Send again* on `not_started`.
