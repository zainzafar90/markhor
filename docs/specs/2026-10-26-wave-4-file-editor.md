# Wave 4: File editor (edit, save, conflicts)

2026-10-26. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @17d6416. The tree and previews are in [file-browser](2026-10-26-wave-4-file-browser.md).

Depends on: wave 3 [open in editor](2026-10-25-wave-3-open-in-editor.md) (viewer), wave 3 [git actions](2026-10-25-wave-3-git-actions.md) (folder lock), wave 3 [checkpoints](2026-10-25-wave-3-checkpoints.md) (restore writes the same files). The external editor (VS Code, Cursor, Zed) stays the tool for big work; this is for quick fixes from any device.

## Goal
Make a small change to a file in the chat's folder from Markhor, on desktop or phone, and save it safely. A save never overwrites a change the agent (or anyone) made since you opened the file, never mangles bytes you didn't touch, and never leaves a half-written file.

## Behaviours

B1 (Must). The viewer has an Edit button. Edit turns the view into an editor in place, at the same scroll and line. It has syntax colours, line numbers, undo and redo, find (Cmd/Ctrl+F) and soft wrap. Esc with no changes returns to view.
Source: T3 edits in place with `@pierre/diffs/edit` (`t3code/apps/web/src/components/files/FilePreviewPanel.tsx:26-31,577-581,650-900`). Zeron uses its GPUI input editor with line numbers and soft wrap (`comet/crates/ui/src/files/editor.rs:44-52`).

B2 (Must). Save is explicit: a Save button and Cmd/Ctrl+S. Autosave is off. The tab and the button show a dot while there are unsaved changes.
Source: Zeron has autosave off by default, `mod-s` to save and a toolbar button (`comet/crates/ui/src/settings.rs:1345,1523`; `comet/crates/ui/src/files/preview.rs:2502`). T3 autosaves 500 ms after typing stops and has no Save button (`t3code/apps/web/src/components/files/useFileSaveCoordinator.ts:14`). An agent can edit the same file mid-turn, so a silent autosave is the riskier default.

B3 (Must). Conflict check. The read returns a hash of the exact bytes on disk. A save sends that hash. If the file on disk no longer matches, the save is refused with `file_conflict`, and nothing is written. The editor keeps your text and offers:
- Compare: a diff of disk against yours.
- Reload: drop yours and load the disk version (asks first).
- Overwrite: save yours over the disk version (asks first, names who changed it if Markhor knows: "the agent's turn at 14:03").

Source: Zeron compares SHA-256 before writing and returns `Conflict {Changed, current_hash}` (`comet/crates/engine/src/workspace_files.rs:2056-2063`), but offers no overwrite, so a kept buffer can never be saved (`comet/crates/ui/src/files/document.rs:172-180`; `preview.rs:2216-2300`). T3 has no check at all: the write takes only `{cwd, relativePath, contents}` (`t3code/packages/contracts/src/project.ts:510-515`), and a pending autosave wins over an agent edit (`FilePreviewPanel.tsx:1130-1134`).

B4 (Must). The write is atomic. Markhor writes a temp file in the same folder, flushes it to disk, checks the target's hash again, then renames over the target. A crash leaves either the old file or the new one, never a cut one. The file's mode bits are kept. A leftover temp from a crash is removed the next time that folder is saved to, and the tree never shows it.
Source: Zeron temp file, `sync_all`, re-hash, rename, parent fsync (`workspace_files.rs:2068-2151,2245-2250`). T3 truncates in place with no temp file and no fsync (`t3code/apps/server/src/workspace/WorkspaceFileSystem.ts:548-557`). Markhor's checkpoint restore writes a temp and renames but sets 0644 or 0755, losing the mode (`crates/server/src/checkpoint/checkpoint-restore-files.rs:147-172`), and its review found the temp can overwrite unrelated files (`docs/debt.md`, checkpoints P1s).

B5 (Must). Bytes you didn't touch stay the same:
- A UTF-8 BOM is kept.
- CRLF files stay CRLF; LF stay LF.
- Files with mixed line endings, invalid UTF-8, a NUL byte, or over 1 MiB open read-only, with the reason.

