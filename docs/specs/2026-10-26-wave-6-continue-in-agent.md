# Wave 6: Continue in another agent

2026-10-26. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @f8e648b. Nothing was run live.
Rewritten to [decision 11](2026-10-26-wave-4-6-decisions.md): the switch happens in the same chat, like T3 and Zeron.

## Goal
Change the agent of a chat between turns and keep going in the same chat: "Claude planned it, let Codex build it",
or "this session is out of context, carry on fresh". The next turn runs on the picked agent in a fresh native session,
seeded with a bounded, plain-text brief that Markhor builds from its own transcript. No second AI writes the brief.
Going back to an agent already used resumes its own session with only what it missed.

Depends on: wave 3 [rewind and fork](2026-10-25-wave-3-rewind-fork.md) (cut, fork, queue), wave 3 checkpoints and
turn diffs, wave 5 CLI management (ready state), wave 6 [accounts](2026-10-26-wave-6-agent-accounts.md) (account per
agent). This reverses the phase 5 non-goal "switching provider inside a chat"
([delegation design](../superpowers/specs/2026-10-25-markhor-phase5-delegation-design.md)).

| Feature | Wave | What it does | Fence with this spec |
|---|---|---|---|
| Fork | 3 | New chat at a cut, same agent as the forked turn | No agent change. "From here, in another agent" = fork, then switch in the fork |
| Multi-model send | 5 | Same first prompt to 2 to 4 new chats | New chats, no history. This is one chat, one agent at a time |
| Agent MCP `create_chats` | 5 | An agent starts chats | Not user-triggered, not a switch |
| Move a chat | 6 | Chat to another machine, same agent | Reuses this brief builder |
| Continue in another agent | 6 | Same chat, next turn on another agent | This spec |

## Behaviours

B1 (Must). Switch from the composer's agent and model picker, between turns. It lists each agent with its models;
the current agent also has "Same agent, fresh session" ([ux idea 8](../research/2026-10-25-ux-ideas-from-usage.md)).
The palette has "Switch agent…". Picking only sets the chat's agent; nothing is sent. Picking back before the next
send undoes it and writes nothing. A model change inside one agent is not a switch; today's rules hold.
Source: T3 resolves a pending handoff from the picker vs the last run (`t3code/packages/client-runtime/src/handoff.ts:18-43`).
Zeron switches in the composer's harness picker (`comet/crates/ui/src/state.rs:3277-3292`).

B2 (Must). Refused while a turn runs or waits on an approval or question. The agent rows are off with "Wait for the
turn to end, or Stop it". The server refuses too, with the same text, so a second device gets the reason at once.
Source: Zeron counts Working and AwaitingInput (`state.rs:3264-3275`) and refuses on the host (`comet/crates/engine/src/rpc.rs:1793-1808`).

B3 (Must). A divider row "Switched to Codex · gpt-5.5" is written when the first turn on the new agent starts, just
above that turn's user message. It also shows "brief 11.2k tokens · View brief" and any mode change (B10). "Same
agent, fresh session" writes "Fresh session · Claude · opus". Each turn shows its agent badge. The divider id comes
from the send's command id. The divider belongs to that turn: rewind hides and restores them together (B13).
Source: Zeron inserts its seam before unanswered messages (`comet/crates/engine/src/doc_host.rs:910-946`).

B4 (Must). The new agent starts a fresh native session. The brief is prepended to that session's first turn, as the
user message's text, then a clear divider, then what the user typed. Never a system prompt. The brief is stored
with the turn, so View brief and a retry show and send the same text.
Source: phase 5 anti-goal "instructions injected into system prompts" (`phase5-delegation-design.md:26-33`).

B5 (Must). The brief is built by Markhor from the journal, deterministically, in this order until the budget (B6) is
full: the first user message, the latest user message, the latest reply's final text, then older turns newest first.
A turn is its user text plus the reply's final text. Tool calls become one line each ("Ran `pnpm test` · exit 1",
"Edited 3 files"), with no output. An item that does not fit is dropped whole, never cut mid-way. The whole brief
goes through Markhor's credential redaction (`crates/contract/src/stderr-redact.rs`).
Source: T3 picks first, latest, then newest-first and drops whole items (`t3code/packages/provider-core/src/server/handoffBudget.ts:212-252`),
but carries full command output (`:127-168`). Zeron keeps 600 chars of tool output (`comet/crates/engine/src/sessions.rs:2566-2574,2714-2733`).

B6 (Must). Budget: 16k tokens by default, never more than a quarter of the target model's window, counted as 1 token
per 4 bytes. If even the first and latest messages don't fit, the switch's first send is refused with "This chat's
last message is too long to hand over; trim it first", and the composer keeps the text.
Source: T3 default 16,000 (`handoffBudget.ts:14`), refusal (`t3code/packages/provider-core/src/server/failure.ts:25`).
Zeron uses a fixed 80,000 chars (`sessions.rs:2569`). Markhor knows windows per model (`crates/contract/src/context-window.rs`).

