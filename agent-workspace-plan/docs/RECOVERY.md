# Recovery and ownership

## Recovery matrix

| Failure | What should survive | Required response |
|---|---|---|
| Browser/desktop closes | Remote runner, native process and committed state | Reopen snapshot + event tail; no new native session |
| SSH/Tailscale disconnects | Remote execution independent of that connection | Show connection loss; record output remotely |
| API restarts | Runner/native process and queue authority | Reconnect API; do not recreate providers |
| Supervisor restarts | Independently managed runners | Discover/reconcile locks and process identity before scheduling |
| Runner/adapter crashes | Committed journal, native files and worktree | Contain old process tree; classify interrupted/unknown; native resume only where valid |
| Provider crashes | Application records and files | Clear failure state; pause queue; offer validated resume/fork |
| Host reboots | Durable disk state, not CPU processes | Start recovery pass before dispatch; no blind rerun |
| Native session missing | UI transcript and workspace | Explicit new-session handoff, never “resumed” |
| Storage fills | Previously committed records | Reject new work; fail safely rather than run unjournaled |
| Provider rate/auth failure | Existing state and queue | Pause, show reason, preserve pending items |

## 1. Recovery is reconciliation, not restart-until-green

Read current run state, native identity, process/service identity, ownership generation, committed command dispatch records and workspace state. Determine whether a native turn is live, finished, absent or unknowable. If live, reattach only through a supported path. If dead, establish that no orphan tool descendants can continue before starting a replacement.

A PID alone is insufficient because it can be reused. Record process start identity, service/unit identity and host boot identity. Heartbeat lateness triggers diagnosis, not takeover. On a single host, kernel-backed locks and contained process trees are preferable to inventing a distributed election system.

## 2. Unknown dispatch

Crash after sending a prompt and before capturing its native turn ID is a critical ambiguity. If the provider supports querying session history/state, reconcile against the expected command/run markers without injecting hidden instructions into the model. If proof is unavailable, mark `dispatch_unknown` and ask the user to choose inspection, a deliberate new turn, or cancellation. Do not assume an empty UI means the native action did not run.

## 3. Unknown side effects

An interrupted shell command may have changed files, created a remote branch or deployed something. Check observed workspace and relevant external state before retry. Not every side effect is safely inspectable. Preserve an `unknown` outcome and explain it when evidence is insufficient.

Application fencing rejects stale queue commands, but cannot stop an orphaned `git push` already in flight. The required boundary is process containment plus verified termination/reattachment. Exactly-once external effects remain out of scope.

## 4. Native resume versus a handoff

Resume preserves the documented native conversation when its session store and compatible environment remain available. It does not reconstruct a running terminal process after reboot. Claude documents that conversation persistence is separate from filesystem checkpointing [S05].

A handoff is a **new native session** containing an explicit recovery brief: original goal; verified completed work; repository/worktree and revision; uncommitted/untracked changes; last known tool; pending approvals; remaining tasks; uncertain outcomes; selected excerpts/artifacts. Link it to the original conversation/binding history. Label the transition in the UI. Do not present handoff text as recovery of private reasoning or lost internal model state.

## 5. Queue restart policy

Committed queued items remain queued. Items never dispatched can become eligible only after the session owner and state are reconciled. Items in `dispatching` or `running` become recovery candidates, not automatic duplicate turns. Default after host reboot is a visible paused queue requiring an explicit continue action. A later auto-resume option needs adapter-specific evidence and remains opt-in.

## 6. Approval recovery

A persisted approval cannot revive a dead SDK callback. Keep its old request visible as interrupted/expired. Only issue a decision against a currently live, verified provider request. Two-client approval races must be tested separately from normal message idempotency.

## 7. Output integrity and gaps

Only committed chunks are replayable. Persist before broadcasting durable events. When a runner restarts, reconcile native persisted history where available and tag recovered chunks with provenance. If native ephemeral output is unavailable, insert an explicit gap marker. Never generate missing tool output from a summary and label it original.

## 8. User-facing actions

Show `Reconnect view` for a client issue; `Inspect run` for uncertain execution; `Resume native session` only when supported; `Create recovery handoff` when native state is gone; and `Stop execution` with a real cancellation lifecycle. Avoid a generic Retry button that may resend an irreversible action.

The diagnostics panel includes environment, binding, native ID, run/command IDs, owner generation, last committed event, provider version, process/service state and error. Secret values are excluded.

## 9. Acceptance before trust

Kill client, gateway, supervisor, runner and provider independently at controlled points. Repeat around acceptance, dispatch, approval, terminal events, projection updates and blob publication. Perform a real host reboot and backup restoration. The product does not pass merely because it restarts without throwing an exception.
