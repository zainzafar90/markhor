# Design inputs

Reference images Zain picked. Use them as the target look, not as specs to copy pixel for pixel.

## Direction (Zain, 2026-10-25)

- **Light theme:** the chat panel, composer and sidebar from `maxwell-light-chat-sidebar.webp`: warm off-white
  ground, quiet sidebar with counts, threaded agent messages, suggested steps with one primary action, a right panel
  of stacked sections.
- **Dark theme:** the separation and contrast from the Vektra shots: near-black ground, clearly separated surfaces,
  monospace uppercase labels and IDs, status as small uppercase tinted badges (published, in review, draft, retired),
  tabular numbers, a detail panel with label/value rows and a warning callout.
- **Personality:** sharp edges, not rounded: small or zero corner radii, hairline borders, the engineered feel of the
  Zed editor. Components from the light references, structure and contrast from the dark ones.

| File | What to take from it |
|---|---|
| `question-card-reference.png` | Question card: the question in a header band; one full-width row per option with a radio, label and grey description, divided by thin lines; "Other" as its own row; Skip and Submit bottom right, Submit showing its ⌘↵ shortcut; a "Needs your input" pill with an amber dot below the card. |
| `claude-sidebar.webp` | The sidebar Zain likes most: clean. Top actions (New, Search, Artifacts, Routines), Pinned, chats grouped by project, Recents; quiet per-row signals (branch, PR count, unread dot); account at the bottom. |
| `claude-session-panel.webp` | Right-side session panel in folding cards: environment (machine, folder, branch, remote control), context use, outputs, changes with Create PR, background tasks, connectors. |
| `codex-home-rail.webp` | Thin icon rail beside the sidebar for top-level modes; empty state "What should we work on?" with chips under the composer (folder, files, plugins). |
| `codex-project-sidebar.webp` | Projects as folders with their chats nested and "Show more"; Recents below. |
| `claude-run-commands-terminal.webp` | Run (▶) and copy buttons on shell code blocks; a docked terminal pane with tabs (Terminal, dev server) where the command runs; session panel lists Outputs (files the agent touched); composer footer shows permission mode (Auto) and model plus effort. |
| `maxwell-light-chat-sidebar.webp` | Light: sidebar with Inbox / Next steps counts, channels and chats; thread with agent posts and "Suggested next steps" (Approve, nothing sends until you approve); composer with context breadcrumb and Auto mode; right panel with status pill, momentum bar, plan, gates checklist, activity. |
| `vektra-dark-table.webp` | Dark: mono uppercase section labels, breadcrumb in caps, tabs with counts, dense table with mono IDs, uppercase tinted status badges, "Showing 1 to 10 of 42" pagination. |
| `vektra-dark-detail-panel.webp` | Dark: detail panel with label/value rows, numbered check sequence with mono values, amber warning callout, paired primary/secondary actions; header with shift status chip. |
| `t3-code-diff-pane.webp` | Two-line chat rows (project, title, branch or PR, age, agent); finished chats folded into "Settled (143)"; diff pane on the right picked by turn; composer footer showing worktree, PR and branch. |