The read for editing is never lossy. Today's read decodes lossily (`crates/server/src/files/folder-file-read.rs:80`), so the editor needs an exact read.
Source: Zeron's `classify_file_text` keeps the BOM and CRLF and makes mixed endings, bad UTF-8 and over 1 MiB read-only (`workspace_files.rs:45,1845-1911`). T3 decodes non-fatally, turning bad bytes into U+FFFD and dropping the BOM (`WorkspaceFileSystem.ts:423`).

B6 (Must). Where a save may go. The path rules of the read apply, plus:
- no `.git` part anywhere in the path (any case);
- the target and every parent must be inside the chat folder after resolving symlinks;
- a symlink as the final part, or a hard-linked file, opens read-only;
- a reference folder is always read-only.

Source: T3 refuses `.git` including NTFS aliases and checks the nearest existing parent's real path (`WorkspaceFileSystem.ts:31-35,468-517`). Zeron refuses any symlink in the path (`workspace_files.rs:1779-1824`).

B7 (Must). Saving and the agent. A save is allowed while a run is active in that folder, with a banner: "The agent is working here. It may change this file too." The conflict check (B3) catches overlap either way. A save takes the folder lock briefly, so it never lands in the middle of a git action or a checkpoint restore. A `file.saved` event updates the viewer and tree on every device.
Source: T3 lets saves run during turns with no warning. Markhor's folder lock: `crates/server/src/dispatch/folder-locks.rs:33`; used by git actions (`crates/server/src/git/git-chat.rs:33-35,66-75`).

B8 (Must). Unsaved changes are never lost by the app. Closing the editor, switching chats or files, or closing the tab with unsaved changes asks "Save, Discard, or Keep editing". The unsaved text is also kept on this device (IndexedDB) until saved or discarded, so a crash or reload offers "Restore unsaved changes from 14:03".
Source: T3 keeps dirty text in memory only and has no unload guard (`t3code/apps/web/src/components/files/projectFilesQueryState.ts:35-36`). Zeron blocks close on an unsaved conflict and offers Retry, Keep Open, Discard (`preview.rs:383-392,2150-2213`).

B9 (Must). When the file changes on disk while open:
- with no unsaved changes, the view reloads quietly and keeps the scroll;
- with unsaved changes, a bar says "Changed on disk" with Compare and Reload.

Markhor learns of changes from run ends and saves (B8 of the file browser), not a watcher.
Source: Zeron reconciles quietly when clean and marks `ExternallyModified` when dirty (`preview.rs:1738-1839`).

B10 (Should). New file and Rename from the tree. New file asks for a name in the chosen folder and refuses an existing one. Rename refuses to replace an existing file, and keeps an open buffer pointed at the new name.
Source: Zeron renames with no-replace calls (`comet/crates/engine/src/workspace_files/mutations.rs:434-501`). T3 has no create, rename or delete call (grep of `t3code/packages/contracts/src/rpc.ts`).

