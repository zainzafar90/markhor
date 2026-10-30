NO-GO — `b32d1b4` first-parent diff.

1. **P1 — Replacing the chat root redirects writes outside it.** [folder-file-write-fd.rs:70](crates/server/src/files/folder-file-write-fd.rs:70). Replace the saved chat directory with a symlink to another directory: `canonicalize` adopts that destination, and both editor saves and checkpoint restore write there. **Fix:** open persisted canonical roots through `open_pinned`, retaining the descriptor throughout the operation.

2. **P1 — Disconnect releases the folder lock while saving continues.** [file-write-routes.rs:73](crates/server/src/http/file-write-routes.rs:73). Client disconnection drops the handler and its guard, while `spawn_blocking` continues. A detached confirmed-overwrite save can consequently land after a checkpoint restore and replace restored content. **Fix:** move the guard into the blocking closure so the actual writer owns its lifetime.

3. **P1 — Checkpoint recovery fails on already-pruned parents.** [folder-file-write-remove.rs:21](crates/server/src/files/folder-file-write-remove.rs:21). Undo deletes `new/sub/file` and prunes its parents; a crash before settlement makes recovery repeat that deletion. `locate` now returns `NotFound`, preventing recovery and leaving the folder blocked. **Fix:** treat missing ancestors as successful deletion, preserving rejection of symlinked ancestors.

4. **P1 — The SVG fix misses Markdown images.** [file-image-source.ts:26](apps/web/src/files/file-image-source.ts:26) protects the file-image viewer, but [rich-image-hooks.ts:55](apps/web/src/markdown/rich-image-hooks.ts:55) still creates same-origin SVG blob URLs. Opening such a Markdown image in a new tab can execute SVG script under Markhor’s origin. **Fix:** use the shared `data:` conversion in every local-image consumer. This leaves the claimed P1 fix incomplete.

5. **P2 — A chat rooted inside `.git` bypasses write protection.** [folder-file-write-path.rs:41](crates/server/src/files/folder-file-write-path.rs:41). Chat creation permits cwd `/repo/.git`; saving relative `config` then passes because only relative components are checked. **Fix:** reject `.git` components in the authoritative root/full target, including roots beneath `.git`.

6. **P2 — Scratch cleanup deletes unrelated user files.** [folder-file-write-remove.rs:67](crates/server/src/files/folder-file-write-remove.rs:67). Saving any file unlinks every regular file or symlink beginning `.markhor-save-`, including `.markhor-save-notes.txt`. Saving that file itself deletes it before reading its bytes. **Fix:** identify owned scratch files precisely, preserve unrelated prefixed files, and exclude the current target.

7. **P2 — Queued saves ignore a subsequently disabled switch.** [file-write-routes.rs:55](crates/server/src/http/file-write-routes.rs:55). A save passes the enabled check, waits behind git/restore, then writes after another device successfully disables edits. **Fix:** recheck after acquiring the folder lock and synchronize save admission with switch changes.

8. **P2 — A clean editor deletes another tab’s draft.** [file-editor-draft.ts:23](apps/web/src/file-editor/file-editor-draft.ts:23). Tabs share the environment/chat/path key. After tab A persists unsaved text, closing clean tab B deletes that key through its unmount cleanup; crashing A then loses its backup. **Fix:** give drafts per-tab ownership or atomically delete only the revision owned by that editor.

9. **P2 — Restoring a draft immediately deletes its durable copy.** [file-editor-panel.tsx:146](apps/web/src/file-editor/file-editor-panel.tsx:146), [use-file-draft.ts:100](apps/web/src/file-editor/use-file-draft.ts:100). Restore calls `dismiss()`, deleting the stored draft; replacement persistence waits 400 ms. A crash during that interval loses previously durable text. **Fix:** separate accepting restoration from discarding, retaining the record until save/discard or a replacement transaction completes.

10. **P2 — Compare can mount over a million rows synchronously.** [file-editor-compare.tsx:22](apps/web/src/file-editor/file-editor-compare.tsx:22). Allowed 1 MiB files containing repeated `a\n` versus `b\n` produce 1,048,576 changed rows. The LCS limit avoids its table but still renders every row, repeating the work when typing. **Fix:** cap output with an explicit summary or virtualize rows and bound preprocessing.

11. **P2 — Reference listings discard the protected descriptor.** [folder-file-root.rs:35](crates/server/src/files/folder-file-root.rs:35). Validation opens the root safely, drops its descriptor, then listing reopens the pathname. A subsequent symlink swap makes git/read-directory enumerate outside the reference. **Fix:** retain the verified descriptor through enumeration. Text and image reads already reopen safely; listing remains an incomplete fix.

**Confidence: 95%**, based on source and dependency traces. Checkout unchanged; `git diff --check` passed. Tests, builds, browser reproduction and crash/performance checks were not run in the read-only sandbox. The committed S32 report records WebKit typing at 41 ms p95 against the 16 ms desktop gate.

