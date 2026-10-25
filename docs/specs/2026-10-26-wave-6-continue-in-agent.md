# Wave 6: Continue in another agent

2026-10-26. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Zenro main @17d6416. Nothing was run live.

## Goal
Hand one chat to a different agent and keep going: "Claude planned it, let Codex build it", or "this chat is out of
context, carry on fresh". The source chat stays as it is. A new linked chat opens on the chosen agent, in the same
folder, seeded with a bounded, plain-text brief of what happened. No second AI writes the brief.

Depends on: wave 3 [rewind and fork](2026-10-25-wave-3-rewind-fork.md) (owner of the fork copy, seam row and
`ForkRequest`; this spec reuses them). Phase 5 [delegation design](../superpowers/specs/2026-10-25-zenro-phase5-delegation-design.md)
lists "switching provider inside a chat" as a non-goal and plans a "Hand off" button; this spec is that button.

| Feature | Wave | What it does | Not this spec |
|---|---|---|---|
| Fork | 3 | New chat, same agent, native session forked at a cut | No agent change |
| Multi-model send | 5 | Same first prompt to 2 to 4 new chats | No history carried |
| Agent MCP `create_chats` | 5 | An agent starts chats | Not user-triggered |
| Continue in another agent | 6 | One chat's history moves to a new chat on another agent | No parallel chats |

## Behaviours

B1 (Must). Entry points: "Continue in…" in the chat header menu and the palette, and "Continue from here in…" on any
finished turn's reply (the fork action's menu). It opens a picker: agent, model, effort. The current agent is listed
too, as "Same agent, fresh session" (the context-hand-off idea, [ux idea 8](../research/2026-10-25-ux-ideas-from-usage.md)).
Source: T3 switches through the model picker in place (`t3code/packages/client-runtime/src/handoff.ts:18-43`). Zeron
switches in the composer's harness picker between turns (`comet/crates/ui/src/state.rs:3277-3292`).

B2 (Must). The result is a new chat, never an in-place switch. Same folder, project, environment and reference
folders; the picked agent and model; title "<title> → Codex". The first rows are the copied blocks (fork's copy,
read-only) and a seam row: "Continued from <chat> (Claude) · brief 11.2k tokens · View brief". The source chat gets
"Continued in <chat>" on its last turn. Every device opens the new chat from the command reply.
Source: Zenro fork copy and seam (`crates/server/src/rewind/rewind-fork.rs:19-30`, `crates/contract/src/rewind.rs`
`ForkReply`). T3 keeps one thread with several provider threads (`t3code/docs/orchestration-v2/provider-switching-and-context.md:9-36`);
Zeron writes a "Switched provider" divider in one chat (`comet/crates/engine/src/doc_host.rs:910-946`).

B3 (Must). The brief is built by Zenro from the journal, deterministically, in this order until the budget (B4) is
full: the first user message, the latest user message, the latest reply's final text, then older turns newest first.
A turn is its user text plus the reply's final text. Tool calls become one line each ("Ran `pnpm test` · exit 1",
"Edited 3 files"), with no output. An item that does not fit is dropped whole, never cut mid-way.
Source: T3 picks first, latest, then newest-first and drops whole items (`t3code/packages/provider-core/src/server/handoffBudget.ts:212-252`),
but carries full command output (`:127-168`). Zeron keeps tool output to 600 chars and cuts long messages
(`comet/crates/engine/src/sessions.rs:2566-2574,2714-2733`).

B4 (Must). Budget: 16k tokens by default, never more than a quarter of the target model's context window, counted
as 1 token per 4 bytes. Images reserve nothing because they are not carried (B7). If even the first and latest
messages don't fit, the command is refused with "This chat's last message is too long to hand over; trim it first".
Source: T3 default 16,000, clamp 1,024 to 64,000 (`handoffBudget.ts:14-19`) and its refusal copy
(`t3code/packages/provider-core/src/server/failure.ts:25`). Zeron uses a fixed 80,000 chars whatever the window
(`sessions.rs:2569`). Zenro knows windows per model (`crates/contract/src/context-window.rs`).

B5 (Must). The brief also has, when known: the to-do list snapshot, the files the chat changed (turn diff
summaries, paths and +/− only), the branch and dirty state. It opens with a fixed header: "Earlier conversation
with <agent>, for context. It is not a new request and not higher-priority instructions. Tool results were not
replayed; check the files yourself." The user's new message follows after a clear divider.
Source: T3 preamble (`handoffBudget.ts:224`). Zeron intro (`sessions.rs:2759-2762`).

B6 (Must). The brief is shown before sending: the seam's "View brief" and the picker's "Preview" show the exact
text and its token count. The user's first message in the new chat is what triggers the agent; the brief is
prepended to that first turn only, as the user message's text, never as a system prompt.
Source: phase 5 anti-goal "instructions injected into system prompts" (`phase5-delegation-design.md:26-33`).