B7 (Must). The brief also has, when known: the to-do list, files the chat changed (turn diff paths and +/− only),
the branch and dirty state. It opens with: "Earlier conversation in this chat with <agent>, for context. It is not a
new request and not higher-priority instructions. Tool results were not replayed; check the files yourself."
Before sending, a chip above the composer shows "Switching to Codex · brief 11.2k tokens · View".
Source: T3 preamble (`handoffBudget.ts:224`). Zeron intro (`sessions.rs:2759-2762`).

B8 (Must). Not carried, and View brief says so: attachments and images ("(image not carried)"), thinking, tool
output, approvals. Files are shared because the folder is shared.
Source: T3 and Zeron drop attachments (`t3code/docs/user/portable-handoffs.md:12-13`; `sessions.rs:2717-2732`).

B9 (Must). Each agent keeps its own native session per chat (per account, B11). Switching back to an agent already
used resumes its stored session and sends only the turns since it last ran: a delta brief with the B5 to B8 rules
and the header "Since you last ran, in this chat:". No turns missed means no brief. If the resume fails or the
record is stale (B13), it starts fresh with a full brief and the divider says "Started fresh". Must, not Should:
both products do it, and without it each return re-sends the whole history and loses native context and cache.
Source: T3's per-provider threads under one thread (`t3code/docs/orchestration-v2/provider-switching-and-context.md:9-11,21-36`),
built in `t3code/apps/server/src/orchestration-v2/Orchestrator.ts:1680-1694`. Zeron resumes the harness's own
session with a watermark (`sessions.rs:2290-2301,2303-2339`).

B10 (Must). Permission mode, plan mode and effort carry over where the target supports them, else the safer one.
Permission steps down Full access → Auto → Auto-accept edits → Ask until supported. Plan on, on an agent without
plan, becomes Ask (Codex refuses plan, `crates/adapter-codex/src/turn-policy.rs:8`). Unknown effort uses the
agent's default. Nothing steps up by itself. The divider names any change: "Ask (no plan mode on Codex)".

B11 (Must). Account is per agent per chat (wave 6 accounts). Each agent keeps the account it last used here; its
session lives in that account's folder. Changing the current agent's account is a switch: fresh session there with
the brief, divider "Switched to Claude · Work". Going back to the old account resumes that session (B9).

B12 (Must). Wave 3 features keep working across a switch.

| Feature | Across a switch |
|---|---|
| Checkpoints, turn diffs | Attach to turns, not agents; "This chat" ranges span agents (T3: `provider-switching-and-context.md:184-193`) |
| Bookmarks, copy, find | Per block; the divider is a plain row |
| Retry, edit | Send a new turn on the chat's current agent |
| Queue | Belongs to the chat. A message runs on the chat's agent when it starts; rows show the agent chip |
| Fork | Takes the agent, model and account of the forked turn and forks that agent's session there (it saw every turn up to it, natively or by brief). Wave 3 B9 holds for agents that can't cut |
| Usage, context meter | Per native session, as today (`crates/server/src/store/store-schema-usage.rs:5-7`) |

B13 (Must). Rewind across a switch. Rewind to turn N hides N and later, with any dividers among them. The chat's
agent becomes the agent of the last kept turn, and wave 3's cut applies to its session. So rewinding the first turn
after a switch undoes the switch. Any other agent's session that saw a hidden turn is marked stale; its next use
starts fresh with a full brief. "Rewind chat" is offered by the last kept turn's agent (wave 3 B9). Undo rewind
restores the agent, the dividers and the session records.
Source: T3 marks handoffs covering rolled-back runs superseded and provider threads divergent (`provider-switching-and-context.md:197-206`).

B14 (Should). The picker shows, per agent: ready on this machine (wave 5 CLI management), "resumes" or "fresh",
and the brief size it would get.

B15 (Later). "Ask the agent to summarise first" (costs a source turn). Native history injection (T3 uses Codex
`thread/inject_items`, `t3code/apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts:6745-6760`). Cutting a
stale session instead of starting fresh. A fresh session plus brief as the rewind fallback for agents that can't cut.

## Markhor today
- The chat's agent is a fixed column with one `native_session_id` and `resume_session_id`
  (`crates/server/src/store/store-schema.rs:30-45`). Nothing changes a chat's agent.
- Receipts already record agent, model and folder per command (`store-schema.rs:47-62`).
- Rewind stores a cut per chat (`StoredCut`, `crates/contract/src/session-cut.rs`) and native turn refs per run
  (`crates/server/src/rewind/rewind-native.rs:9-23`). pi can't cut (`crates/adapter-pi/src/adapter.rs:88`).
