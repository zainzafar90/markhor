# Wave 3: Project search

2026-10-25. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @18460f7. Not chat find
(wave 2, exists) and not the palette's message search.

## Goal
Search the text of every file in the chat's folder and jump to a matching line. It is fast on a 100k-file repo, keeps no index, and runs no background process.

## Behaviours

B1 (Must). Cmd+Shift+F (Ctrl+Shift+F elsewhere) opens Project search for the open chat's folder. It is also in the palette. On phone it opens from the palette and the chat menu. Esc closes it and the query is kept for the session.
Source: T3 `mod+shift+f` → `projectSearch.toggle` (`t3code/packages/shared/src/keybindings.ts:171`). Zeron puts content search in its Cmd+K palette (`comet/crates/ui/src/shell/command_palette.rs:15-28`).

B2 (Must). Results are grouped by file: the relative path, then lines showing the line number and the line with matches highlighted. Long lines are cut to 300 characters around the first match. A file shows up to 20 matches, then "and 12 more in this file". The whole result is capped at 500 matches. When capped it says "500+ results, refine the search".
Source: T3 limit ≤ 500 and "N+ results in M files" (`t3code/packages/contracts/src/project.ts:262-292`; `t3code/apps/web/src/components/search/ProjectContentSearchDialog.tsx:240`). Zeron caps at 200, per file 3, preview 512 bytes (`comet/crates/engine/src/workspace_files.rs:41-44`; `comet/crates/engine/src/workspace_search.rs:101-121`).

B3 (Must). The default is plain text, case-insensitive. Toggles: Case, Whole word, Regex. A bad regex shows an inline error and sends nothing more until it is fixed.
Source: T3 toggles and `regexFallbackError` (`ProjectContentSearchDialog.tsx:108-110,174-190`; `t3code/apps/server/src/workspace/WorkspaceSearchIndex.ts:490,518`). Zeron is plain only (`workspace_search.rs:342-350`).

B4 (Must). Scope:
- Tracked files plus untracked files that aren't ignored, so `.gitignore` is respected.
- Binary files are skipped.
- `.markhor-worktrees` is excluded, and so is `.git`.
- A non-git folder is searched with the same rules minus gitignore.

Source: Markhor's file list and diff use the same rules (`crates/server/src/files/folder-files-list.rs:17-45`; `crates/server/src/git/git-diff.rs:143-157`). Zeron drops `.git` and symlinked paths (`workspace_files.rs:1489-1494`).

B5 (Must). The server runs `git grep` in the chat folder, using `--no-index` for non-git folders. The query is passed as data after `-e` and the path list after `--`, so it can never become an option. Fixed flags: line numbers, column, `-I` (skip binary), and a per-file max count.
- Output is read with a byte cap of 2 MiB and the process is stopped at the cap.
- A 5 s timeout returns what was found, marked partial.
- A dropped request kills the process.

The existing runner has no shell, sets the prompt-off env and kills on drop (`crates/server/src/git/git-command.rs:61-78`). But it buffers all stdout with no cap (`git-command.rs:99-123`), so it needs a capped reader.
Source: Markhor. T3 and Zeron both embed a native `fff` index (`t3code/apps/server/package.json:39`; `comet/crates/engine/src/workspace_search.rs:24-29`). Left out, see below.

B6 (Must). Typing debounces 150 ms. Only the latest query's answer paints, and an older request still in flight is cancelled.
Source: T3 debounce 120 ms (`t3code/apps/web/src/state/queries.ts:40-43`). Zeron 80 ms (`command_palette.rs:593-633`).

B7 (Must). Opening a result:
- Enter or a click opens the file viewer at that line ([open in editor](2026-10-25-wave-3-open-in-editor.md) B3).
- Cmd+Enter or Cmd-click opens the editor.
- Arrow keys move through results.
- "Insert into message" adds `path:line` to the composer.

Source: T3 opens its right panel at the line (`ProjectContentSearchDialog.tsx:159`).

B8 (Should). An "in:" path filter (`in: src/ui`) and a "Search reference folders too" toggle.

B9 (Should). The search panel shows the folder and machine it searched ("markhor on vps"). The answer is the same from any device.

B10 (Later). Replace across files (the agent does edits), saved searches, and fuzzy file-name search (the palette Files list covers names).

## Markhor today
- There is no content search of files (not found in code). `/v1/search` is message search over FTS5 (`crates/server/src/search/search-read.rs:13-17`). `/conversations/{id}/find` is in-chat find (`crates/server/src/find/find-read.rs:16`).
- `rg` is neither bundled nor referenced. `git` is already required.
- The file viewer and its read API are reused (`apps/web/src/files/file-viewer-dialog.tsx`; `crates/server/src/files/folder-file-read.rs`).
- The palette already hosts lists with keyboard nav (`apps/web/src/palette`). The panel follows its row style.

## Edge cases
- 100k-file repo: `git grep` uses worker threads and the OS page cache. Cold disk is slower (see budget). The UI shows "Searching…" after 300 ms, never a frozen box.
- A query of 1 or 2 characters searches only after 300 ms idle, and caps fast.
- A query over 256 chars is refused inline (T3 and Zeron use the same cap: `project.ts:19`; `comet/crates/engine/src/rpc.rs:4031-4035`).
- A regex that is very slow is stopped by the 5 s timeout and marked partial.
- Non-UTF-8 lines are shown lossy. CRLF lines are trimmed.
- Symlinked folders are not followed. Submodule contents are not searched (Should: `--recurse-submodules`).
- Offline client: the panel says "Not connected". Results already shown stay.
- Two devices: each runs its own query. Nothing is shared.
- VPS vs Mac: same command. The VPS reply goes over the network, so it stays under 256 KiB (budget).
- Worktree chats search their own worktree, not the project folder.

