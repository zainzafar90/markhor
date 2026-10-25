**NO-GO for `b05988c`.** The editor can open a different file from the one that passed containment checks. Review confidence: **95%**, based on source tracing, focused tests and reproductions; native editor launches remain unverified.

Reviewed `git diff b05988c^1 b05988c` against the supplied spec. Findings are ranked by severity.

1. **[P1] Encoded colons can bypass the symlink containment check.**  
   [editor-url.ts:59](/Users/zainzafar/projects/fun/zenro/apps/web/src/file-links/editor-url.ts:59), [editor-open.ts:47](/Users/zainzafar/projects/fun/zenro/apps/web/src/file-links/editor-open.ts:47)  
   **Scenario:** The project contains a regular file `jump:1` and a symlink `jump` pointing outside it. Zenro checks `jump:1`, then generates `vscode://file/.../jump%3A1`. VS Code decodes the colon and interprets `:1` as a position, opening `jump`. I reproduced the checked/generated paths; this editor interpretation follows [VS Code’s URI decoder](https://github.com/microsoft/vscode/blob/main/src/vs/base/common/uri.ts#L250-L262) and [position parser](https://github.com/microsoft/vscode/blob/main/src/vs/base/common/extpath.ts#L346-L370).  
   **Fix:** Refuse filesystem paths that the editor’s position parser would reinterpret. The smallest safe restriction is to reject literal colons for external launches and retain viewer/copy access. Test the complete filename-to-editor-target sequence.

2. **[P2] The desktop allowlist does not enforce “only URLs Zenro built.”**  
   [external-links.rs:17](/Users/zainzafar/projects/fun/zenro/apps/desktop/src-tauri/src/window/external-links.rs:17), [main-window.rs:61](/Users/zainzafar/projects/fun/zenro/apps/desktop/src-tauri/src/window/main-window.rs:61)  
   **Scenario:** Any navigation or new-window request for `vscode://file/etc/hosts` or `zed://ssh/otherhost/etc/hosts` passes. The predicate checks scheme and host only; it cannot establish project containment, an approved SSH destination or provenance. The current Markdown sanitizer still blocks direct custom-scheme hrefs.  
   **Fix:** Route validated editor actions through a dedicated desktop bridge; refuse editor schemes in general navigation/new-window handling. Validate the full launch payload at that boundary.

3. **[P2] Bracket trimming performs quadratic work on the UI thread.**  
   [file-link-scan.ts:59](/Users/zainzafar/projects/fun/zenro/apps/web/src/file-links/file-link-scan.ts:59), [linked-text.tsx:55](/Users/zainzafar/projects/fun/zenro/apps/web/src/file-links/linked-text.tsx:55)  
   **Scenario:** Every trailing unmatched closer rescans the remaining token. `resolveFileRef()` has no length bound, so a long inline-code span can stall rendering. An 8,000-closer probe took roughly 110–433 ms locally; a 3,996-character tool preview with several bounded candidates took about 7 ms. These are Node measurements, not browser S25 results.  
   **Fix:** Calculate bracket balances once and trim in linear time. Apply a candidate-length bound before trimming in both public resolver paths.

4. **[P2] Bare remote VS Code file links open as folders.**  
   [editor-url.ts:71](/Users/zainzafar/projects/fun/zenro/apps/web/src/file-links/editor-url.ts:71)  
   **Scenario:** Cmd-clicking `src/a.ts` without a position generates a remote URL without a numeric suffix. [VS Code’s protocol handler](https://github.com/microsoft/vscode/blob/main/src/vs/code/electron-main/app.ts#L950-L985) classifies that as a folder. This affects common links from diff headers and tool paths.  
   **Fix:** For remote VS Code/Cursor URLs, retain the requested position and use `:1:1` when none exists.

5. **[P2] Relative and `file://` Markdown links never reach the new resolver.**  
   [markdown-inline-view.tsx:66](/Users/zainzafar/projects/fun/zenro/apps/web/src/markdown/markdown-inline-view.tsx:66), [markdown-parse.ts:47](/Users/zainzafar/projects/fun/zenro/apps/web/src/markdown/markdown-parse.ts:47)  
   **Scenario:** `[open](src/a.ts:12)` and `[open](file:///…/src/a.ts:12)` become plain text in the worker parser. Their hrefs are discarded before `FilePathLink` can examine them. Both reproduced through the actual parser.  
   **Fix:** Preserve permitted file-path candidates in the parsed representation, then resolve them against the file index. Keep custom editor schemes rejected.

6. **[P2] Highlighting removes a newline from the displayed file.**  
   [file-viewer-body.tsx:76](/Users/zainzafar/projects/fun/zenro/apps/web/src/files/file-viewer-body.tsx:76)  
   **Scenario:** Highlighting line 2 of `one\ntwo\nthree` renders `one\n<span>two</span>three`. The selected line and its successor join together; ranges have the same problem. Confirmed with the actual component’s rendered markup.  
   **Fix:** Emit the separator between the highlighted slice and the remaining lines. Assert that rendered text equals the original file text for single-line and range highlights.

7. **[P2] Automatic file links override explicit Markdown link destinations.**  
   [markdown-inline-view.tsx:64](/Users/zainzafar/projects/fun/zenro/apps/web/src/markdown/markdown-inline-view.tsx:64), [linked-text.tsx:60](/Users/zainzafar/projects/fun/zenro/apps/web/src/file-links/linked-text.tsx:60)  
   **Scenario:** An explicit HTTPS link whose label is inline code naming a listed file renders as `<a><button>…</button></a>`. Clicking the filename invokes the file button and cancels the authored link, losing its destination and position. The nested controls also produce invalid interactive markup.  
   **Fix:** Suppress automatic file linking inside an existing link or other interactive control. Preserve the authored destination.

8. **[P2] Remote Zed URLs discard the supplied line and column.**  
   [editor-url.ts:66](/Users/zainzafar/projects/fun/zenro/apps/web/src/file-links/editor-url.ts:66)  
   **Scenario:** A reference to `src/a.ts:12:5` produces `zed://ssh/vps/…/src/a.ts`. This branch never uses `position(ref)`; its test explicitly expects that loss. Zed’s [SSH open handler](https://github.com/zed-industries/zed/blob/main/crates/zed/src/zed/open_listener.rs#L270-L304) passes the path into its file-opening flow.  
   **Fix:** Preserve the position suffix and verify it against Zed’s path-position parsing and a real remote launch.

9. **[P2] Quoted paths lose positions placed after the closing quote.**  
   [file-link-scan.ts:16](/Users/zainzafar/projects/fun/zenro/apps/web/src/file-links/file-link-scan.ts:16), [file-link-scan.ts:134](/Users/zainzafar/projects/fun/zenro/apps/web/src/file-links/file-link-scan.ts:134)  
   **Scenario:** `"docs/a b.ts":12:5` becomes a link to the file with `line: null`; `:12:5` remains separate text. The equivalent position inside the quotes works. Confirmed with `scanFileRefs()`.  
   **Fix:** Parse a quoted path and its following position suffix as one reference, preserving the original displayed text. Cover colon and hash positions.

10. **[P2] Opening through the viewer loses the column.**  
    [file-links-provider.tsx:90](/Users/zainzafar/projects/fun/zenro/apps/web/src/file-links/file-links-provider.tsx:90), [file-viewer-dialog.tsx:91](/Users/zainzafar/projects/fun/zenro/apps/web/src/files/file-viewer-dialog.tsx:91)  
    **Scenario:** Direct Cmd-click on `src/a.ts:12:5` retains column 5. Ordinary click followed by “Open in editor” produces only `:12`, because the provider omits the column and the viewer constructs `column: null`.  
    **Fix:** Carry the complete `FileRef` through the viewer and reuse it for the editor action.

11. **[P2] Extensionless files cannot trigger the initial listing request.**  
    [linked-text.tsx:9](/Users/zainzafar/projects/fun/zenro/apps/web/src/file-links/linked-text.tsx:9)  
    **Scenario:** In a fresh chat without a cached listing, inline code `Makefile:4` contains neither `.` nor `/`. It never calls `want()`, so the index stays unavailable until another interaction loads it. The resolver’s extensionless-file unit test misses this loading path.  
    **Fix:** Allow basename candidates to request the listing, or request it once when a file-link-capable surface mounts. Membership in the returned list should remain authoritative.

12. **[P2] B1 reference-folder support is absent.**  
    [file-links-provider.tsx:42](/Users/zainzafar/projects/fun/zenro/apps/web/src/file-links/file-links-provider.tsx:42), [file-link-scan.ts:75](/Users/zainzafar/projects/fun/zenro/apps/web/src/file-links/file-link-scan.ts:75)  
    **Scenario:** A valid path in a configured reference folder cannot link: the provider loads one chat-root listing, and references carry no root identity. The existing read route also resolves exclusively against the chat root.  
    **Fix:** Carry an explicitly authorized reference-root identity through the existing list/read contracts, index and `FileRef`. This requires integrator-owned contract work; arbitrary roots supplied by Markdown must remain refused.

13. **[P2] B1 search-result linking is unwired.**  
    [main-content.tsx:107](/Users/zainzafar/projects/fun/zenro/apps/web/src/shell/main-content.tsx:107), [palette-list.tsx:40](/Users/zainzafar/projects/fun/zenro/apps/web/src/palette/palette-list.tsx:40)  
    **Scenario:** Project-search snippets containing `src/a.ts:12` use `HighlightedText`, which creates text spans only. `PaletteHost` is also outside `FileLinksProvider`, so adding `LinkedText` alone would not enable resolution.  
    **Fix:** Resolve file actions using each result’s environment and conversation, and render them alongside the existing result action.

The read-only comparisons used **T3 `e9d61252`** and **Zeron `4443e6b`**:

- T3’s [launcher](/Users/zainzafar/explore/t3code/apps/server/src/process/externalLauncher.ts:496) forwards the supplied target into editor arguments without a project-containment guarantee. Its [remote URL builder](/Users/zainzafar/explore/t3code/packages/contracts/src/editor.ts:218) correctly uses a position suffix to distinguish files; Zenro needs that fallback while preserving real positions.
- Zeron [skips code spans already inside authored links](/Users/zainzafar/explore/comet/crates/ui/src/markdown/inline_code_links.rs:260), directly addressing finding 7. Its [linked-tree cache](/Users/zainzafar/explore/comet/crates/ui/src/markdown/inline_code_links.rs:31) retains 32 parts and resets probes when roots change.

I found **no per-token file-set leak**. The active provider memoizes one index, and unchanged text reuses resolution results. A 25,000-entry set added approximately **652 KB** in a local Node heap probe; that is not a browser heap measurement. Ordinary traversal and stable symlink escapes have explicit guards, and I confirmed no SSH command injection through the normal host-setting flow.

**Verification:** All **51 focused tests passed**, the installed `tsc --noEmit` passed, and adversarial parser/render probes reproduced the cases described above. No files were changed. Browser S25/S2, native Rust tests, Tauri custom-scheme handling and actual editor/SSH launches were not run. Existing [debt](/Users/zainzafar/projects/fun/zenro/docs/debt.md:11) still records the omitted B8 old-side links and B9 context menu.