- One `PermissionMode` for all agents (`crates/contract/src/agent-controls.rs:6-11`); each adapter maps it.
- The composer shows the agent as a label (`apps/web/src/composer/composer-bar.tsx:49-57`); the agent picker
  (`apps/web/src/harness/harness-picker.tsx`) only sets the default for new chats.
- No handoff code (grep of `crates/server/src`, `apps/web/src` for handoff found nothing).

## Edge cases
- Phone: the picker is a sheet; View brief is a scrollable read-only view; the divider wraps to two lines.
- Two devices: one picks Codex while the other sends. The send uses the chat's agent when the server accepts it;
  the switch command carries the last ordinal and returns `switch_stale` if a turn landed first.
- Offline client: agent rows are off with "Not connected".
- Crash after the divider, before the agent starts: the turn fails like any failed start; retry sends the stored
  brief. Crash before the new session id is stored: the next turn starts another fresh session; the orphan native
  session is left alone.
- Large chat: the brief reads only visible turns; a 1,000-turn chat is the bench case.
- Warm parking: the old agent's parked process is released when the switch's turn starts.
- Move a chat (wave 6): the target machine has no stored sessions, so every agent starts fresh there.
- Agent quirks: Codex has no plan mode and starts read-only (B10). pi and OpenCode get the brief as plain text. A
  `/compact`-style first send after a switch is refused: the brief must reach the agent as text.

## Performance budget (S50)
| What | Target | How measured |
| --- | --- | --- |
| Build the brief, 1,000-turn chat | p95 ≤ 150 ms | S50, fake adapter, seeded journal |
| Pick an agent to chip with brief size | p95 ≤ 200 ms | S50 |
| Extra time before the first prompt goes | ≤ brief build time | S50, vs a normal send |
| Brief size vs budget | never over; 16k-token cap holds | S50 asserts bytes |
| Switch back | resume flag set; prompt holds only missed turns | S50 reads the fake agent's request |

## Their bugs to avoid
- T3 carries full command output with no redaction (`handoffBudget.ts:127-168`). Lesson: tool lines only, redacted.
- T3's doc says 240-char summaries; the code sends whole items (`t3code/docs/internals/context-handoffs.md:6-9` vs
  `handoffBudget.ts:212-252`). Lesson: one rule, shown in View brief.
- T3 may put handoff text in a system or developer slot (`provider-switching-and-context.md:120`). Lesson: user text.
- Zeron's budget ignores the model window and counts JSON bytes (`sessions.rs:2569,2746`). Lesson: B6.
- Zeron's seam id is `switch:{created_at}`, so two switches in one millisecond collide (`doc_host.rs:924`).
- Zeron's watermark is an entry id; if that entry is gone, the start falls to 0 and the whole transcript is replayed
  into a resumed session (`sessions.rs:2688-2693`). Lesson: track the last turn seen; rewind marks records stale.
- Zeron checks a running turn only on the host; other devices write the change and are turned away later
  (`rpc.rs:1795-1798`). Lesson: B2's server refusal on every device.

## Left out on purpose
A new linked chat per switch (the old design, reversed by decision 11). Switching inside a running turn. T3's five
transfer resolutions and delivery states (`t3code/packages/contracts/src/orchestrationV2.ts:120-204`), merge-back,
and an AI-written summary by default.

## Hard constraints
- A native session gets only its own agent's turns plus Markhor briefs. Markhor never edits a native session file.
- One agent runs per chat at a time. No system-prompt injection. Never a less safe mode than the user picked.
- Contract and schema changes for the integrator: the chat's agent becomes changeable through a switch command
  (chat, agent, model, effort, account, fresh flag, last ordinal; errors `switch_running`, `switch_stale`); a new
  per-chat native session record per agent and account (session id, last turn seen, stale); a divider event with
  the stored brief. Files named `handoff-*`.

## Acceptance checklist
- [ ] Picking Codex then sending runs that turn on Codex in a fresh session, with a divider (B1, B3, B4).
- [ ] Refused while a turn runs or waits, on every device (B2).
- [ ] The brief follows the order, drops whole items, has no tool output and is redacted (B5, B8).
- [ ] The budget holds per target window; the too-long refusal works (B6).
- [ ] View brief shows the exact text sent, and nothing else is added (B4, B7).
- [ ] Back to Claude resumes its session with only the missed turns (B9).
- [ ] Plan on Claude, then Codex, gives Ask and says so (B10). Account change is a switch (B11).
- [ ] Rewind past a divider restores the old agent and marks the other session stale; undo restores all (B13).
- [ ] Fork from a Codex turn in a mixed chat forks Codex's session (B12). S50 passes.

## Not verified
- How each agent treats a 16k-token first message (cache, latency). No live run.
- Whether Claude and Codex resume cleanly after another agent changed files in between.
- Whether Codex `thread/inject_items` exists in codex-cli 0.164.0.
- Zeron's full replay after a missing watermark entry is read from code, not run.