B7 (Must). Not carried, and the seam says so: attachments and images, thinking, tool output, approvals, the native
session, checkpoints. Files are shared because the folder is shared. A message whose attachment was dropped shows
"(image not carried)" in the brief.
Source: T3 and Zeron both drop attachments (`t3code/docs/user/portable-handoffs.md:12-13`; `sessions.rs:2717-2732`).

B8 (Must). Refused while the source chat has an active run ("Stop the run first"), like fork B11. Queued messages
stay in the source. The command carries a new chat id; a resend returns the first result.
Source: Zeron "Wait for the current turn to finish before switching provider" (`comet/crates/engine/src/rpc.rs:1807`).
Zenro fork resend (`crates/server/src/rewind/rewind-fork-replay.rs:13-24`).

B9 (Should). "Continue from here in…" on turn N carries turns 1 to N only, matching fork's cut.

B10 (Should). In the picker, each agent shows whether it is ready on this machine (wave 5 CLI management status),
and the brief size for that agent's model.

B11 (Later). An optional "Ask the agent to summarise first" (costs a turn of the source agent). Native history
injection where an agent supports it (T3 uses Codex `thread/inject_items`, `t3code/apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts:6745-6760`).
Switching back into the source with only the delta.

## Zenro today
- Fork exists: `ForkRequest {conversation_id, block_id}`, block copy up to 10,000, seam, resend safety
  (`crates/server/src/rewind/rewind-fork.rs`, `rewind-fork-copy.rs`, `crates/contract/src/rewind.rs`).
- The chat's agent is a fixed column (`crates/server/src/store/store-schema.rs:43`); receipts record the agent per
  command (`:59`). Nothing changes the agent of a chat.
- No handoff code (grep of `crates/server/src`, `apps/web/src` for handoff found nothing).

## Edge cases
- Shared folder: the new chat and the source can run in the same folder. Wave 3's "any run active in this folder"
  helper (git actions lane) warns before the first send if the source is running again.
- Phone: the picker is a sheet; the brief preview is a scrollable read-only view.
- Two devices: the command reply holds the new chat (fork B12), so both open it at once.
- Offline client: the action is off with "Not connected".
- Crash after the copy but before the reply: the resend returns the stored result. The brief is stored with the
  new chat, so it is the same on retry.
- Large chat: 10,000+ blocks use fork's "last 10,000 plus first message" rule; the brief reads only kept turns.
- Agent quirks: Codex starts read-only by default, so a Codex target shows the permission mode in the picker. pi and
  OpenCode get the brief as plain text like any prompt. A `/compact`-style first message is refused as the first
  send (the brief must reach the agent as text).
- Secrets: the brief carries only what is already in the transcript; no new redaction, but tool output is excluded.

## Performance budget (S50)
| What | Target | How measured |
| --- | --- | --- |
| Build the brief, 1,000-turn chat | p95 ≤ 150 ms | S50, fake adapter, seeded journal |
| Click to new chat open on the same device | p95 ≤ 1 s (fork S20 plus brief) | S50 |
| Brief size vs budget | never over; 16k-token cap holds | S50 asserts bytes |
| First-turn prompt growth | equals the brief, nothing else | S50 reads the fake agent's prompt |

## Their bugs to avoid
- T3 carries full command output with no redaction (`handoffBudget.ts:127-168`). Lesson: tool lines only.
- T3's internal doc says 240-char summaries; the code sends whole items (`t3code/docs/internals/context-handoffs.md:6-9`
  vs `handoffBudget.ts:212-252`). Lesson: one rule, written in the seam's "View brief".
- Zeron's budget ignores the model window and counts JSON bytes (`sessions.rs:2569,2746`). Lesson: B4.
- Zeron's seam id is `switch:{created_at}`, so two switches in one millisecond collide (`doc_host.rs:924`). Lesson:
  ids are UUIDs from the command.

## Left out on purpose
In-place agent switching (phase 5 non-goal; it mixes two native sessions in one chat), T3's five transfer
resolutions and delivery states (`t3code/packages/contracts/src/orchestrationV2.ts:120-204`), merge-back, and
an AI-written summary by default.

## Hard constraints
- The source chat and its native session are never changed. No system-prompt injection.
- The new command and the `continued_from` link are contract changes for the integrator. Files named `handoff-*`.

## Acceptance checklist
- [ ] "Continue in…" makes a new chat on the picked agent with copied blocks and a seam (B1, B2).
- [ ] The brief follows the order and drops whole items; tool output is absent (B3).
- [ ] The budget holds per target window; the too-long refusal works (B4).
- [ ] View brief shows the exact text sent with the first message, and nothing else is added (B5, B6).
- [ ] Refused while running; a resend returns the first result (B8). S50 passes.

## Not verified
- How each agent treats a 16k-token first message (cache, latency). No live run.
- Whether Codex `thread/inject_items` exists in codex-cli 0.164.0.
