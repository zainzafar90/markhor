# Wave 2: Composer power

2026-10-25. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @999cb85.

## Goal
Make the composer fast for people who type a lot: recall old prompts, park a draft for later, run slash commands, and point at project files with `@`. It must stay safe with Japanese input and work on a phone with no arrow keys.

## Behaviours

**History (ArrowUp / ArrowDown)**

- B1 (Must) ArrowUp on an empty composer fills it with the chat's last sent prompt. Repeated ArrowUp walks back. ArrowDown walks forward and, past the newest, clears the box. History is built from the chat's own sent user messages, so it is the same on every device and survives a restart.
  Source: T3 `t3code/apps/web/src/components/chat/composerPromptHistory.ts:120-138` (built from messages), `:140-175` (step logic). Zeron: not found in code (no prompt history in `comet/crates/ui/src/composer.rs`).
- B2 (Must) History only starts when the draft is empty, has no attachments, and no question is pending. A non-empty draft keeps ArrowUp as normal caret movement. Once a recalled prompt is on screen, any edit leaves history mode.
  Source: T3 `t3code/apps/web/src/components/chat/useComposerCommandKey.ts:139-164`; `t3code/apps/web/src/components/chat/ChatComposer.tsx:1705-1706` (edit resets position).
- B3 (Must) Multiline: ArrowUp only recalls when the caret is on the first visual line. ArrowDown only when it is on the last. Elsewhere it moves the caret. Shift, Alt, Ctrl, Cmd + arrow never recall.
  Source: T3 `t3code/apps/web/src/components/chat/useComposerCommandKey.ts:143,160-163` (`isCaretOnVisualEdge`).
- B4 (Must) Never trigger on IME composition. During composition no key opens a menu, moves a menu highlight, recalls history or sends. Check `isComposing` and keyCode 229.
  Source: T3 `t3code/apps/web/src/composer-logic.ts:70`, `t3code/apps/web/src/components/chat/useComposerCommandKey.ts:143,198`. Zeron: `comet/crates/ui/src/composer.rs:3582,3603,5090` (marked range blocks edits and ghost text). Markhor: `apps/web/src/composer/composer.tsx:76` (Enter only).
- B5 (Should) Skip user messages that were not typed by the person (automation, other agents). Strip generated trailers so recall returns what was typed.
  Source: T3 `t3code/apps/web/src/components/chat/composerPromptHistory.ts:73-118,126-127`.
- B6 (Should) On a phone, a "Recall last" button in the composer bar (visible when the box is empty) steps back through the same list. Tapping again goes further back.
  Source: Markhor (neither reference has it; T3 mobile has no history key, not found in code).
- B7 (Later) Project-wide history across chats, and search in history.

**Stash (saved drafts)**

- B8 (Must) "Stash" saves the current draft and clears the box. A stash list shows saved drafts newest first with a preview and time. Restore puts the text back; delete removes it. The box is cleared only after the save is confirmed durable.
  Source: T3 `t3code/apps/web/src/promptStashStore.ts:92-110` (clear after durable write), `t3code/apps/web/src/components/chat/useComposerStash.ts:63-67`. Zeron: not found in code (only attachment stash, `comet/crates/ui/src/composer.rs:6037`).
- B9 (Must) Restore into a non-empty draft appends after a blank line. It never overwrites.
  Source: T3 `t3code/apps/web/src/components/chat/useComposerStash.ts:244-250` (append after a blank line).
- B10 (Must) The stash belongs to the server, per environment, and is shared by every device and every chat of that environment. Cap: 20 entries; saving a 21st tells the user which one was dropped.
  Source: T3 `t3code/apps/web/src/promptStashStore.ts:15` (cap 20), local only at `:11`; wish for server-owned: `pingdotgg/t3code#7626`. Markhor: "server owns durability" rule.
- B11 (Should) Keyboard: Mod+S stashes when the composer is focused and the draft is not empty. Up/Down moves in the list, Enter restores, Escape closes.
  Source: T3 `t3code/packages/shared/src/keybindings.ts:176`, `t3code/apps/web/src/components/chat/ComposerStashMenu.tsx:74-100`.
- B12 (Should) Draft text itself (unsent) survives a tab close and a browser restart, per chat, per device.
  Source: T3 `t3code/apps/web/src/composerDraftStore.ts:104` (localStorage, per thread key). Markhor today uses sessionStorage (see below).
- B13 (Later) Stash attachments. Text only in wave 2.

**Slash menu**

