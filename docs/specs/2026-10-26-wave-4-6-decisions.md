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
| 7 | 5 | Phone preview of a VPS dev server | Zenro's gateway on the tailnet, one port per preview with a cookie sign-in; no server-side browser streaming |
| 8 | 5 | Voice on the phone | Browser recognizer only after the dictation opt-in that names where audio goes |
| 9 | 5 | Agent MCP server | Build it: off by default per project, loopback only, as a pilot |
| 10 | 5 | CLI updater and login | T3's way (each CLI's own updater, its own login) plus login from a terminal tab; Zenro never reads credentials |
| 11 | 6 | Continue in another agent | **Same chat** (like T3 and Zeron), not a new linked chat. The continue spec must be rewritten: an in-place agent switch between turns, a "Switched to <agent>" divider, the new agent starts a fresh native session seeded with a summary. This reverses the phase 5 non-goal. |
| 12 | 6 | Move a chat between machines | Build it: uncommitted changes as a patch into a new worktree, new native session seeded from Zenro's own transcript; copying the native session file stays Later (B9) |
| 13 | 6 | Multiple accounts | T3's way: a config folder per account (CLAUDE_CONFIG_DIR, CODEX_HOME), the CLI's own login fills it; never Zeron's swap of the live login |
| 14 | 6 | Sharing | File export only (Markdown or HTML, redacted); no links, no public route |
| 15 | 6 | Spaces | Dropped: projects already cover it. Remove the spaces lane from wave 6. |
