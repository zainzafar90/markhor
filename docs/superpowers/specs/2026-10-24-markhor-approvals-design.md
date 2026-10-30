# Markhor approvals

Status: **approved to build** (Zain, 2026-10-24). It adds to the wave 1, runtime and v2 contracts.
Every *call* here is the integrator's.

## Why

Agents can only run the tools Zain's own settings already allow. Anything else is refused, so real coding
work stalls. Approvals let an agent ask, and let Zain answer from Mac or phone, with one answer winning everywhere.

## Behaviour

- When an agent needs permission, the run stays alive and a pending approval appears in the chat on every device.
- **Allow** or **Deny**. The first answer wins; any later different answer gets 409. *Integrator's call:* no
  "always allow" in this version, so no persistent rules get written into the agents' own config.
- Nobody answering means it waits. **It is never auto-approved.** An adapter's silence watchdog is paused
  while an approval is pending.
- When the run ends for any reason (completed, failed, interrupted, crash, server restart), every pending
  approval becomes `expired`. An expired approval can't be answered.
- Interrupting a run with a pending approval denies it in the agent, then interrupts.
- A conversation with a pending approval shows as `needs_attention`.
- Questions to the user (Claude `AskUserQuestion`, OpenCode `question.asked`) are out of scope. The adapter
  denies them with "Markhor can't answer questions yet", which shows as a failed tool result.

## Adapter boundary (`crates/contract/src/adapter.rs`)

- `AdapterEvent::ApprovalRequested { native_id, tool_name, summary }`.
  - `native_id` is the agent's own request id, unique within the turn.
  - `summary` is a readable preview of the command, file or input, at most 4 KiB.
- `TurnHandle.decisions: mpsc::Sender<ApprovalDecision>`, where
  `ApprovalDecision { native_id, allow: bool }`.
- How each adapter maps it:

| Agent | Request | Allow | Deny |
|---|---|---|---|
| Claude | `--permission-prompt-tool stdio`, then a `can_use_tool` control request | control response allowing it with the original input | control response denying it ("Denied in Markhor") |
| Codex | `item/*/requestApproval` server request | `{"decision":"accept"}` | `{"decision":"decline"}` |
| OpenCode | `permission.asked` event | reply `once` | reply `reject` |

## Wire

- **Events:**
  - `run.approval_requested` with `approval_id, tool_name, summary`. `approval_id` is a server UUIDv7; the envelope carries `run_id` and `command_id`.
  - `run.approval_resolved` with `approval_id, status: allowed | denied | expired`.
- **Block:** `approval { approval_id, tool_name, summary, status: pending | allowed | denied | expired }`,
  `block_id = "apr:{approval_id}"`. It sits in the transcript where the request happened.
- **Endpoint:** `POST /v1/approvals/{approval_id}/decision` with body `{ "decision": "allow" | "deny" }`.

| Reply | When |
|---|---|
| 200 `ApprovalReply { environment_id, approval_id, status }` | First answer, or the same answer again |
| 409 `approval_resolved` | A different answer after it's resolved, or it has expired |
| 404 `not_found` | Unknown approval |

- The server journals the decision and commits **before** passing it to the adapter. If the adapter is gone
  by then, the approval becomes `expired`.

## Tests that matter

- Two devices answer at once: exactly one wins, and both see the same result.
- A server restart with a pending approval: it becomes `expired`, and the run is not resumed.
- A silent agent waiting on an approval is not killed by the watchdog.
- Each adapter: allow, deny, interrupt while pending, and a question auto-denied, all against its fake agent.
- One live, harmless approval per agent: a command outside your allow-list (like `touch markhor-approval-test`) in a
  scratch folder, allowed once.
