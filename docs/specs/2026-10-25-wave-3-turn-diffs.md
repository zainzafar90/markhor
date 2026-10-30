# Wave 3: Per-turn diffs

2026-10-25. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @18460f7.

## Goal
Every finished turn shows what it changed in the folder, file by file, without asking the agent. A running turn shows "so far". This is built on [checkpoints](2026-10-25-wave-3-checkpoints.md) and reuses the existing diff pane.

## Behaviours

B1 (Must). A finished turn with changes ends with one row: "Changed 3 files +40 −12". Click or tap opens the diff pane scoped to that turn. The row is drawn from the checkpoint's stored file summary, so painting it runs no git. A turn with no changes shows no row.
Source: T3 shows a changed-files tree in the timeline (`t3code/apps/web/src/components/chat/ChangedFilesTree.tsx`, opens via `onOpenTurnDiff`). Checkpoint summary in checkpoints B6.

B2 (Must). The diff pane gets a scope picker: "All changes" (today's working tree vs merge-base), "This chat" (the first turn's start to the newest finished turn's end, or to now while a turn runs), "Latest turn" and "Turn N" (a list of turns, newest first, each with its prompt's first line). The scope is per chat and remembered while the chat is open.
Source: T3 "Latest turn" / "Turn N" / "Uncommitted" / "Changes" (`t3code/apps/web/src/components/DiffPanel.tsx:286-300,644-690`). Zeron scopes WorkingTree / Branch / Latest turn / History / Commit (`comet/crates/ui/src/changes.rs:878-912`).

B3 (Must). A turn diff is the turn's start tree against its end tree. The first reply is the file list only (path, status, counts, `binary`, `too_large`, the end tree id; 500 files). Each file's patch comes from `GET /conversations/{id}/turn-diffs/{run_id}/patch?to=&path=&old_path=&tree=` with the same `text`, `binary` or `too_large` and the 256 KiB per-file cap (Zain, 2026-10-26). A "now" scope passes the list's `tree` so every patch reads the snapshot its list named. `DiffFileView` is reused.
Source: Markhor `DiffReply`, `DiffFile`, `DiffPatch` and caps (`crates/contract/src/git.rs:6-25`). T3 returns one unified patch string capped at 10 MB (`t3code/packages/contracts/src/checkpointDiff.ts:6-47`; `t3code/apps/server/src/checkpointing/CheckpointDiffQuery.ts:223-253`). Zeron caps the patch at 3 MiB (`comet/crates/engine/src/diff_sync.rs:70`).

B4 (Must). The label is honest: "Changes in the folder during this turn. May include edits not made by the agent." If HEAD moved during the turn (the agent committed, or a pull), it also says "HEAD moved abc123 → def456 during this turn". The diff stays content against content.
Source: Zeron has no attribution either; it diffs start against now (`diff_sync.rs:1998-2070`). T3 runs a 4-call "authored paths" filter to drop pulled files (`t3code/apps/server/src/vcs/GitVcsDriver.ts:1202-1247`) and silently falls back to the full diff on any error (`CheckpointDiffQuery.ts:212-221`).

B5 (Must). Untracked files that were new in the turn show as added, with full content, under the same caps. Files the checkpoint skipped (too big or past budget) are listed as "not tracked by checkpoints". They are never shown as unchanged.
Source: Zeron "skipped" list (`comet/crates/engine/src/diff_sync/turn_snapshot.rs:44-60`). Markhor today builds added patches for untracked files (`crates/server/src/git/git-diff.rs:104-138`).

B6 (Must). Missing snapshots:
- With no end snapshot (crash), the next turn's start stands in, labelled "Shows up to the next turn's start".
- With no start snapshot, the row reads "Changes not saved for this turn" with the reason.
- After retention drops a checkpoint, it reads "No longer kept".

B7 (Should). The running turn has a "So far" scope: the turn's start against the working tree now. It refreshes after file-edit tool results, at most once every 2 s, and only while the pane is open.
Source: Codex streams `turn/diff/updated` (codex 0.164 binary strings), but other agents don't. We use one method for all.

B8 (Should). Each file row in a turn diff has "Open" (in the file viewer or editor, [open in editor](2026-10-25-wave-3-open-in-editor.md)) and "Restore to before this turn" (one-file restore through checkpoints, with the same dry-run warning).

B9 (Should). A range scope "Turns 3 to 5" (start of 3 to end of 5).

B10 (Should). Line comments on a turn diff go to the composer tray ([reply comments](2026-10-25-wave-3-reply-comments.md) B8).

