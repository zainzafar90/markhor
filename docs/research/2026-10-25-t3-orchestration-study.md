# T3 Code orchestration and mid-chat switching: a code study

> **Verified by Codex (gpt-6.1-sol max), 2026-10-25:** read `2026-10-25-t3-orchestration-study-verify-codex.md` first. It marks every claim confirmed, wrong (with the correct fact) or unverifiable, and lists design corrections. Where they differ, the verify doc wins.

2026-10-25. T3 read at `65731f9` (main, committed 2026-10-03, read-only). GitHub issues read up to 2026-10-25, so
issues and fixes after 10-03 (for example PR #22754, #22841) are **not** in the code read. Paths: `S/` =
`apps/server/src/orchestration-v2/`, `W/` = `apps/web/src/`, `C/` = `packages/contracts/src/`. Sections 3 and the
issue list were read by helper agents and spot-checked; everything else was read here. Issue table and extra
citations: [appendix](2026-10-25-t3-orchestration-study-appendix.md).

**Corrections to our earlier docs.** (a) "T3's orchestrator is 12.5k lines": non-test code is about 40.6k lines in
`S/*.ts`, 38.8k in `S/Adapters`, 8.6k in `apps/server/src/mcp` (wc). (b) "Model picker locked to one provider family
once a thread starts": only when the session lacks `supportsProviderSwitchingViaHandoff`
(`W/components/ChatView.tsx:2055-2058, 2870`); Claude, Codex, Cursor, OpenCode, OpenCode2 and Pi all set it true
(`S/Adapters/ClaudeAdapterV2.ts:182`, `CodexAdapterV2.ts:241`, etc.). (c) The "handoff summary" is not a summary: no
model is called; it is a byte-capped replay of whole transcript items (section 2).

## 1. Orchestration as a whole

V1 is gone; only an importer remains (`S/legacy/LegacyV1ThreadImporter.ts`), plus a one-time 32k-char "imported
history" text (`S/ContextHandoffService.ts:144-203`). V2 is an event-sourced command processor over SQLite.

| Entity | What it is (code) |
|---|---|
| App thread | The chat. Holds the *current* `modelSelection {instanceId, model, options}` and `activeProviderThreadId` (`C/orchestrationV2.ts:357`) |
| Run | One user (or agent/system) message and its root turn. Status `preparing, queued, starting, running, waiting, completed, interrupted, failed, cancelled, rolled_back` (`C/orchestrationV2.ts:446-457`). Each run stores its own `modelSelection` |
| Run attempt | A try of a run: `initial, steering_restart, retry, provider_recovery` (`C/orchestrationV2.ts:565-588`) |
| Execution node | Tree under a run: root turn, message, reasoning, tool call, approval, subagent... (`C/orchestrationV2.ts:590-629`) |
| Provider session | A live agent process or connection (`starting, ready, running, waiting, stopped, error`, `:693-705`) |
| Provider thread | A native conversation (Claude session, Codex thread) bound to an app thread. **One app thread can own several, one per provider instance** (`S/Orchestrator.ts:5408-5411`) |
| Context transfer / handoff | A record of history moved between provider threads or app threads: `fork, provider_handoff, merge_back, subagent_spawn, subagent_result` (`C/orchestrationV2.ts:110-116`; handoff schema `:858-902`) |
| Subagent | Native child (`provider_native`) or T3-spawned child thread (`app_owned`) (`C/orchestrationV2.ts:631-676`) |

**Turn flow, composer to provider and back.**
1. The web client sends `message.dispatch` over the WebSocket (`apps/server/src/ws.ts:1834-1839`).
2. `dispatchWithReceipt` takes a per-thread lock (`S/Orchestrator.ts:9629-9630`; one semaphore per key,
   `S/KeyedSerialExecutor.ts:24`), returns the stored result if the `commandId` was seen (`:9451-9502`).
3. `dispatchMessage` (`S/Orchestrator.ts:4280`, about 2,000 lines) decides steer, queue or start
   (`:4459-4483, 4662-4666`), creates run, attempt, root node, message, and a `provider-turn.start` effect (`:5335`).
4. `EventSink.commitCommand` writes receipt, events, projection rows and outbox effects in one transaction, then
   publishes (`S/EventSink.ts:518-584`). Tables: `orchestration_v2_events`, `_command_receipts`, `_effect_outbox`
   and 18 `_projection_*` tables (`apps/server/src/persistence/Migrations/055_OrchestrationV2.ts`).
5. `EffectWorker` runs the effect (`S/EffectWorker.ts:147-159`) through `ProviderTurnStartService`, which resumes
   or creates the native session, delivers pending handoffs, and starts the turn (`S/ProviderTurnStartService.ts:1089-1215`).
6. Adapter events are normalized by `ProviderEventIngestor` and written back as events.
7. A terminal `run.updated` triggers `handleTerminalRun`: finalize app-owned children, then start the next queued
   run (`S/Orchestrator.ts:9632-9691`).

**Recovery.** On boot, running runs, turns, streaming messages and open items are cancelled, background work is
recorded as lost (`S/ProviderRuntimeRecoveryService.ts:241-244, 380-425, 515-518`), queued runs are held until
`queue.resume` (`:274-275`; `S/Orchestrator.ts:9693-9694`), and a restart continuation may re-prompt the cut-off
run (`S/RestartContinuation.ts:20-24, 113-117`). If a native resume fails, it opens a fresh native session and
replays a full-thread handoff (`S/ProviderTurnStartService.ts:687-733`).

**Terms.** *Handoff* = replaying app-side transcript items into another native thread. *Budget* = how many bytes of
it fit (`S/ContextHandoffBudget.ts:111-138`). *Delivery* = how it gets in: Codex `thread/inject_items`
(`S/Adapters/CodexAdapterV2.ts:5503-5520`, the only `injectHistory`), everyone else as text prepended to the user
message, `<history>\n\nUser message:\n<text>` (`S/ProviderTurnStartService.ts:1168-1177`). Delivery state
`pending -> injected | inline` is persisted before and after, and a `pending` left on the same native thread forces a
fresh native session next time (`S/ContextHandoffDelivery.ts:10, 108-130`; `S/ProviderTurnStartService.ts:659-691`).

## 2. Mid-chat switching

**Decision.** `ProviderSwitchService.plan` (`S/ProviderSwitchService.ts:69-206`) feeds
`decideProviderSessionTransition` (`S/ProviderSessionTransitionPolicy.ts:34-96`):

| Change | Transition | What happens |
|---|---|---|
| Model or options, same instance | `switch_model_in_session` (every adapter says `apply_on_next_turn`, `S/ProviderSelectionTransition.ts:19-21`; ACP rejects without a model-switch capability, `:24-37`) | Same native thread, no handoff. Codex sends `model` and effort on each `turn/start` (`buildCodexTurnStartParams`, `CodexAdapterV2.ts`). Claude **closes the process and reopens it with resume** when the selection key changes (`ClaudeAdapterV2.ts:6882-6957`), refusing while background agents or shells run (`:6903-6910`). The SDK's `setModel` is wrapped but never called (`:668`) |
| Same driver, other instance (another account) with the same continuation key | `restart_and_resume` | Same native transcript resumed under the new instance (`S/Orchestrator.ts:1307-1320, 4991-5010`) |
| Other driver (Claude to Codex) or no live session | `create_with_handoff` | Live sessions of other instances are detached (`S/ProviderSwitchService.ts:194-196`; `S/Orchestrator.ts:3179-3256`). The target's **old** provider thread, if any, is reused (`S/Orchestrator.ts:5408-5411`) |

**Which history is carried** (cross-provider only):
- Runs: `completed, failed, interrupted` only (`S/Orchestrator.ts:695-697`). If the target provider thread already
  exists: only runs after the last one it saw (`delta_since_target_last_seen`); if not: all of them
  (`full_thread_summary`) (`S/Orchestrator.ts:5555-5636`; queued-run path `:1341-1438`).
- Items kept (`historicalMessage`, `S/ContextHandoffBudget.ts:140-181`): user and assistant text, commands with
  **full output** and exit code, errors, interrupt results, plans, and file changes as the file name only. Dropped:
  reasoning, other tool calls (MCP, web, edits' contents), todos, subagent items. Attachments are not replayed (the
  wrapper says so, `:239`); current attachments reserve 8,192 (image) or 4,096 bytes each (`:94-105`).
- Selection: latest user message, latest assistant message, first user message, then newest-first until full; an
  item that doesn't fit is dropped whole (`:256-261`). The text says "omitted N items" and tells the model to page the
  rest with the `t3_thread_read` MCP tool (`:272-282`).
- Budget, twice. At prepare time: `T3CODE_CONTEXT_HANDOFF_TOKEN_CAP`, default 16,000, clamped 1,024-64,000
  (`:14-19`). At delivery: `min(cap, 64000, window - native - current - max(16000, window/4))`, with window defaulting
  to 128k and **one byte counted as one token** (`:107-138`). Native occupancy is the provider's last reported usage,
  else a byte sum of the transcript (`S/ProviderTurnStartService.ts:1033-1062`). If even the wrapper can't fit: hard
  error "Insufficient context allowance..." and the turn does not start (`S/ContextHandoffDelivery.ts:73-76, 144-151`).
- Net: a long Claude thread switched to a fresh Codex thread carries at most ~16 KB of whole items by default
  (roughly 4-5k real tokens).

**What the user sees.** A "Context handoff" divider with from/to agents (`W/components/chat/V2LifecycleRow.tsx:121-131`;
item built at `S/Orchestrator.ts:1565-1605`) whose detail is the rendered history (`W/components/chat/MessagesTimeline.tsx:2716-2724`).
No pre-send size or cost notice was found in the picker handler (`W/components/ChatView.tsx:10000-10030`); #23086
says the same.

**Native sessions and cost.** Each provider keeps its own native conversation inside one app thread, so switching
back resumes the target's old transcript plus a delta: context can jump (122k to 554k with a full cache write,
#23086) or overflow (#22636). History is appended to the user turn, not the system prompt, so a resumed target keeps
its cached prefix; a fresh target pays one cache write for the brief. That a model change misses the prompt cache is a
provider property, not T3 code; T3's Claude path also restarts the CLI process for it.

## 3. Multi-agent features (helper-read, spot-checked)

| Feature | Code | From the UI |
|---|---|---|
| Native subagent mirror | Child threads with `creationSource:"provider"`, read-only (`S/SubagentProjection.ts:41-84`; `C/orchestrationV2.ts:440`; dispatch refuses messages, `S/Orchestrator.ts:9294-9310`) | Passive: grouped in timeline, "Lineage" panel, "Open parent" bar |
| Delegation over MCP | 15 tools incl. `delegate_task, task_status, task_cancel, t3_thread_send/wait` (`apps/server/src/mcp/toolkits/orchestrator/tools.ts:240`); child thread on any provider, result delivered back as a wake message (`S/Orchestrator.ts:6282, 8438-8711`) | None: the model calls the tools, prompted by `apps/server/src/provider/T3OrchestrationInstructions.ts:9-11` |
| Fork / merge back | Copies thread metadata, not items; first turn uses native fork if same provider, else a full-thread handoff (`S/ThreadForkService.ts:79-137`; `S/Orchestrator.ts:5447-5553`); merge-back sends a 240-char-per-item delta (`S/ContextHandoffService.ts:96-142`) | "Fork from this response" on messages; "Merge back" in Lineage |
| Review | Only a diff viewer (`apps/server/src/review/ReviewService.ts`); "review rounds" are prompt advice to call `delegate_task` again (`T3OrchestrationInstructions.ts:11`). Agent review: not found in code | Diff panel |
| Scheduled tasks | Launch or message a thread on a timer, 60 s minimum (`apps/server/src/scheduledTasks/ScheduledTaskService.ts:464-599`) | Settings and per-thread Automations panel |

No cap on delegation fan-out or depth was found; a retried `delegate_task` without `clientRequestId` gets a random key
and spawns a duplicate (`apps/server/src/mcp/OrchestratorMcpService.ts:1003-1006`).

## 4. Quirks and bugs

| Quirk | Code evidence | Issues |
|---|---|---|
| One app thread, many native threads; switching back resumes a stale, larger one | `S/Orchestrator.ts:5408-5411`; `S/ProviderSwitchService.ts:175-185` | #23086, #22636, #20166 |
| Bytes counted as tokens; usage totals taken as occupancy; refuse instead of trim | `S/ContextHandoffBudget.ts:107-138`; `S/ContextHandoffDelivery.ts:73-76` | #23142, #22407, #22637, #12929 |
| Whole command output replayed; big items crowd the budget | `S/ContextHandoffBudget.ts:149-155` | #23820 |
| Pending-delivery marker forces a fresh session, then the budget refuses: wedged thread | `S/ProviderTurnStartService.ts:659-691` | #22198, #15997 |
| Cross-provider switch detaches sessions with no active-run check (none in `dispatchThreadMutation`, `S/Orchestrator.ts:2281-3256`) | `S/ProviderSwitchService.ts:194-196` | #22748 (fixed later by #22754) |
| Model lives on thread **and** on each queued run; late runs flip it back | `S/Orchestrator.ts:1286-1303, 1637-1655` | #22457, #22577, #17164 |
| Claude model change = process restart (Stop = kill and resume per #10955; Stop path not traced) | `ClaudeAdapterV2.ts:6912-6957` | #10955 |
| Merged handoffs: array order is used as recency, so an older handoff can rank newer (likely cause) | `S/ContextHandoffDelivery.ts:49-56`; `S/ContextHandoffBudget.ts:261` | #21704 |
| Delegation: no caps, random idempotency key, blocking waits, results lost, prompts that push `delegate_task` | `OrchestratorMcpService.ts:1003, 1407`; instructions `:9` | #23525, #16184, #11168, #24327, #21772 |
| Recovery storms and orphans | `S/ProviderRuntimeRecoveryService.ts`; `S/RestartContinuation.ts` | #24059, #24222, #15197, #22422 |
| Size: 2,000-line `dispatchMessage`, 10k-line `Orchestrator.ts`, 6k-line `ProjectionStore.ts` | wc | n/a |

## 5. Markhor today (helper-read, spot-checked)

- Agent fixed per chat: `harness` is NOT NULL with a CHECK (`crates/server/src/store/store-schema.rs:43`); nothing
  changes it. The Phase 5 spec makes in-chat provider switching a non-goal
  (`docs/superpowers/specs/2026-10-25-markhor-phase5-delegation-design.md:23`).
- Model: per-chat `default_model`, changeable any time (`crates/server/src/conversation/conversation-settings.rs:83-140`),
  frozen per command at submit into the settings snapshot (`crates/server/src/command/command-submit.rs:128-135`).
  The reply sets `uncached_reread` after the first turn (`conversation-settings.rs:136`), but no web component shows
  it (only `apps/web/src/contract/chat-settings-contract.ts` and the mock read it).
- Model change keeps the native session on every adapter: Claude `--resume` plus `--model`, with "default" forced on
  resume (`crates/adapter-claude/src/model-arg.rs:6-16`); Codex `thread/resume` with model on `turn/start`
  (`crates/adapter-codex/src/wire.rs:103-135`); OpenCode `set_model` on resume (`crates/adapter-opencode/src/setup.rs:35-60`).
- No effort setting stored. No handoff in the product; the bench's `handoff` arm pastes the planner's text into a new
  chat (`tools/agent-bench/src/run-arms.ts:46-56`). Picker: `apps/web/src/models/model-picker.tsx`, `use-chat-model.ts`.

## 6. A lite design for Markhor

**Same agent, new model (S).** Keep what exists: per-chat default, frozen per turn, native session kept. Add: (1) show
`uncached_reread` as one line when the model changes after the first turn; (2) show each queued turn's frozen model
so a queued message never silently runs on a model the user left (T3 #22457, #22577); (3) optional per-chat effort
stored and frozen the same way as the model.

**Another agent (M): "Continue in <agent>".** Keep one agent per chat (no schema change, matches the spec):
1. Allowed only when the chat is idle (no running turn, empty queue), so no session is killed mid-turn (#22748).
2. Markhor builds a brief from its own journal: first user message, then newest user and final assistant texts until a
   fixed character cap (say 24k chars), whole items only, "N of M messages carried" stated, plus `git diff --stat` of
   the folder and attachment file names. No tool output, no reasoning (#23820). No token estimation, no refusal:
   the target is a fresh session with nothing in it, so the brief always fits (#23142, #22407, #22636).
3. A new chat on the target agent, same folder, with the brief **prefilled in the composer** for the user to read
   and edit, then sent as an ordinary first message. Visible, no hidden injection, no delivery state machine
   (#22198), and the cache cost is one write of a brief the user can see.
4. The source chat shows "Continued in <chat>" and takes no new turns, so two agents never edit one folder at once.
   Switching back is another "Continue in", a fresh session again: never resume an old native session (#23086).

**Orchestration worth having.** None beyond the above now. If the Phase 5 delegation pilot ships, take only its own
spec's anti-goals plus: a durable idempotency key required from the caller, a depth limit of 1, a per-chat child cap,
and children stopped when the parent is archived.

**Drop as bloat:** several native threads per chat and delta tracking (source of the switch-back bugs); dual
budgets and byte-as-token math; Codex `inject_items`; the `pending/injected/inline` delivery ledger; account-overlay
`restart_and_resume`; fork and merge-back; MCP thread tools (`t3_thread_send/wait`); scheduled agent wakes; restart
continuations that re-prompt automatically. Each adds state that has to survive crashes, which is where T3's bugs are.

**Effort:** same-agent notices and frozen model on queued turns S; effort setting S; "Continue in <agent>" M
(brief builder, link columns, two UI states); delegation hardening, if built, L.
