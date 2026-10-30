# Wave 5: Multi-model send

2026-10-26. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @17d6416.

## Goal
Send one first prompt to several agents or models at once ("Claude Opus, Codex and pi, each try this"), each in its
own chat and worktree, then compare and keep the best. One tap from the phone, durable like every Markhor send.

## Fence
| Feature | Wave | What it does | Not this spec |
|---|---|---|---|
| Multi-model send | 5 | New chats, same first prompt, no shared history | — |
| Fork | 3 | A new chat branched from a past point of one chat ([rewind-fork](2026-10-25-wave-3-rewind-fork.md)) | No new prompt fan-out |
| Continue in another agent | 6 | Moves one chat's context to a different agent | No parallel chats |
| Agent MCP `create_chats` | 5 | An agent starts chats ([MCP server](2026-10-26-wave-5-agent-mcp-server.md)) | Same server op, other caller |
| Review this PR / fresh review | 4 Later, UX idea 9 | A read-only second agent on a change | Not built here; it can reuse the group row later |

## Behaviours

B1 (Must). In a new chat's model picker, "Compare" (and Shift-click on desktop) picks 2 to 4 targets. A target is
agent + model + effort. The same model twice is allowed and labelled #1, #2. A plain click returns to one model.
Source: T3 Shift-click in the new-thread picker (`t3code/docs/user/thread-sidebar.md:41-44`;
`t3code/apps/web/src/components/chat/ModelPickerContent.tsx:866`; `ComposerFooterControls.tsx:265-286`). T3 has no
count cap (`useMultipleModelSend.ts`). Zeron has no UI fan-out (only a mock `/fanout`, `comet/crates/harness/src/mock.rs:18-35`).

B2 (Must). Where each runs: in a git project, a new worktree per target from the chosen base branch, with the
project's setup script (wave 1). In a non-git or projectless folder, only if every target is in Ask mode, so each
write waits for you (`crates/contract/src/agent-controls.rs:6-11`); otherwise Send says "Several agents can't write one folder at once; pick a git project".
Source: T3 requires a git project, one worktree each (`t3code/apps/web/src/components/chat/useMultipleModelSend.ts:151-205`;
gating `composerSend.logic.ts:43-60`).

B3 (Must). One durable send. The server takes one request with a group id and the client's ids for every chat and
command, creates all chats and queues all first prompts. A retry with the same ids replays. A dropped phone link
never leaves half a group or a double send.
Source: T3 does `Promise.all` from the browser, one `startTurn` each (`useMultipleModelSend.ts:59-60,151-205`), and
needs an "Allow retry" confirm after an unclear failure (`t3code/apps/web/src/components/chat/chatViewSend.ts:76-142`).
Markhor's outbox already gives one command id per send.

B4 (Must). One target failing (agent missing, signed out, worktree error) does not stop the others. Its chat shows
the error with Retry, which reuses its ids. The group shows "3 of 4 started".
Source: T3 toasts "Could not start <model>" and keeps failed models selected (`chatViewSend.ts:111-143`;
`useMultipleModelSend.ts:237-287`).

B5 (Must). Attachments upload once. The server links the same stored files to every chat in the group; the phone
never uploads twice.
Source: T3 reuses one prepared list (`useMultipleModelSend.ts:126-131,172`). Markhor uploads per chat today
(`/conversations/{id}/attachments`, `crates/server/src/http/http-router.rs:93`).

B6 (Must). The sidebar shows the group as one row ("Compare · 3") that folds open to its chats, each with its agent
badge and live status. Titles are the prompt's title plus the target ("… · Codex").
Source: T3 gives every thread the same title and no grouping (`useMultipleModelSend.ts:132-135,187`).

B7 (Must). Compare view: one column per chat on desktop (last reply, turn diff summary from wave 3
[turn diffs](2026-10-25-wave-3-turn-diffs.md), tokens and time); a swipe between them on the phone. Opening a column
opens that chat.
Source: neither has a compare view (T3 grep `fanout|multipleModel`; Zeron none).

B8 (Must). "Keep this one": the chosen chat leaves the group as a normal chat. The others are archived, and their
worktrees are offered to the existing safe cleanup (never force-removed). Merging code stays a git action.
Source: T3's general `t3_thread_merge_back` is not tied to fan-out (`t3code/apps/server/src/mcp/toolkits/thread/tools.ts:214-223`).