- B14 (Must) Typing `/` at the start of a message opens a menu of Markhor commands and the agent's own commands and skills. Typing filters; matches on name first, description second. Selecting a Markhor command runs it at once without sending a turn. Selecting an agent command inserts it as text.
  Source: Zeron docs `comet/docs/harness-skill-completion.md:3-12` (docs). T3 `t3code/apps/web/src/components/chat/composerSlashCommandSearch.ts:16-58`, `t3code/packages/shared/src/composerTrigger.ts:1-8`.
- B15 (Must) Agent commands only show at the very start of the message, because agents only expand them there. Skills may show anywhere.
  Source: T3 `t3code/apps/web/src/components/chat/composerSlashCommandSearch.ts:15-26`. Zeron (docs) says `/` works at any word boundary; do not copy that for commands.
- B16 (Must) A path-like word (`/usr/bin`, `/a/b`), a URL, or text in a code block never opens the menu.
  Source: T3 `t3code/packages/shared/src/composerTrigger.ts:44-52` (`isPathWord`); Zeron `comet/crates/ui/src/composer.rs:5603-5640` (name characters only).
- B17 (Must) Menu keys: ArrowUp/Down moves, Enter or Tab picks, Escape closes (and keeps the typed text). The first item is highlighted. Enter with the menu open never sends. With no matches the menu closes and Enter sends.
  Source: T3 `t3code/apps/web/src/components/chat/useComposerCommandKey.ts:196-217`. Markhor: Enter sends today (`composer.tsx:76-79`).
- B18 (Must) Each agent's list comes from that agent, not a hard-coded list: Claude Code (its init catalog), OpenCode (server command list), Pi (`get_commands`), Codex (built-ins `/compact`, `/review`). An agent with no list shows only Markhor commands.
  Source: Zeron docs `comet/docs/harness-skill-completion.md:33-41` (docs). T3 `t3code/packages/contracts/src/server.ts:96-134`. Markhor: only Pi's `get_commands`, used for a safety check, `crates/adapter-pi/src/boot.rs:31`.
- B19 (Must) Fresh enough: list is read when a chat opens and again when the project folder changes; cached 5 minutes. While loading, Markhor commands show at once and the agent part shows a "loading" row. A failed read shows "agent commands unavailable" and keeps Markhor commands.
  Source: T3 `t3code/packages/contracts/src/server.ts:133` (5 min TTL), `:127` (`slashCommandsPending`). Bugs where lists were stale: `pingdotgg/t3code#17418`, `#22601`.
- B20 (Should) Skills the user cannot invoke (agent-only) are hidden. Name clashes: the agent's name wins; the Markhor command gets a `markhor:` prefix.
  Source: T3 `t3code/packages/client-runtime/src/providerSkills.ts:26-49`; Zeron docs `comet/docs/harness-skill-completion.md:21-24`.
- B21 (Should) Plugin commands with a prefix (`plugin:name`) match on the part after the colon too.
  Source: `pingdotgg/t3code#22601`.

**@ file mention**

- B22 (Must) Typing `@` after a space or at the start opens a file and folder picker for the chat's project folder (its worktree if it has one). Fuzzy match on path. Picking inserts a reference to the path; the agent receives the path, not the file contents.
  Source: T3 `t3code/packages/shared/src/composerTrigger.ts:137-155`, `t3code/apps/web/src/state/queries.ts:255-290`. Zeron `comet/crates/ui/src/composer.rs:5554-5596` (boundary rules), `comet/crates/engine/src/workspace_search.rs:1-10`.
- B23 (Must) Results respect `.gitignore`, show folders and files, and show at most 20 rows. Symlinked files appear.
  Source: T3 `t3code/apps/server/src/workspace/WorkspaceEntries.ts:337-377` (ignore checks); symlink bug `pingdotgg/t3code#24547`.
- B24 (Must) Paths with spaces work: the picker stays open across a space while the text still matches an entry.
  Source: bug `pingdotgg/t3code#15156`; T3 token stops at whitespace (`t3code/packages/shared/src/composerTrigger.ts:116-120`).
- B25 (Must) Search is debounced and the latest keystroke wins; late answers for an older query are dropped. Results never block typing.
  Source: T3 `t3code/apps/web/src/state/queries.ts:40` (120 ms debounce), `:255-290`.
- B26 (Should) A first search on a cold project may answer from a partial index and says "still indexing". It never waits more than 300 ms for the first scan, then answers with what it has.
  Source: Zeron `comet/crates/engine/src/workspace_search.rs:40-42` (`SCAN_WAIT` 300 ms), `comet/docs/performance-workspace-search.md` (docs).
