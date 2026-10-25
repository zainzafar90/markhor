# Waves 4 to 6: Zain's decisions

2026-10-26. Answers to the open questions in the wave 4, 5 and 6 indexes. These win over any "pick" in a spec.

| # | Wave | Question | Decision |
|---|---|---|---|
| 1 | 4 | File editor save model | Explicit Save and Cmd-S, autosave off (Zeron's way) |
| 2 | 4 | Save conflicts | Refuse, then offer Compare, Reload or Overwrite after a confirm |
| 3 | 4 | File writes from any paired device | Allowed, with a per-environment "Allow file edits" switch, on by default |
| 4 | 4 | Diagram engine | Mermaid.js in a sandboxed frame, lazy-loaded, must pass S33 |
| 5 | 4 | PR data source | `gh` CLI only; Zenro never reads or holds a GitHub token |
| 6 | 5 | Terminal access | Per-device switch, off by default; hub does not forward Mac terminals |
| 7 | 5 | Phone preview of a VPS dev server | open: Zain asked how streaming and the gateway differ |
| 8 | 5 | Voice on the phone | Browser recognizer only after the dictation opt-in that names where audio goes |
| 9 | 5 | Agent MCP server | open: Zain asked for it to be explained again |
| 10 | 5 | CLI updater and login | open: Zain asked why this over T3's way |
| 11 | 6 | Continue in another agent | **Same chat** (like T3 and Zeron), not a new linked chat. The continue spec must be rewritten: an in-place agent switch between turns, a "Switched to <agent>" divider, the new agent starts a fresh native session seeded with a summary. This reverses the phase 5 non-goal. |
| 12 | 6 | Move a chat between machines | open: Zain asked what it means |
| 13 | 6 | Multiple accounts | open: Zain asked how it works and how T3 adds accounts |
| 14 | 6 | Sharing | open: Zain asked what it is for |
| 15 | 6 | Spaces | Dropped: projects already cover it. Remove the spaces lane from wave 6. |