B9 (Should). Spend line before Send: each target's latest limit use ("Claude 62% · resets 14:20") and "4 agents will
run at once". Two targets on one account share its limit.
Source: UX idea 16 (`docs/research/2026-10-25-ux-ideas-from-usage.md`); limits in `crates/contract/src/usage-limits.rs:6-50`.

B10 (Later). A follow-up sent to every chat in the group. Auto-judging by a reviewer agent. More than 4 targets.

## Markhor today
- One model per chat; the picker is single-choice (`apps/web/src/models/model-picker.tsx`).
- Create takes agent, folder, project and mode per chat (`crates/contract/src/write.rs:12-34`); worktree chats and
  their setup script exist (`crates/server/src/scripts/script-start.rs:138-160`).
- Safe worktree cleanup exists (`crates/server/src/worktree/worktree-cleanup.rs`). No group concept anywhere.
- Limits per agent are stored from agent frames (`crates/server/src/usage/limits-record.rs`).

## Edge cases
- Phone: the picker sheet gets a Compare toggle; the compare view is a swipe pager, one column at a time.
- Two devices: the group is server state; both see it fill in through the journal.
- Crash mid-create: chats and commands are created in one transaction; worktree creation runs after, per chat, and
  a failed one marks only that chat (B4).
- Disk: 4 worktrees of a large repo. Each worktree shares objects with the checkout; setup scripts (pnpm install) can
  still cost GBs. The spend line notes "4 setup runs".
- Memory: 4 agent processes at once on the Mac (Claude Code is a Node process each). Starts are staggered by 300 ms.
- Agent quirks: Codex starts read-only, so its worktree run may stop at the first write approval. OpenCode starts one
  server per worktree. pi needs its own sign-in. A model the agent no longer lists fails that target only.
- Same model twice on Claude: both share one account's limit and session store; native session ids stay distinct.
- Archived or deleted member: the group shrinks; a group with one chat left is shown as a plain chat.

## Performance budget (S43)
| What | Target | How measured |
| --- | --- | --- |
| Send tap to all 4 chats in the sidebar | ≤ 300 ms (server ≤ 100 ms) | S43: fake adapter, 4 targets |
| Send to 4 first prompts queued, excluding worktree add | ≤ 150 ms | S43 server timing |
| Worktree add, 10k-file repo, 4 in parallel | ≤ 2 s total | S43 bench repo |
| Compare view, 4 replies of 20k tokens | first paint ≤ 200 ms; S11 unchanged | S43 |
| Upload bytes for 1 image, 4 targets | 1× the image | S43 byte meter |

Bench group `fan-out` in `tools/bench/src/bench-groups.ts`.

## Their bugs to avoid
- T3 sends from the browser with N separate calls (`useMultipleModelSend.ts:151-205`), so a dropped link leaves a
  partial group. Lesson: B3.
- T3's first validation error aborts the whole send (`t3code/apps/web/src/components/chat/useComposerSend.ts:849-862`).
  Lesson: B4 per target.
- T3 gives every thread the same title with no group (`useMultipleModelSend.ts:132-135`). Lesson: B6.

## Left out on purpose
Zeron's agent-side batch of 32 (`comet/crates/mcp/src/tools.rs:26`) as a UI feature; T3's per-model prompt
formatting and interaction modes (`chatViewSend.ts:285-325`); judging or merging answers automatically.

## Hard constraints
- One server operation creates the group; every chat and command id is client-chosen and replays.
- Max 4 targets per group; refused past it, never cut.
- Never two agents writing one folder unattended: same folder only when all are in Ask mode (B2).
- Contract: a group id on chats and one create-group request, via the integrator. New DDL numbered at merge (main v29).
- Files named `fan-out-*`, each under 200 lines.

## Acceptance checklist
- [ ] 3 targets make 3 chats in 3 worktrees with the same first prompt (B1, B2).
- [ ] A non-git folder refuses unless all targets are in Ask mode (B2).
- [ ] Killing the link mid-send and retrying gives 3 chats, not 6 (B3).
- [ ] A signed-out pi target fails alone with Retry (B4).
- [ ] An image is uploaded once and shows in all chats (B5).
- [ ] Keep this one archives the rest and offers safe cleanup only (B8).

## Not verified
- How much RAM 4 parallel agents take on the Mac and the VPS; the stagger is a guess.
- Whether Codex and OpenCode accept a worktree folder created seconds before the first turn on every platform.
