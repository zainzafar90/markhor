# Step rows fold like the Claude app

Zain's direction (14 November 2026): the steps an agent takes between messages should read as in the Claude app,
on desktop and phone. Target: `docs/design-refs/step-fold-claude-mobile.jpg`. Before: `step-rows-markhor-web-before.png`
(web) and `step-fold-markhor-ios-before.png` (iPhone).

## One row for every step or run of steps

- Shape: a small icon, then the summary in muted text, then a chevron straight after the text. Nothing on the far
  right. The row starts at the left edge of the message text. Single steps and groups use the same row.
- A single step shows what it did: the agent's own description when it gave one, else the step in words
  ("Read features-alternating.png"), cut to one line.
- A run of steps shows a count in words, joined by commas: "Ran 2 commands, read 5 files, used a tool". A failure
  adds "1 failed" and a red mark after the text.
- Icons: terminal for commands, eye for reads, pencil for edits, the list icon for a mixed run, the agent mark for a
  message from a sub-agent.
- Tap, Enter or Space opens the row; the steps list under it, indented once. Open or closed is kept while the chat
  is on screen. Closed is the default, also while the run is working: then the row shows the count and the current
  step's words, and the icon is the working mark.
- Opening or closing never moves the rows above it.

## Work the agent starts on its own

When a parked agent wakes itself (a background job ended), Markhor records each tool call as a text line,
"Used Bash: …" (`ConversationParkedToolCall`). Clients fold consecutive lines of that kind into one row of the same
shape, counted from the tool names (Bash is a command, Read a read, Edit and Write an edit, anything else a tool).
Opening it lists the lines. The lines are not centred.

## Not in this change

Recording self-started work as a real turn (so the chat shows working), which stays in `docs/debt.md`.
