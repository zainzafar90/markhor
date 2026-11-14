# Work an agent starts on its own shows as real steps

When a parked Claude Code agent wakes itself (a background job ended) and carries on, Markhor records what it does as
text: its words as a parked reply and each tool call as one line, "Used Read: /tmp/shot.png"
(`crates/adapter-claude/src/parked-observe.rs`, `parked-tool-text.rs`, `crates/server/src/notes/notes-parked-*.rs`).
Zain's deesign agent on the VPS does most of its work this way, so on 14 November 2026 his chat was a column of
"Used …" lines with no previews, while the same work inside a turn shows as steps with thumbnails
(`docs/design-refs/step-fold-markhor-ios-before.png`; target `transcript-claude-desktop-steps-thumbs-tasks.png`).

## Behaviour

- A tool call made during a self-started burst is recorded as a tool step like any other: its name, its input
  preview, its result preview, whether it failed, and the images its result carried (kept as in
  `docs/specs/2026-11-14-tool-result-images.md`).
- The apps then show it with the same rows as a turn's steps: grouped, counted ("Read 3 files, ran 2 commands"),
  with thumbnails, and openable to its detail.
- The agent's own words in the burst stay a normal message.
- The burst has a clear start and end in the chat, so steps from two bursts do not merge, and a burst never merges
  into the turn before it.
- No command, receipt or queue entry is created for a burst: nothing the user sent started it. Stop still works
  on a burst as it does today.
- Old chats keep their "Used …" lines; clients keep folding those as they do now.
- Secrets are masked in previews exactly as for a turn's steps.

## Edge cases

- The agent is released or its process exits mid-burst: the steps recorded so far stay; an open step is closed as
  interrupted.
- A burst with only words and no tools: just the message.
- The server restarts: a later wake starts a new burst.
- An older phone or web client must still load a chat that has such steps.

## Budgets

No extra agent tokens, no timer, no new process. No new table unless the block model truly needs one; if a schema
change is needed it goes through the migration chain.

## Not in this change

Approvals inside a burst (they behave as today), and anything for Codex or OpenCode, which do not wake themselves.