B11 (Later). Delete (Zeron's is permanent with no trash, `mutations.rs:156-167`). Folder create, move and drag. Autosave as a setting. Format on save. Multi-cursor. Editing files over 1 MiB.

## Agent support
Saves are plain file writes, the same for Claude, Codex, OpenCode and pi. Some agents re-read before editing and notice the change. Markhor does not tell the agent about a save in wave 4. (Should, later) the next send could carry "You edited: path".

## Markhor today
- No write path for chat files. The only writes are checkpoint restore, tokens and private files (grep of `crates/server/src` for `fs::write`, `rename`, `OpenOptions`).
- `FileText` has no hash and no editable flag (`crates/contract/src/folder-files.rs:23-30`). Read cap 1 MiB, lossy decode (`folder-file-read.rs:8,80`).
- No scopes: any paired device can call any route (`crates/server/src/http/http-router.rs:181`). A file write is a new power for every paired browser.

## Edge cases
- Phone: Edit works; the editor uses the native keyboard, autocorrect and autocapitalise off. Save sits in the header. Selection handles must work in WebKit. Files over 200 KiB open read-only on a phone (Should; typing lag).
- Offline client: Save is disabled; the text stays on the device (B8).
- Two devices editing one file: the second save gets `file_conflict` (B3).
- VPS vs Mac: the write runs on the machine that runs the chat. A Mac asleep reads offline; nothing is queued.
- Crash during a save: old or new file, never both (B4). The leftover temp is removed on the next save there.
- Checkpoints: a save between turns becomes part of the next turn's start snapshot. A save during a turn shows up in that turn's diff, which already says it may include edits that weren't the agent's ([turn diffs](2026-10-25-wave-3-turn-diffs.md)). A rewind lists the file as "changed since the agent's last turn".
- Git: a save makes the file dirty; the ship bar updates on `file.saved`.
- Case-only rename on macOS: refused in wave 4 with a reason.
- Large data: 1 MiB is the edit cap; typing must not re-highlight the whole file each key.

## Performance budget (S32)
| What | Target | How measured |
| --- | --- | --- |
| Editor code loaded on first Edit | ≤ 300 ms on LAN; 0 bytes before Edit | S32, bundle check |
| Keypress to paint, 1 MiB file | p95 ≤ 16 ms desktop, ≤ 33 ms iPhone WebKit | S32 browser |
| Save round trip, 100 KiB file | p95 ≤ 150 ms server, ≤ 300 ms to "Saved" | S32 |
| Conflict detected | 100% in the S32 race test (agent write between read and save) | S32 |
| Torn files after kill -9 mid-save, 1,000 tries | 0 | S32 crash loop with the fake adapter |
| Idle | 0 calls, 0 timers | S6 trace |

## Their bugs to avoid
- T3's lost update: autosave overwrites an agent edit with no warning (`FilePreviewPanel.tsx:1130-1134`; `projectFilesQueryState.ts:271`). Lesson: B3.
- T3's in-place truncate (`WorkspaceFileSystem.ts:548-557`). Lesson: B4.
- T3's lossy decode and BOM loss (`WorkspaceFileSystem.ts:423`). Lesson: B5.
- Zeron's conflict dead-end: no overwrite (`document.rs:172-180`). Lesson: Compare and Overwrite.
- Zeron's write timeout can land the write and still report failure, so the retry conflicts with itself (`comet/crates/engine/src/rpc.rs:4139-4144`; `workspace_files.rs:2064,2085`). Lesson: a timed-out save re-reads the hash; if it equals ours, it reads "Saved".

## Left out on purpose
T3's inline review comments in the editor, Markdown task toggles that write back, and editor-dismiss rules. Zeron's 16-document cache, its watcher hub and its multi-entry moves. Delete and folder operations. These grow a code editor; Markhor needs a safe quick fix.

## Hard constraints
- A file write is a new capability for every paired device. It needs Zain's explicit OK before building (AGENTS.md: no auth or security changes without it).
- One safe-write helper, shared with checkpoint restore once the checkpoints P1s are fixed. No second writer.
- Never write inside `.git`. Never follow a symlink on write. Never write without a matching hash, except "Overwrite" after a confirm.
- Contract additions (hash and editable reason on `FileText`, write request and reply, `file_conflict`, `file.saved`) go through the integrator.
- Files under 200 lines, named `folder-file-write-*` (server) and `file-editor-*` (web).

## Acceptance checklist
- [ ] Edit, undo, find and Save work on desktop and iPhone WebKit (B1, B2).
- [ ] A save after an agent edit is refused; Compare, Reload and Overwrite work (B3).
- [ ] Kill -9 mid-save leaves the old or new file, mode bits kept (B4, S32).
- [ ] A CRLF file with a BOM round-trips byte-for-byte when one line changes (B5).
- [ ] Writes to `.git/config`, through a symlinked folder, or to a reference folder are refused (B6).
- [ ] A save during a git action waits for the lock; other devices update (B7).
- [ ] Unsaved text survives a reload (B8).
- [ ] The S32 gates pass.

## Not verified
- Which editor engine meets the bundle and phone typing budgets; none was measured.
- That rename over a file on every Markhor host filesystem keeps it atomic (believed true on APFS and ext4).
- Which agents re-read a file before editing it after a user save.
