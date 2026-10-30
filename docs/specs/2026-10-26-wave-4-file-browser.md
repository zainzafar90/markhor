# Wave 4: File browser (tree, open, preview)

2026-10-26. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @17d6416. Editing, saving and conflicts are in [file-editor](2026-10-26-wave-4-file-editor.md).

Depends on: wave 3 [open in editor](2026-10-25-wave-3-open-in-editor.md) (the viewer, its line prop, Cmd-click to VS Code/Cursor/Zed). This spec extends that viewer; it does not respec it. Content search stays wave 3 [project search](2026-10-25-wave-3-project-search.md). "Go to file…" in the palette (wave 1) stays as it is.

## Goal
See the chat's folder as a tree, from desktop and phone, and open any file in Markhor's viewer, including images and rendered Markdown. It is the same folder the agent works in (its worktree, or the project folder), on whichever machine runs the chat.

## Behaviours

B1 (Must). A Files tab in the right pane (a full-screen sheet on a phone) shows the chat folder as a tree. Folders first, then files, sorted case-insensitively. Folders expand and collapse. The expanded set is remembered per chat on this device.
Source: T3 `FileBrowserPanel` on `@pierre/trees` (`t3code/apps/web/src/components/files/FileBrowserPanel.tsx:7,265-303`). Zeron sorts folders, files, then symlinks, case-insensitively (`comet/crates/engine/src/workspace_files.rs:1204-1209`). Markhor right-pane kinds today: `panel`, `diff` (`apps/web/src/shell/panel-memory.ts:3`).

B2 (Must). The tree is built in the browser from the file list Markhor already loads for `@` mentions and file links. No new list call, no per-folder requests. The list is `git ls-files --cached --others --exclude-standard`, or a bounded walk outside git, capped at 25,000 files (`crates/server/src/files/folder-files-git.rs:12-18`; `folder-files-walk.rs:28-109`; caps `folder-files-budget.rs:5-9`). When the list is cut, the tree's top says "Showing 25,000 files. Search finds the rest" and links to project search.
Source: T3 loads one folder at a time, at most 4 requests at once (`t3code/apps/web/src/components/files/useDirectoryEntries.ts:9-139,28`), and its folder listing has no cap (`t3code/apps/server/src/workspace/WorkspaceEntries.ts:320-377`). Zeron pages 500 entries per folder and re-walks the folder for each page (`workspace_files.rs:37-38,1124-1254`). One list is cheaper for Markhor because it already exists and is cached (`apps/web/src/files/use-folder-files.ts:32-65`).

B3 (Must). Ignored files (node_modules, build output) are not in the tree, because the list leaves them out. `.git` and `.markhor-worktrees` are never shown. Symlinks show with a link mark and open only when they resolve inside the folder (the read API already refuses escapes, `crates/server/src/files/folder-file-read.rs:45-55`).
Source: T3 hides symlinks entirely (`WorkspaceEntries.ts:323`) and labels ignored files with `git check-ignore` (`:337-379`). Zeron hides ignored files by default with a "show all" setting (`workspace_files.rs:1133-1137`) and hides `.git` (`:1161-1163`). Markhor drops `.markhor-worktrees` from the list (`crates/server/src/files/folder-files-list.rs:32`).

B4 (Must). A filter box at the top narrows the tree by name (fuzzy on the path, local, no server call) and expands the folders of the matches. Enter opens the top match. Past 200 matches it says "200+".
Source: T3 searches names on the server, 256-character query, 200 results (`FileBrowserPanel.tsx:162-165`; `t3code/packages/contracts/src/project.ts:18`). Zeron caps name search at 200 and the query at 256 (`workspace_files.rs:39-40`).

B5 (Must). Click or tap a file opens it in the wave 3 viewer, now hosted in the Files tab beside the tree on wide screens (a dialog stays for links from the chat). The viewer keeps "Open in editor", "Copy path" and "Insert into message". The tree highlights the open file.
Source: Markhor viewer (`apps/web/src/files/file-viewer-dialog.tsx:34-141`). T3 previews in the right panel (`t3code/apps/web/src/components/files/FilePreviewPanel.tsx:1009-1074`).

