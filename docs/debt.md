# Debt register

Review findings we chose to carry so the feature waves keep moving. Details live in each review doc; this file is
the index. Newest first. P1 items are marked **fix before deploy**: they must be fixed before that feature reaches
the VPS or the Mac, but they don't block the next wave.

Format per entry: feature, review doc, counts by priority, one line per P1, status.

| Opened | Feature | Review | P1 / P2 / P3 | Status |
|---|---|---|---|---|
| 2026-10-25 | Scripts, go to file, favourites | `research/2026-10-25-scripts-files-favourites-review-codex.md` | 6 / 13 / 1 | open. **Fix before deploy:** script exit doesn't guarantee its process group is gone; a run can stay "running" without launching; shutdown doesn't wait for script cleanup; boot recovery drops unresolved script ownership; file listing limits don't bound memory or work; ⌘K scripts/files act on the primary server, not the chat's server. |
| 2026-10-25 | Layout parity | `specs/2026-10-25-wave-2-layout-parity.md` | 0 / 4 / 1 | open, unverified rather than known broken. P2s: iOS keyboard (`visualViewport` sizing, scroll reset) never run on a device; S17 runs on Chromium only (WebKit not installed, no trace there); safe-area insets not seen on a notched device; diff sheet focus is not trapped (sheet is non-modal by design). P3: B10 draggable widths not built. |
| 2026-10-25 | VPS hub | `research/2026-10-25-hub-review-codex.md` | 1 / 6 / 0 | open. **Fix before deploy:** revoking a device leaves its push subscription active (also in problems log). P2s: idle connection pool never evicts, timeouts end at headers, credential files read on every request. |
| 2026-10-25 | Phone push | `research/2026-10-25-push-review-codex.md` | 3 / 12 / 0 | open. **Fix before deploy:** turning notifications off can be undone by a background resync; a lost subscribe reply leaves pushes on while the UI says off; lock-screen titles show the chat title (chat content). |
| 2026-10-25 | Motion pass | `research/2026-10-25-motion-review-codex.md` | 2 / 9 / 1 | **closed** 2026-10-25: all 12 fixed (merge after `worktree-agent-aa3769429bbc76826`), 724 web tests, bench 27/27 three runs, S3 client B 33.4 ms. Unverified in a real browser: reduced motion flipped mid-reply, approval chip click. |
| 2026-10-25 | Warm chats | `research/2026-10-25-warm-chats-review-codex.md` | 4 / 8 / 2 | fixed on `worktree-agent-a60e3002fe1c42e92` except two carried P2 gaps: no parent-death watchdog, so descendants of a crashed server's agents survive when their leader is already gone (boot now leaves such a group alone and keeps its row, never signals it); a launch-setting change still kills a busy parked agent (gracefully) instead of refusing. Live CLIs unverified: Claude `command_lifecycle`, `background_tasks_changed`, `set_model`, `apply_flag_settings`; Codex per-turn `turnId` on every notification. |
