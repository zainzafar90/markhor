# Wave 2: Agent to-do panel

2026-10-25. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @999cb85.

## Goal
Show the agent's own live task list in a small panel above the composer. It stays correct while the agent works, after the turn, after reload, on a second device and after a crash.

## Behaviours

**B1 (Must). Read the list from each agent's native tool.** Claude TodoWrite, Codex `turn/plan/updated`, OpenCode `todowrite`. Pi: nothing to read.
Source: Zeron `comet/crates/harness/src/claude/normalize.rs:187`, `comet/crates/harness/src/codex/mod.rs:1878`, `comet/crates/harness/src/opencode/mod.rs:4609`. T3 `t3code/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts:8337`, `t3code/apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts:4314`. T3 Pi and OpenCode say `emitsTodoList: false` (`t3code/packages/provider-pi/src/server/adapter.ts:147`, `t3code/packages/provider-opencode/src/server/v2/adapter.ts:145`). Markhor: none of these are read (see Markhor today).

**B2 (Must). Current list = the latest full snapshot.** Each TodoWrite, `update_plan` and `todowrite` call carries the whole list. The newest one replaces the old one. No merging. An empty snapshot clears the panel.
Source: Zeron `comet/crates/ui/src/todo_panel.rs:41` (latest part wins; empty list gives none). Codex "replaced on every call" `comet/crates/harness/src/codex/mod.rs:1876`. T3 marks older plan `superseded` (`t3code/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts:6140`).

**B3 (Should). Incremental task tools use merge.** Newer Claude builds expose TaskCreate / TaskUpdate / TaskList instead of one snapshot. For those, keep a map by task id: create adds, update changes status or subject, `deleted` removes, TaskList replaces all. The panel shows the map.
Source: T3 `t3code/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts:3755-3830`. Zeron: not found in code. Issue `pingdotgg/t3code#14322` (Claude 5 task lists never reached the UI), `#9029`.

**B4 (Must). One normalized status set.** `pending`, `in_progress`, `completed`. Map: Claude `pending|in_progress|completed`; Codex `pending|inProgress|completed`; OpenCode todo statuses, `cancelled` and any unknown value map to `pending`. An unknown status must never drop the list.
Source: Zeron `comet/crates/proto/src/agent.rs:595` (parse), `:646` (lenient on unknown). T3 `t3code/apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts:552-563`. OpenCode extra states (`cancelled`, priority field): not found in code; check against the real agent.

**B5 (Must). Header shows progress.** Collapsed row: "Tasks", the current item text, `done/total`. Current item = first in progress, else first not completed. Finished list shows `n/n` in a done tone.
Source: T3 `t3code/apps/web/src/components/chat/ComposerTasksBadge.tsx:72-96`. Zeron `comet/crates/ui/src/todo_panel.rs:105` (headline).

**B6 (Must). Expanded list keeps the agent's order** with a clear icon per status (circle, dot, check). Click the header to expand or collapse. Keyboard: Enter or Space toggles. The header names its state for screen readers ("3 of 7 complete. Current: ...").
Source: T3 `t3code/apps/web/src/components/chat/ComposerTasksBadge.tsx:122` (aria-label, aria-expanded). Zeron `comet/crates/ui/src/todo_panel.rs:207` (`is_expanded`).

**B7 (Must). Long lists fold.** Up to 6 items show in full. Above 6, show a window of 3 around the current item with "N earlier" and "N later" rows that open the rest. Expanded body scrolls inside the panel, it never pushes the composer off screen. Segment strips (T3) only up to 10 items, never a strip that squeezes the counter.
Source: Zeron `comet/crates/ui/src/todo_panel.rs:32,105`. T3 `t3code/apps/web/src/components/chat/ComposerTasksBadge.tsx:25` (`MAX_TASK_SEGMENTS = 10`); issue `pingdotgg/t3code#8222` (counter clipped on long plans).

**B8 (Must). The list survives the turn ending.** While any item is not completed, the panel stays after the turn ends, on later turns, and after reload. When all items are completed and the turn is idle, it folds to the compact row.
Source: Zeron `comet/crates/ui/src/todo_panel.rs:207` (finished list compact by default). T3 `t3code/apps/web/src/session-logic.ts:289-312`; bug `pingdotgg/t3code#14327` (drawer vanished at turn end).

**B9 (Must). Dismiss.** A close button hides the panel. The dismissal holds until the agent writes a different list. It is allowed on unfinished lists too (agent gave up or was interrupted).
Source: Zeron `comet/crates/ui/src/todo_panel.rs:168,223,230`. T3: no dismiss found in `t3code/apps/web/src/components/chat/ComposerTasksBadge.tsx`.