B6 (Must). Images (PNG, JPEG, GIF, WebP, AVIF, and SVG shown only as an image) open as an image with size and dimensions, fit to the pane, tap to zoom. They come from a new image read that has the same path rules as the text read, sniffs the type from the bytes, and caps at 8 MiB. SVG is served so that it can't run script (as an image, never inline).
Source: Zeron reads images up to 8 MiB in 384 KiB chunks and re-reads the whole file for each chunk (`comet/crates/proto/src/entities.rs:767-768`; `workspace_files.rs:1569-1609`). T3 uses signed asset URLs (`FilePreviewPanel.tsx:154-371`). Markhor's read refuses binary today (`folder-file-read.rs:70-75`). The same image read serves [rich replies](2026-10-26-wave-4-rich-replies.md) B5.

B7 (Must). Markdown files open rendered, with a Source toggle remembered per device. Rendering uses Markhor's reply renderer, so Mermaid, math and local images work the same as in replies once rich replies lands. Relative image paths resolve against the Markdown file's folder.
Source: T3 rendered/source toggle saved in localStorage (`FilePreviewPanel.tsx:144-147,1239-1258`). Zeron previews `.md` by default, capped at 2 MiB (`comet/crates/ui/src/files/markdown_preview.rs:24`).

B8 (Must). Freshness without a watcher. The tree's list refreshes when a run in this chat ends (the existing `run.ended` event already invalidates git queries, `apps/web/src/environments/env-invalidation.ts:15-23`), when the tab opens after more than 20 s, and on a Refresh button. An open file re-reads when a run ends and it was in that turn's changed files. Files the last turn changed carry a dot in the tree until opened.
Source: T3 refreshes on its `workspaceMutationId` (latest command or file change) plus a button, and has no watcher (`FileBrowserPanel.tsx:378-390`; `t3code/apps/web/src/components/ChatView.logic.ts:1728-1746`). Zeron runs one recursive watcher per checkout and gives up past 8,000 folders (`workspace_files.rs:47-50,712-740,1074-1092`).

B9 (Should). Context menu (right-click, long-press): Copy path, Copy relative path, Insert into message, Open in editor. Folders also get "Search in this folder" (opens project search scoped there).
Source: T3 menu with "Copy mention" and "Add to chat" (`FileBrowserPanel.tsx:184-259`). Wave 3 open-in-editor B9 (not built).

B10 (Should). Reference folders: each one is a second root in the tree, labelled read-only.
Source: wave 3 open-in-editor B1 asked for this; the review found it missing (P2 12 in `docs/research/2026-10-25-open-in-editor-review-codex.md`). It needs an authorised root id in the list and read contracts.

B11 (Later). Show ignored files (a lazy per-folder listing for them). Git status badges on tree rows. Drag a file into the composer. CSV and PDF previews. Folders over the 25,000 cap browsed lazily.

## Markhor today
- List: `GET /v1/conversations/{id}/files` returns `FolderFiles {root, source, files, truncated}`; read: `GET …/file?path=` returns `FileText` (`crates/server/src/http/file-routes.rs:36-79`; `crates/contract/src/folder-files.rs:5-30`). Server cache 20 s, 32 folders (`crates/server/src/files/folder-files-cache.rs:9-31`).
- Read rules: relative only, `..`, NUL, over 4096 bytes and over 256 parts refused; canonical containment; regular files only; 1 MiB cap; NUL means binary (`folder-file-read.rs:8,19-75`).
- Viewer: read-only modal, highlight by extension, line highlight and scroll (`apps/web/src/files/file-viewer-dialog.tsx`; `file-viewer-body.tsx:10-78`).
- The project folder browser (`crates/server/src/project/folder-browse.rs`; `apps/web/src/projects/folder-browser.tsx`) picks folders under home for new projects. It is not this feature and stays as is.
- No tree, no image read, no Markdown file preview.