## Performance budget (S26)
| What | Target | How measured |
| --- | --- | --- |
| 100k-file repo (the S12 repo), common word, warm page cache | p95 ≤ 400 ms to first paint | S26 Playwright: type, measure until rows paint |
| Same, rare word | p95 ≤ 250 ms | S26 |
| Same, cold cache (first query after boot) | ≤ 1.5 s | S26 after `purge` (Mac) / `drop_caches` (VPS) |
| Response size | ≤ 256 KiB | CDP like S5 |
| Server RSS during a search | +≤ 16 MiB | process sample |
| Cost with the panel closed | 0: no index, no watcher, no timer | S6 idle |

## Their bugs to avoid
- Zeron warms an index on focus and evicts it after 15 min idle, so the first search after a pause is cold anyway (`comet/docs/performance-workspace-search.md`; `workspace_search.rs:33-54`). Lesson: with no index there is nothing to warm or evict.
- T3 converts byte offsets to UTF-16 per match with a fresh `Buffer` (`WorkspaceSearchIndex.ts:245-255`). Lesson: compute highlight ranges on the client from the line text.
- T3's whole-word is a JS post-filter that needs bigger raw pages (`WorkspaceSearchIndex.ts:257-274,484-487`). Lesson: `git grep -w` does it in one pass.

## Left out on purpose
The `fff` index in both references: native code, 25k-entry or 16 MiB caches, a watcher per index, an LRU of 7 indexes, and `malloc_trim` (`workspace_search.rs:33-54,603-677`). `git grep` is already on every machine Markhor runs on. If S26 fails on the 100k repo, the next step is `rg` as an optional tool, not an index.

## Hard constraints
- User input never reaches a shell or an option position. The query goes after `-e`, and paths go after `--`.
- Contract change (search request and reply) through the integrator.
- Each file is under 200 lines: `project-search-run.rs`, `project-search-parse.rs` (pure, tested), `project-search-panel.tsx`, `use-project-search.ts`.

## Acceptance checklist
- [ ] Cmd+Shift+F opens the panel on desktop; the palette opens it on phone (B1).
- [ ] Grouping, the 300-char cut, the per-file cap and the 500 cap show (B2).
- [ ] Case, word and regex toggles work; a bad regex shows an error (B3).
- [ ] Ignored and binary files are not matched; a non-git folder works (B4).
- [ ] A query starting with `-` or containing `$(…)` is searched as text (B5).
- [ ] A stale answer never paints over a newer one (B6).
- [ ] Enter opens the viewer at the line and Cmd+Enter opens the editor (B7).
- [ ] The S26 gates pass.

## Revision 2026-10-26: capped in-memory index (decision 8 of the wave-3 specs)
`git grep` failed S26 on 100k files (common word p95 2259 ms, rare word 3758 ms) because the disk scan is the limit. The server now keeps an in-memory index per searched folder. `git grep` stays as the fallback and the way a folder is listed. The goal line above ("keeps no index") and the idle-cost row no longer hold.

- **One index per folder**, built on the first search or a warm call (`POST /conversations/{id}/project-search/warm`, sent when a chat with a project is focused). It lists files with `git ls-files --cached --others --exclude-standard` (a non-git folder: `git grep --no-index --exclude-standard -I -l -e ''`), so ignores, binaries, `.git` and `.markhor-worktrees` follow the same rules. Symlinks and files over 4 MiB are left out; a path through a symlinked folder that leaves the root is never read.
- **Memory:** 128 MiB per index (paths, bookkeeping and text), 256 MiB in total, at most 4 live, least recently used out first, a build in flight is never evicted. Text past an index's budget is not cached: that file is read from disk on each search. A folder idle for 10 min is dropped by a 30 s timer that exists only while an index does.
- **Freshness (no watcher):** a matching file is re-checked (size and mtime) before it is shown, so a deleted or edited file never shows old text. The file list is refreshed before every search when the folder has at most 5,000 files, and behind the search (single flight) once the index is 5 s old when it has more. A new file in a large folder shows on the search after the refresh.
- **While building:** a search waits up to 300 ms for a small folder, else `git grep` answers and the reply says `indexing: true`; the dialog shows "· indexing" beside the folder name.
- **Same caps as the git path:** 200 matches per file, 20 listed, 500 listed in all, 240 kB reply, 2 MiB of raw output (`partial`), 5 s (`partial`). A file at the 200 count sets `more_capped`, so the dialog says "and 180+ more".
- **Regex:** the index path uses the Rust `regex` dialect, which is close to the JavaScript one the dialog uses to mark matches; `git grep -E` (POSIX) differs for `\d`, `\w` and similar.

## Not verified
- `git grep` speed on the 100k-file bench repo was not measured, so S26 is a target. `--max-count` and `--column` need git ≥ 2.38 and 2.19. The Mac has 2.50.1. The VPS git version was not checked.
- `git grep --no-index` and `--exclude-standard` on very large non-git folders.