**B10 (Must). Sub-agents.** The panel shows the parent chat's list only. A sub-agent's own TodoWrite does not replace it. If a sub-agent changes the shared list (Claude shared task store), the map from B3 applies and the panel follows it.
Source: Zeron `comet/crates/ui/src/todo_panel.rs:36` ("subagent traffic lives in separate docs"). T3 ignores sub-agent TodoWrite (`t3code/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts:8337`, `parentToolUseId === null`) but that broke shared task stores: `pingdotgg/t3code#20986`.

**B11 (Must). Phone.** The panel sits directly above the composer, one row high when collapsed (under 44 px), and stays one row when the keyboard is open. Expanded, it covers at most 40 percent of the visible height and scrolls. Tap target for the header is the full row.
Source: Markhor (neither product has a phone rule for this). Zeron panel is tray-above-composer `comet/crates/ui/src/todo_panel.rs:279`.

**B12 (Must). Server owns the list.** The server derives the current list from stored tool calls, so a second device, a reload or a restart shows the same list without the agent re-sending it.
Source: Markhor. T3 keeps it as a stored plan per run (`t3code/apps/server/src/orchestration-v2/ProjectionStore.ts:3176-3213`). Zeron derives it from the transcript on the client (`comet/crates/ui/src/todo_panel.rs:41`).

**B13 (Should). Live update without flicker.** Each new snapshot updates only changed rows. An item moving to in progress or completed animates once, short, and honours reduced motion.
Source: Zeron `comet/crates/ui/src/todo_panel.rs` imports `motion` (line 20). T3: not found in code.

**B14 (Later). Codex proposed plan (markdown plan card) is a different feature** and stays out of this panel. Same for Claude plan mode text.
Source: T3 separates `proposed_plan` from `todo_list` (`t3code/packages/contracts/src/orchestrationV2.ts:1225-1237`).

## Markhor today
- No panel. Only a word: `todowrite` maps to "updated todos" in the folded tool summary (`apps/web/src/transcript/tool-summary.ts:31,73`). Claude's tool is named `TodoWrite`; the map is lower-cased, so it matches.
- Tool calls are generic blocks: name, `input_preview`, output (`crates/contract/src/block.rs:41-48`). No todo type.
- Input preview is cut at 4 KiB; full input goes to a blob (`crates/server/src/run/run-tools.rs:13,38-45`). A 100-item TodoWrite is over 4 KiB, so the preview alone is not a full list.
- Claude adapter forwards `tool_use` with the raw input (`crates/adapter-claude/src/content.rs:9-13`). Sub-agent assistant messages (so their `tool_use`, including a sub-agent TodoWrite) and results are dropped (`crates/adapter-claude/src/normalize.rs:144`, `content.rs:23`; stream deltas `crates/adapter-claude/src/normalize.rs:114`).
- Codex adapter ignores `turn/plan/updated` (falls to "ignored codex notification", `crates/adapter-codex/src/normalize.rs:119-120`).
- OpenCode and Pi: no todo handling found (`rg todo` in `crates/adapter-opencode`, `crates/adapter-pi` finds none).
- Missing: list model, server-derived current list, panel, all of B1-B13.

## Edge cases
- **Offline.** Panel shows the last known list, marked stale with the existing offline state. Nothing fails. On reconnect it catches up from the event log and shows the newest snapshot.
- **Server crash or restart.** The list is rebuilt from stored tool calls (B12). A run that was mid-way keeps its last list; the interrupted-run note already shows. The panel does not claim items are running when no run is.
- **Browser reload or crash.** Same list on reopen with no agent call. Dismiss state may be local; if so it is only a convenience and the list still returns when the agent writes a new one.
- **Two devices, one chat.** Both show the same list within the S3 live-update bound. Dismiss on one device is allowed to stay local to that device. Expand state is local.
- **Phone.** See B11. The panel must not cover the last transcript line or the send button.
- **100 items.** Window of 3 plus fold rows; expanded body scrolls; no per-item full re-render on each snapshot. Text longer than one line is clipped with the full text on expand. A 1 MB snapshot (huge text) is clipped per item at 500 characters.
- **Truncated preview.** If the stored input is over the 4 KiB preview, read the full input from the blob. A list that cannot be parsed shows nothing and logs once. It never shows half a list.
- **Malformed or empty item text.** Skip empty text items. Duplicate texts keep separate rows (key by position).
- **Agent switch mid-chat.** The newest list from any agent in the chat wins. A new run with no list leaves the old unfinished list until dismissed (B8, B9).
- **Interrupted turn.** Items left in progress show as pending-style (not spinning) once no run is active.