## Edge cases
- Phone: the tree is a full-screen sheet; opening a file pushes the viewer with a back button. Rows are 44 px tall. Long names truncate in the middle.
- Offline client: the cached tree and the last open file show with their age.
- Two devices: each has its own expanded set; both see the same list through the server cache.
- VPS vs Mac: the list and reads come from the machine that runs the chat. A Mac asleep reads offline (existing).
- Empty folders: not shown (git lists files only). Outside git the walk skips dot names and `node_modules`, `target` and similar (`folder-files-walk.rs:9-25`); the tree says so in its footer.
- Worktree chats: the root is the worktree. A removed worktree reads "This chat's folder is gone".
- Large data: 25,000 paths, 4 MiB of path text. Rows are virtualised; only visible rows render.
- File names with `:` or `#`: they open in the viewer. "Open in editor" is hidden for them until the wave 3 P1 fix lands (encoded colons, `docs/debt.md`).
- Agents: none. The tree never starts a turn.

## Performance budget (S31)
| What | Target | How measured |
| --- | --- | --- |
| Build the tree from 25,000 paths | ≤ 40 ms, in a worker or chunked so no task passes 50 ms | S31 browser |
| Expand a folder with 2,000 children | ≤ 16 ms to paint | S31 |
| Filter keystroke on 25,000 paths | p95 ≤ 30 ms | S31 |
| Click to text file painted (1 MiB, warm) | p95 ≤ 150 ms (same as S25) | S31 |
| Click to image painted (4 MiB PNG, LAN) | p95 ≤ 400 ms | S31 |
| Tree memory for 25,000 paths | ≤ 8 MiB JS heap | S31 heap sample |
| Idle with the tab closed | 0 calls, 0 timers | S6 trace |

## Their bugs to avoid
- T3 lists a folder with no cap (`WorkspaceEntries.ts:320-377`). Lesson: one capped list (B2).
- Zeron re-walks a folder for every 500-entry page (`workspace_files.rs:1139-1235`) and re-reads an image for every chunk (`:1569-1609`). Lesson: one list, one image read.
- Zeron's watcher counts ignored folders and gives up at 8,000, then polls every 120 s (`workspace_files.rs:1074-1092`). Lesson: no watcher; refresh on run end.
- Zeron refuses any path with `:` or `\` (`workspace_files.rs:150`). Lesson: viewer opens them; only the editor URL is limited.
- Zeron's file browser is desktop-only (no workspace-file code in `comet/crates/mobile`). Lesson: phone layout is a Must.

## Left out on purpose
T3's 6,200-line files folder (breadcrumbs, PDF, video, audio, HTML preview, delimited tables, expand-all). Zeron's 5,217-line preview surface, multi-select and drag-move. A file watcher. They cost more than one tree built from a list we already have.

## Hard constraints
- The image read reuses the text read's path checks; no new path logic.
- No watcher, no timer while idle.
- Contract additions (image read, reference-root id) go through the integrator.
- Files under 200 lines, named `file-tree-*` (web) and `folder-file-image*` (server).

## Acceptance checklist
- [ ] The Files tab shows the chat folder as a tree on desktop and phone (B1).
- [ ] The tree makes no list call beyond the existing one; a cut list says so (B2).
- [ ] `.git`, `.markhor-worktrees` and ignored files are absent; an escaping symlink won't open (B3).
- [ ] The filter finds a file in 25,000 within the S31 budget (B4).
- [ ] A file opens in the viewer beside the tree (B5).
- [ ] PNG and SVG open as images; an SVG with script runs nothing (B6).
- [ ] A README renders with its relative images (B7).
- [ ] After a turn, changed files show a dot and the open file is fresh (B8).
- [ ] The S31 gates pass; S6 idle unchanged.

## Not verified
- Building a 25,000-node tree in under 40 ms on an older iPhone. Heap size per node.
- That WebKit renders an SVG served as an image with scripts inert in every case (believed true for `<img>`).
- All S31 targets are proposals.