B11 (Later). Side-by-side view, an ignore-whitespace toggle and word diff. T3 ignores whitespace by default (`CheckpointDiffQuery.ts:92`). We show the real change by default.

## Markhor today
- One diff: `GET /conversations/{id}/diff` gives the working tree vs `merge-base HEAD <base>` (`crates/server/src/http/git-routes.rs:13-26`; `crates/server/src/git/git-diff.rs:17-47`). It is "never stored" (`git-diff.rs:16`).
- Pipeline: name-status, numstat and an untracked listing, with patches streamed per file (`git-diff.rs:49-84`; `crates/server/src/git/git-diff-stream.rs:1-60`) and caps applied by `PatchBudget` (`crates/server/src/git/git-diff-parse.rs:66-86`).
- Quirk: name-status and numstat are joined by list position (`git-diff.rs:68`). The turn diff should take counts and status from one parse, or join by path.
- Web: `apps/web/src/git/use-diff.ts`, `diff-pane.tsx`, `diff-file-view.tsx`, `diff-summary.ts`, `changes-card.tsx`. There is no scope picker yet. The new scope is a query parameter on the same route, or a sibling route `/turns/{run_id}/diff`.

## Edge cases
- Big turns: 2,000 files changed by a formatter. Show the first 500 by path with "and 1,500 more", plus the totals from the summary (which is not capped).
- Renames show as renames when git detects them (`-M`, as today). A file deleted and re-created reads as modified.
- Binary files read "Binary file changed" with old and new sizes.
- Two devices: each picks its own scope. Data comes from the server.
- VPS vs Mac: the same. The diff runs where the folder is. Peer-forwarded reads follow the existing peer route.
- Offline client: the cached turn rows still paint from the snapshot. Opening a patch shows the offline state.
- A worktree chat whose folder was removed: the summary rows stay, and opening a patch says "folder removed". Patches come from the store, not the folder, so they may still open. Only "Restore" needs the folder.
- A rewound turn: its diff row shows in the shown-again rows, read-only, with "rewound".

## Performance budget (S22)
| What | Target | How measured |
| --- | --- | --- |
| Turn rows on a 1,000-turn chat | 0 git calls; summary from rows | S22 server trace |
| Open a 200-file turn diff: file list | p95 ≤ 100 ms server | S22 |
| First patch painted | p95 ≤ 300 ms | S22, frame-aligned like S7 |
| "So far" refresh on the 10k-file S19 repo | ≤ 1 per 2 s, p95 ≤ 150 ms server | S22 during a fake stream |
| First response size for a 500-file turn | ≤ 64 KiB list without patches; patches on demand | CDP like S5 |

## Their bugs to avoid
- T3's truncated state is shown only for branch diffs, not turn patches (`DiffPanel.tsx:351`). Lesson: every capped reply says it is capped.
- T3 degrades to an unfiltered diff on error without saying so (`CheckpointDiffQuery.ts:212-221`). Lesson: errors are shown.
- Zeron's "Latest turn" is lost on restart, and a steer resets it (`diff_sync.rs:157-161`, `comet/crates/engine/src/sessions.rs:1294-1297`). Lesson: stored checkpoints, and no re-snapshot on steer (checkpoints B1).

## Left out on purpose
T3's git-import filter (B4), its 1,179-line DiffPanel with stacked and split views, and Zeron's History and Commit scopes. Branch and commit history belong in [git actions](2026-10-25-wave-3-git-actions.md) if ever.

## Hard constraints
- No new diff renderer. Reuse `DiffFileView` and the caps in `crates/contract/src/git.rs`.
- Turn diffs read only from the checkpoint store and never touch the checkout, except "So far", which reads the working tree read-only.
- Files under 200 lines. The scope picker is its own component.

## Acceptance checklist
- [ ] A turn that edits 3 files ends with "Changed 3 files +A −D"; a turn with none shows nothing (B1).
- [ ] The scope picker switches between All, Latest turn and Turn N (B2).
- [ ] Caps, binary and too_large behave as in the All-changes diff (B3).
- [ ] A turn that commits shows "HEAD moved" and still lists the content changes (B4).
- [ ] New untracked files show as added; skipped ones are listed (B5).
- [ ] Missing start, missing end and dropped checkpoints each show their label (B6).
- [ ] "So far" updates during a run, at most every 2 s (B7).
- [ ] The S22 gates pass; S1 to S8 don't regress.

## Not verified
- The S22 targets are proposals. How long tree-to-tree diffs take through an alternate object store on the 100k-file repo was not measured.
- Whether Codex's `turn/diff/updated` matches our start-against-now diff. Not needed, but it would be a cross-check.