## Performance budget
| What | Target | How measured |
|---|---|---|
| Snapshot event to panel painted | p95 at most 50 ms (same as S3) | S3 gate, with a todo-writing stream added to the reference stream |
| Panel with 100 items, one snapshot applied | at most 8 ms scripting, 0 long tasks | New S16 gate: apply 50 snapshots of 100 items in the browser probe |
| Open a chat with a list | adds at most 5 ms to S6 cold open (400 ms with snapshot) | S6, fixture chat with a 100-item list |
| Warm switch with panel | stays at most 16 ms p95 | S7 |
| Transcript scroll with panel docked | 55 fps or more, no long tasks over 50 ms | S2 |
| Memory with 100-item list and 1000 snapshots | heap growth stays inside the S3/S4 16.8 MiB bound | S4 (old snapshots must not pile up in client state) |
| Panel code size | no new dependency; each file under 200 lines | review, `wc -l` |

## Their bugs to avoid
- Drawer disappeared at turn end with open items: `pingdotgg/t3code#14327`. Keep unfinished lists (B8).
- Task list went stale when a sub-agent edited the shared store: `pingdotgg/t3code#20986`. Do not blindly ignore sub-agent task tools (B10).
- Claude 5 had no task tools by default, so nothing showed: `pingdotgg/t3code#9029`, `#14322`. Test against the real current Claude, and show nothing quietly (no error) if the agent has no todo tool.
- OpenCode `todowrite` treated as a file write: `pingdotgg/t3code#5760`. Map by tool name, not by "write" in the name.
- Long plans clipped the counter: `pingdotgg/t3code#8222` (B7).
- Pi and OpenCode flagged `emitsTodoList: false` in T3 (`t3code/packages/provider-pi/src/server/adapter.ts:147`): honest, but then users see no panel. Say in the UI nothing; do not fake a list.
- Zeron: `TodoItem.done` plus optional `status` is a double source of truth (`comet/crates/proto/src/agent.rs:613-640`). Use one status field.
- Zeron gives Codex only done/not-done in `todoList` items (`comet/crates/harness/src/codex/normalize.rs:552-570`) while `turn/plan/updated` has in-progress. Prefer the richer event.
- Zeron issues: `zeronsh/comet` search failed ("resources do not exist or you do not have permission"). No issue evidence.

## Hard constraints
- Use the agent's native tool output only. Do not ask the agent to call extra tools or change its prompts.
- Server owns durability: current list is derived on the server from stored events (B12). Browser storage may hold only view state.
- The contract in `crates/contract` is changed only by the integrator; a list block or event needs a request to the integrator (AGENTS.md).
- No new dependency; no file over 200 lines (ENGINEERING.md).
- All agent text (item text) is rendered as plain text, never as HTML.

## Acceptance checklist
- [ ] A Claude TodoWrite call shows a panel with the right items and statuses (B1, B4).
- [ ] A Codex plan update shows the same, including the in-progress step (B1, B4).
- [ ] An OpenCode todowrite shows the same; `cancelled` shows as pending (B1, B4).
- [ ] Newer snapshot replaces older; empty snapshot hides the panel (B2).
- [ ] TaskCreate / TaskUpdate / deleted build the right list (B3).
- [ ] Header shows current item and `done/total`; screen reader label present (B5, B6).
- [ ] 100-item list: folds to a 3-item window, expanded body scrolls, counter not clipped (B7).
- [ ] Turn ends with open items: panel stays; reload: panel still there (B8, B12).
- [ ] All done and idle: panel is compact (B8).
- [ ] Dismiss holds until a different list arrives (B9).
- [ ] Sub-agent list does not replace the parent list; shared-store edits do apply (B10).
- [ ] Phone: one row collapsed, at most 40 percent expanded, keyboard open still usable (B11).
- [ ] Second device shows the same list; server restart keeps it (B12).
- [ ] 4 KiB+ TodoWrite input still gives a full list (Edge cases).
- [ ] Bench: S3, S6, S7, S2, S4 gates still pass; new S16 meets target (Performance budget).

## Not verified
- Exact OpenCode `todowrite` status values and the `priority` field; no real run was done.
- Whether Claude's TaskCreate / TaskUpdate tools reach Markhor today without the `CLAUDE_CODE_ENABLE_TODO_TOOLS` setting; T3 issues say they are off by default for Claude 5.
- Pi: no todo tool found in Markhor or T3 code; assumed none.
- Zeron phone/iOS behaviour for this panel (`apps/ios`) was not read.
- Zeron relay and cross-device behaviour of the dismiss state: not found in code.