- B27 (Should) Index memory and idle life are bounded: dropped after 15 minutes idle, at most 7 live indexes, kept current by a file watcher.
  Source: Zeron `comet/crates/engine/src/workspace_search.rs:31-37`. T3 `t3code/apps/server/src/workspace/WorkspaceSearchIndex.ts:38` (15 min idle).
- B28 (Later) `#` pull request and `$` skill triggers. File preview on hover.

## Markhor today
- Composer is one textarea, Enter sends, Shift+Enter newline; `isComposing` is checked for Enter only (`apps/web/src/composer/composer.tsx:75-80`). No menu, no ArrowUp handling.
- Draft: `sessionStorage`, key `markhor.draft:<chat>`, errors ignored (`apps/web/src/composer/composer-draft.ts:1-22`). Lost when the tab closes; not shared across devices.
- No stash, no history, no slash, no mention. Not found in code under `apps/web/src/composer`, `apps/web/src/palette` or `apps/web/src/send`.
- Palette (`apps/web/src/palette/*`) is a separate Cmd+K surface with its own ranking (`palette-rank.ts`) and frecency (`palette-frecency.ts`). Reuse for ranking is allowed; do not couple the two menus.
- Server: no file-search or command-list route. Routes are listed at `crates/server/src/http/http-router.rs:60-92`; `/search` is transcript search, `/browse` lists folders.
- Adapters: only Pi calls `get_commands` (`crates/adapter-pi/src/boot.rs:31-45`). Claude, Codex, OpenCode lists are not read.
- Sent prompts are already on the server as user blocks, so history needs no new storage.

## Edge cases
| Case | Must happen |
|---|---|
| Offline | History (from loaded chat) and Markhor commands work. Stash save fails with a clear message and the box is NOT cleared. `@` shows "offline". Agent commands show the last cached list. |
| Server restart | Stash and history are intact. Menus re-fetch on reconnect; no stale "loading" row left. |
| Browser crash or tab close | Unsent draft returns (B12). A stash save that was never confirmed leaves the text in the box. |
| Two devices, one chat | History is the same on both. Stash is shared; restoring on one removes it on the other within one sync; a restore of an already-removed entry says "already restored". Drafts stay per device. |
| Phone | No ArrowUp key: use the Recall button (B6). Menus open above the keyboard, rows at least 44 px, tap picks. Picking keeps the keyboard open and focus in the box (T3 bug `pingdotgg/t3code#10956`). |
| Japanese / Chinese / Korean input | While composing, `/` and `@` open nothing; arrows, Enter, Tab and Escape go to the IME. The menu may open after the composition ends if the text still matches. |
| Large prompt (200 KB paste) | History recall and stash save of a large entry stay under budget; if a stash entry is over 1 MiB the save is refused with a message, not truncated silently. |
| 100k-file repo | `@` answers in the budget below with at most 20 rows and "results limited" when cut. Never lists everything. T3 caps its index at 25,000 entries (`t3code/apps/server/src/workspace/WorkspaceSearchIndex.ts:34`); Markhor must say when files are missing from results. |
| Remote server (200 ms RTT) | Typing never waits for the network. History is local. Slash list is cached. `@` shows a spinner row after 150 ms and keeps the last results until new ones arrive. |
| Chat switch with menu open | Menu closes; the highlighted state is not carried over. |
| Stash full | Dropping the oldest is announced; user can cancel. |

## Performance budget
| What | Target | How measured |
|---|---|---|
| Keystroke to paint, menu closed | p95 ≤ 16 ms | New S11 gate: type 100 chars in a 2100-block chat; same method as S3 event-to-paint. |
| Keystroke to menu open (`/`) | p95 ≤ 50 ms | S11: key down to menu rows painted, cached list. |
| ArrowUp recall of a prompt | p95 ≤ 16 ms | S11: key to painted text, 1000-prompt chat. |
| Warm chat switch stays ≤ 100 ms with the composer | p95 ≤ 100 ms | Existing S1 and S7 (`docs/perf/2026-10-25-full.md` lines 11, 29). Must not regress. |
| `@` query to rows, local server, 100k-file repo (warm index) | p95 ≤ 100 ms | New S12 gate: synthetic 100k-file repo, 50 queries. |
| `@` first query, cold index, 100k files | ≤ 500 ms (partial result allowed) | S12 cold run. |
| `@` query at 200 ms RTT | typing never stalls; rows ≤ RTT + 100 ms | S12 with the bench proxy (`tools/bench/src/bench-proxy.ts`). |
| Stash save then box cleared | ≤ 300 ms after confirm, local server | S11 timer from click to cleared box. |
| Server RSS with an `@` index | ≤ 250 MiB total (existing S3 cap) | S3 with S12 running. |
| Client heap growth from composer | within existing S3/S4 caps (+16.8 MiB) | S3, S4. |
| Bundle added by composer menus | ≤ 15 KB gzip, no new dependency | Build size report. |

