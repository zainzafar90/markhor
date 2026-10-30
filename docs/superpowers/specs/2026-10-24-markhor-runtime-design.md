# Markhor wave 1 runtime

Status: **draft**, the second half of the [wave 1 contract](2026-10-24-markhor-contract-design.md).
Same status, owners and rules.

## Adapter boundary (Rust trait in `crates/contract`)

```text
trait Adapter: Send + Sync {
  fn capabilities(&self) -> Capabilities                       /* steer, interrupt */
  fn start_turn(&self, TurnRequest) -> Result<TurnHandle, AdapterError>   /* own process group */
}
TurnHandle { events: mpsc::Receiver<AdapterEvent>, interrupt: watch::Sender<bool> }
```

The event channel delivers events in order and ends with exactly one `Ended { status }`.
*Integrator's call:* sync and object-safe, so the server holds `Arc<dyn Adapter>` without an async-trait crate.

- `TurnRequest`: `run_id, cwd, text, model?, native_session_id, resume: bool`.
- `AdapterEvent`: `SessionStarted { native_session_id, model }`, `TextDelta`, `ReasoningDelta`,
  `ToolCall`, `ToolResult`, `Usage`, `Ended { status: completed | failed | interrupted | unknown, error? }`.
  It's a subset of deesign's `AgentEvent`.
- **Only `Ended` means done.** If the process exits without one, the adapter itself emits `Ended`:
  - `failed` if the prompt never fully reached stdin;
  - `failed` with `error: "agent exited mid-turn"` if any stdout was seen (it started; output is kept);
  - `unknown` if the prompt was written and nothing came back. The server records that as `dispatch_unknown`.
- The adapter kills its whole process group on interrupt and on drop.
- Claude route: `claude -p --input-format stream-json --output-format stream-json --verbose
  --include-partial-messages --permission-mode default`. The user's normal CLI login and settings. No SDK.
  - `--session-id <native_session_id>` until a run has seen `SessionStarted`; `--resume <id>` after that.
  - If stdout's `session_id` differs from the one passed, the turn ends `failed`.
  - *Default to confirm:* with `default` mode and no approvals UI, Claude can run only the tools the user's own
    settings already allow. Anything else is denied and shows as a failed tool result.
- S1 ships a `FakeAdapter` with scriptable delays, crashes and duplicate output, for crash tests.

## Server dispatch order (per conversation)

1. In one transaction: claim the next `queued` command, create `run_id`, write `dispatching`. Commit.
2. Call `start_turn`. Write `run.started` when `SessionStarted` arrives.
3. Journal each adapter event before it goes out on SSE.
4. On `Ended`, write `run.ended` (or `run.dispatch_unknown` for `unknown`), then drain or pause the queue.
5. On boot, every `dispatching` or `running` command without `run.ended` becomes `dispatch_unknown`. Never re-sent.

## Access

`markhor serve` binds `127.0.0.1:7420` by default; `--bind` picks another address (for example a Tailscale IP).
There's no public port in wave 1. The binary also serves the built web UI, so the browser stays on one origin.
CORS is only for an exact list of dev origins (Vite).

One bearer token is generated on first start and stored in a mode-0600 file. On start the server prints
`http://<bind>/#token=…`. The UI moves the token from the URL fragment to `localStorage` and clears the fragment.
Every request, including the event stream, sends `Authorization: Bearer`. The UI reads SSE with `fetch`
and a stream reader, not `EventSource`. Mutating requests are limited to 120/min per token.

## Gates for wave 1 (all must pass)

- Kill the server at each dispatch step with `FakeAdapter`: zero lost accepted sends, zero duplicates, zero auto-resends.
- Drop the network during a send, then retry: exactly one command.
- Two browsers send at once: both accepted, one order, both see the same order.
- Recent page p95 ≤ 100 ms and ≤ 256 KiB on the 50k-message fixture, server side.
- Streamed update p95 ≤ 50 ms from the client receiving the event to it being painted.
- Phone means a phone-sized browser window in wave 1; a real phone comes with the VPS.
- Server ≤ 250 MiB RSS with 5 idle conversations.
- One live Claude turn with a harmless prompt (**needs Zain's OK**): stdout echoes the session ID we passed,
  and `run.ended` matches Claude's result.

## Left to each builder

Internal modules, SQLite schema, UI layout and styling (T3-style, Codex-level polish), test layout,
and anything else these files don't fix, all within ENGINEERING.md.
