# Agents can show files and suggest a next step

Two tools an agent can call so a chat reads like a finished hand-over: `show_file` puts a file card in the chat, and
`next_step` ends a turn with a short recap, one question and up to two reply buttons. Both are on by default per
project (Zain's decision, 14 November 2026, after first shipping them off). Zain approved the choices below on
14 November 2026.

## What others do

- **T3 Code** has no tool for either. It shows an image only when the agent writes one in markdown or a tool
  returns one, through a signed URL that lasts an hour. No recap or reply buttons at turn end.
- **Zeron** has `show_image` (`crates/mcp/src/tools.rs`): images only, 10 MB, copied into the chat. No recap or
  reply buttons.
- We match Zeron on images, add other files, and are first with the turn-end box. No code is ported.

## The switch

- A second per-project switch, separate from "Agents can start chats" (`enabled`). Label: **Agents can show files
  and suggest a next step**. Help: "On by default. Lets Claude Code and Codex in this project put files in the
  chat and end a turn with a recap and reply buttons. Not available to OpenCode
  or pi yet."
- Storage: a new column `show_enabled` on `project_agent_tools` (0 or 1, default 1) through the migration chain
  (version 72 adds it; version 74 sets every row to 1 and makes a missing row read as on, each with its undo test).
  "Agents can start chats" (`enabled`) stays off by default.
- Contract: `ProjectAgentTools` and its reply gain `show: bool`. Older servers omit it and readers treat that as
  `false`.
- The agent MCP server attaches to a turn when either switch is on. `tools/list` and the admit check offer the
  chat tools only when `enabled` is on, and the two new tools only when `show_enabled` is on. Flipping either
  switch revokes the project's tokens and journals the change, as today.
- Warm parking (code, not D71): a tools turn parks like any other. Its token is kept parked and the next turn reuses
  the agent and the token (`warm-park.rs` `can_adopt`, `settle_token`). Only a changed launch setting starts fresh.
- Claude Code and Codex only, as for the existing tools.

## Own MCP servers

Measured with real Claude Code 2.1.3xx, first turn of a new chat: with Markhor's tool server attached the CLI waited
about 8 s before its first `system init` line (run.started 8.2 to 8.4 s, first text 9.3 to 11.5 s), because it waits
for the user's other configured MCP servers; Markhor's server answered in 0.5 s. With `--strict-mcp-config` before
`--mcp-config`: run.started 1.2 s, first text 2.7 s. Dropping `--allowedTools` (8.4 s) and
`MCP_CONNECTION_NONBLOCKING=true` made no difference.

- A third per-project switch, **Also load my own MCP servers**, off by default (Zain's decision, 14 November 2026).
  Column `own_mcp_enabled` on `project_agent_tools` (version 75, with its undo test); the contract field is `own_mcp`.
  Older servers and clients omit it and readers treat that as `false`, as for `show`: an older client that POSTs
  without it sets it back to off.
- Off: a Claude Code turn that gets Markhor's tool server is spawned with `--strict-mcp-config --mcp-config <file>`,
  so only Markhor's server loads. On: today's arguments, so the user's servers load and the first message can start
  about 8 s later.
- Measured again on 15 November 2026 with only Markhor's tool server: first word 1.8 s.
- Unchanged: turns with no Markhor tool server (both tool switches off, other agents) load the user's servers as
  before. Codex is unchanged: it has no load-only-one-server switch (see `docs/debt.md`).
- The switch matters only while the chat or show switch is on; the web row is disabled otherwise.
- Applies from the next cold start of a chat's agent. A flip is journaled and revokes the project's tokens like the
  other two, so a parked warm agent can no longer adopt its token and the next turn starts a fresh agent with the new
  arguments.

## `show_file`

Arguments: `files` (1 to 4 paths) and `caption` (optional, at most 200 characters).

- Each path is resolved against the chat's settled folder (its worktree or project folder). An absolute path
  inside that folder is made relative. Every path then passes `relative_file` and is opened by a no-follow walk under
  the pinned folder (`open_unlinked`): any symlink on the way, even one pointing inside, is refused as outside, so an
  agent learns nothing about paths beyond the folder. The file must be a regular file.
- Any path that fails refuses the whole call with a message the agent can act on, for example: "`/tmp/shot.png` is
  outside this chat's folder. Save or copy the real file inside the project and call
  show_file again." Nothing is copied.
- The result is JSON text: `{"files":[{"path":"…","size":123,"kind":"image"|"file"}],"caption":"…"}`. `kind` is
  `image` when the bytes sniff as an image the `/image` route serves; otherwise `file`. The server writes nothing.
- It never asks for approval (`read_only: true`: it changes no state).

## `next_step`

Arguments: `recap` (required, at most 300 characters), `question` (optional, at most 100) and `replies` (optional,
at most 2, each at most 24 characters). `replies` without a `question` is refused.

- The result is the trimmed arguments as JSON text, so every client reads one validated shape.
- It never asks for approval and writes nothing. It does not change the chat's status: the chat is not "needs
  attention", and notifications keep their fixed text ("Finished"). Chat text never reaches a lock screen.
- The tool description tells the agent to call it once, as the last thing before its final message.

## In the chat (web)

Both are ordinary `tool` blocks (`mcp__markhor__show_file`, `mcp__markhor__next_step`), read from the block's
output, never from its arguments. A result that is cut, is not JSON or has `is_error` falls back to the normal
tool row. No new block kind, so phones that have not updated still load the chat.

**File card**
- Stands alone (not grouped with other tool steps) and stays visible when a finished turn folds, like the plan
  card.
- An image shows as a thumbnail from the existing `/image` route and opens full size on tap. Any other file shows
  its name and size and opens in the file viewer. The caption sits under the card.
- A file that is gone, too large (over 8 MiB for images) or unreadable shows the name with "not available". The
  thumbnail box has a fixed size before the image loads: no layout shift.

**Closing box**
- Shown above the composer, only when: the newest turn has finished (completed), that turn called `next_step`,
  and nothing was sent after it. The last call in the turn wins.
- It shows the recap, then the question with its reply buttons. A recap alone shows without buttons.
- A button sends its text as a normal queued message, with a command id derived from the block id and the button's
  position, so a double tap sends once. The box goes as soon as anything is sent or a run starts.
- It does not show for failed or interrupted turns, and it is not repeated in the scrollback.
- It must not move the composer's text field when it appears.

## Phones

Phase 1 is the server and the web UI, which also covers Markhor in a phone browser. In the native apps the two
tools show as ordinary tool steps until phase 2 (a project-image read in `mobile-core`, a card row and a box on
iOS and Android). Phase 2 is logged in `docs/debt.md`.

## Edge cases

- The switch is turned off mid-turn: the next call is refused, as for the chat tools.
- The chat's folder moves or its worktree is removed: cards show "not available".
- Any symlink, `..`, a directory, or a path over the limits: refused, with no file contents in the
  message.
- `show_file` is called many times: each call is one card; the per-chat call budget (120 a minute) applies.
- The agent calls `next_step` and then keeps working: the box still shows only when the turn ends completed.
- Text limits are counted in characters after trimming; over the limit is refused, not cut.

## Budgets

- No new process, timer, table or event. One column, two tools.
- Agent tokens: the two tool descriptions and schemas together stay under 1,400 characters, and are sent only
  when the switch is on.
- A card adds no request until it is on screen; an image is one `/image` read, cached as step images are.
- Transcript scroll and fold benchmarks in `tools/bench` do not regress.

## Not in this change

- Copying a file's bytes into the chat so a card survives deletion (Zeron does this).
- Files outside the chat's folder, and reference folders.
- The recap as notification text.
- OpenCode, pi, Cursor and ACP agents.