## Their bugs to avoid
- Stash is browser-local, so different clients on one environment hold different stashes: `pingdotgg/t3code#7626`. Lesson: server-owned (B10).
- Desktop update emptied local storage and lost stashed prompts and drafts: `pingdotgg/t3code#15032`. Lesson: do not rely on browser storage alone for stash.
- T3 clears the box only after a durable write (`t3code/apps/web/src/promptStashStore.ts:92`); a memory fallback is not durable. Copy that rule (B8).
- History "does not work" for some providers because it is built from messages only for certain ones: `pingdotgg/t3code#21213` (reported as context loss; unconfirmed in code). Lesson: test history for every agent.
- Command lists missing plugin and mod commands: `pingdotgg/t3code#17418`, `#22601`, `#23507`, `#19155`. Lesson: show what the agent reports, test each agent, and show when the list is incomplete.
- `@` closes on spaces: `#15156`. Symlinks missing: `#24547`. "No matches" with an open project: `#7557`.
- An agent's message to another thread ran skills it merely mentioned: `#24667`. Lesson: only text the user typed or picked can start a command.
- Mobile composer loses focus after picking a skill: `#10956`.
- T3 index silently cuts at 25,000 entries (`t3code/apps/server/src/workspace/WorkspaceSearchIndex.ts:34`); say so when results are cut.
- Zeron: public issues could not be searched (`gh` returned no access to `zeronsh/comet`). No issue evidence from Zeron.

## Hard constraints
- Native Claude Code, Codex, OpenCode and Pi only. Commands and skills come from the agent itself. Do not invent commands or change the agent's own session.
- A sent prompt stays exactly what the user typed. A picked `@` path or skill is text in the prompt, not a hidden change.
- Server owns durability for stash. Browser storage is a cache only, never the single copy.
- File search is limited to the chat's project folder (and its worktree). It must never return paths outside it, follow a link out of it, or read file contents for the picker.
- User text (queries, stash text) is data: sanitised and size-capped on the server.
- Client menus add no dependency over 15 KB gzip. Each React component under 200 lines (`ENGINEERING.md`).
- Auth: stash and file search use the same token as other `/v1` routes.

## Acceptance checklist
- [ ] Empty box, ArrowUp fills last prompt; ArrowDown past newest clears (B1)
- [ ] Non-empty draft or attachment: ArrowUp only moves the caret (B2)
- [ ] 3-line draft: ArrowUp on line 2 moves caret, on line 1 does not recall unless empty (B2, B3)
- [ ] Japanese IME: typing `/` or `@` mid-composition opens nothing; Enter confirms the IME, does not send (B4)
- [ ] Phone: Recall button works; no arrow key needed (B6)
- [ ] Stash a draft, reload, open on a second device: entry is there; restore appends, never overwrites (B8, B9, B10)
- [ ] Stash save failing offline leaves the text in the box (B8, edge cases)
- [ ] 21st stash entry drops the oldest and says so (B10)
- [ ] `/` shows Markhor commands plus the agent's own for Claude, Codex, OpenCode, Pi; an agent with none shows Markhor only (B14, B18)
- [ ] `/usr/bin` and a URL open no menu; agent commands hidden mid-message (B15, B16)
- [ ] Enter with menu open picks the item; Escape closes and keeps text (B17)
- [ ] Failed command read shows "unavailable", Markhor commands still work (B19)
- [ ] `@` finds `src/a b/file.ts` across the space; ignored files hidden; symlinked file shown (B23, B24)
- [ ] Late answer for an old query never replaces new rows (B25)
- [ ] 100k-file repo `@` meets S12 budget; cut results say so (B26, budget)
- [ ] S1, S7 and S3 gates unchanged; new S11 and S12 gates pass (budget)

## Not verified
- Zeron prompt history, stash and per-chat draft persistence: searched `crates/ui` and `crates/engine`, nothing found; not proven absent in other crates.
- Zeron's exact ArrowUp handling (keybinding at `comet/crates/ui/src/composer.rs:1630` is caret movement only).
- Which Claude, Codex and OpenCode protocol calls give the command list in Markhor's adapters; only Zeron docs and T3 contracts were read.
- Zeron's real memory and latency on a 100k-file repo; no run done.
- Whether the web bench can drive a 100k-file fixture (S12 is new and unbuilt).
- Zeron issues (no repo access).
