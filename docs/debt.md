# Debt register

Review findings we chose to carry so the feature waves keep moving. Details live in each review doc; this file is
the index. Newest first. P1 items are marked **fix before deploy**: they must be fixed before that feature reaches
the VPS or the Mac, but they don't block the next wave.

Format per entry: feature, review doc, counts by priority, one line per P1, status.

| Opened | Feature | Review | P1 / P2 / P3 | Status |
|---|---|---|---|---|
| 2026-10-25 | Find and minimap | none yet (self, wave-2 spec 4) | 0 / 6 / 2 | open. P2s: Cmd/Ctrl+F is fixed like every other shortcut (Zenro has no rebinding); find counts the markdown source, so link URLs and fence languages count but are not shown; in an older-messages window, other devices' new matches count only after Jump to latest; superseded find requests are not interrupted in SQLite; CJK runs match only as whole FTS tokens; Jump to latest after any jump stays near the page top (pre-existing). P3s: palette hits do not open find on their query; the strip has no previous/next turn buttons. |
| 2026-10-25 | VPS hub | `research/2026-10-25-hub-review-codex.md` | 1 / 6 / 0 | open. **Fix before deploy:** revoking a device leaves its push subscription active (also in problems log). P2s: idle connection pool never evicts, timeouts end at headers, credential files read on every request. |
| 2026-10-25 | Phone push | `research/2026-10-25-push-review-codex.md` | 3 / 12 / 0 | open. **Fix before deploy:** turning notifications off can be undone by a background resync; a lost subscribe reply leaves pushes on while the UI says off; lock-screen titles show the chat title (chat content). |
| 2026-10-25 | Motion pass | `research/2026-10-25-motion-review-codex.md` | 2 / 9 / 1 | **closed** 2026-10-25: all 12 fixed (merge after `worktree-agent-aa3769429bbc76826`), 724 web tests, bench 27/27 three runs, S3 client B 33.4 ms. Unverified in a real browser: reduced motion flipped mid-reply, approval chip click. |
| 2026-10-25 | Warm chats | `research/2026-10-25-warm-chats-review-codex.md` | 4 / 8 / 2 | fix round in progress (started before this register) |
