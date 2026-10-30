# Wave 3: Open in editor

2026-10-25. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @18460f7.

## Goal
A file path in tool output, a diff or a reply becomes a link. Click it to see the file in Markhor at that line. Cmd-click it to open the file at that line in VS Code, Cursor or Zed, whether the chat runs on this Mac or on the VPS over SSH.

## Behaviours

B1 (Must). These are scanned for paths: tool input and output previews, inline code and links in replies, diff file headers, and the find and project-search results. A path becomes a link only when it resolves inside the chat folder (or one of its reference folders) and is in the chat's file list. That list is the one the `@` mention list already loads. No new server call, no guessing at hostnames or version numbers.
Source: Zeron links inline code only when the file exists (`comet/crates/ui/src/workspace_links.rs:112-131`) and refuses paths that escape the root (`:552-566`). T3 uses a TLD list, a version-number rule and extension lists to guess (`t3code/packages/shared/src/markdownLinks.ts:36-200`). Markhor file list: `git ls-files --cached --others --exclude-standard`, capped at 25,000 (`crates/server/src/files/folder-files-list.rs:17-45`; `crates/server/src/files/folder-files-walk.rs:4`), cached 20 s on the web (`apps/web/src/files/use-folder-files.ts:23-41`).

B2 (Must). Positions: `path:12`, `path:12:5`, `path#L12`, `path#L12C5` and `path#L12-L20`. A line or column of 0 means no position. An absolute path under the chat folder is shortened to its relative form. Trailing `.,;:!?)` and unbalanced brackets are trimmed.
Source: Zeron grammar (`workspace_links.rs:450-536`). T3 position regexes and trimming (`t3code/packages/shared/src/fileLinks.ts:8-10,37-49`; `t3code/apps/web/src/terminal-links.ts:37-63`).

B3 (Must). Click or tap opens Markhor's file viewer scrolled to the line, with the line (or range) highlighted. This works on every device, including the phone. The viewer has "Open in editor", "Copy path" and "Insert into message".
Source: T3 plain click opens its in-app preview, and Cmd-click opens the editor (`t3code/apps/web/src/components/chat/MarkdownFileLink.tsx:335-347`). Markhor's viewer has no line prop today (`apps/web/src/files/file-viewer-dialog.tsx:44-100`).

B4 (Must). Cmd-click (Ctrl-click elsewhere), or the viewer's button, opens the editor with a URL that Markhor builds from the resolved absolute path. No server process is spawned.
- Local: `vscode://file/<abs>:<line>:<col>`, `cursor://file/<abs>:<line>:<col>`, `zed://file/<abs>:<line>:<col>`.
- Remote: `vscode://vscode-remote/ssh-remote+<host><abs>:<line>:<col>` (Cursor uses the same form with `cursor://`), and `zed://ssh/<host><abs>`.

Source: T3 builds remote URLs (`t3code/packages/contracts/src/editor.ts:177-220`), but always ends file URLs with `:1:1`, which drops the line (`editor.ts:219`). Locally it spawns `code --goto` from the server (`t3code/apps/server/src/process/externalLauncher.ts:142-168`).

B5 (Must). Local or remote is decided per environment:
- Local means its server runs on this device: the desktop app's own server, or a loopback origin.
- Anything else is remote. It uses an "SSH host" setting per environment, prefilled from the pair URL's host (`apps/web/src/environments/environment-spec.ts:31-40`). One help line shows the matching `~/.ssh/config` entry.

The server gives only the chat's absolute folder, which it already returns (`apps/web/src/contract/conversation-contract.ts:66-77`; `crates/server/src/http/file-routes.rs:48-54`).
Source: T3 `local-exec | remote-links | remote-unavailable` (`t3code/apps/web/src/remoteOpen.ts:25-96`). T3's server finds SSH targets by probing sshd and Tailscale (`t3code/apps/server/src/environment/RemoteOpenTargets.ts:24-79`). We let the user type the host once instead.

B6 (Must). Settings has an editor choice: VS Code (default), Cursor or Zed. It is stored per device. On the phone the editor option is hidden.
Source: T3's 20-editor table (`t3code/packages/contracts/src/editor.ts:7-149`). We start with three.

B7 (Must). Desktop app: the shell's external-open allowlist gains exactly `vscode:`, `cursor:` and `zed:`, only for URLs Markhor built (B4). A link in agent Markdown with a custom scheme stays refused.
Source: `open_outside` allows only http, https and mailto (`apps/desktop/src-tauri/src/window/main-window.rs:26-38`). The Markdown href gate allows http, https and mailto (`apps/web/src/markdown/markdown-href.ts:1-22`).

B8 (Should). Diff line numbers are links. A new-side line opens the editor or viewer at that line. An old-side line opens the viewer at the matching line of the base text when it exists.
Source: T3 diff clicks pass no line (`t3code/apps/web/src/diffFileActions.ts:80-100`). Markhor patch lines carry `oldNo`/`newNo` (`apps/web/src/git/diff-file-view.tsx:21-28`).

B9 (Should). A context menu (right-click or long-press) has Copy path and Copy relative path, both keeping the position.
Source: T3 `fileContextMenu.ts:17,90,122`.

B10 (Later). JetBrains (`jetbrains://gateway`, project-level only per `editor.ts:189-200`), Reveal in Finder for local chats, and Windows paths.

## Markhor today
- Nothing links paths. Inline code is a plain `<code>` (`apps/web/src/markdown/markdown-inline-view.tsx:58-59`). Tool previews are plain `<pre>` (`apps/web/src/transcript/tool-block.tsx:84-96`). The diff path is a span (`diff-file-view.tsx:50-65`).
- The file read API is safe and reused as is: relative paths only, `..`, NUL and symlink escapes refused, 1 MiB cap, binary refused (`crates/server/src/files/folder-file-read.rs:8-75`).
- The web app knows the environment's origin, not its machine type (`crates/server/src/http/read-routes.rs:46-56`).

## Edge cases
- Path outside the chat folder (`/etc/hosts`, `~/x`): no link. A path in the file list from a reference folder links to that folder's viewer.
- File created after the list was cached (≤ 20 s): not linked until refresh. A missing file at click reads "File not found (it may have moved)".
- Line past a 1 MiB truncated view: "Line 40,000 is past what's shown. Open in editor."
- Paths with spaces or quotes: only quoted forms (`"a b.ts"`) link. URLs are percent-encoded per segment.
- Two servers (Mac and VPS): each environment has its own local or remote rule, so a Mac chat opens locally and a VPS chat over SSH from the same browser.
- Browser (not the app): the browser asks once to open VS Code. That is expected and noted in settings.
- Worktree chats: paths under `.markhor-worktrees/<id>/` are inside the chat folder and open there.
- 25,000-file cap reached: paths past the cap don't link. The viewer still opens from search.

## Performance budget (S25)
| What | Target | How measured |
| --- | --- | --- |
| Path scan of one 4 KiB tool preview (`PREVIEW_LIMIT`, `crates/server/src/run/run-tools.rs:13`) | ≤ 1 ms | S25 micro-bench in the browser |
| Scrolling the 50k bench chat with links on | S2 unchanged: no long tasks, FPS ≥ 55 | S2 |
| Click to viewer painted at line, 1 MiB file, warm | p95 ≤ 150 ms | S25 frame-aligned like S7 |
| Lookup cost | O(1) set lookup per candidate; list built once per refresh | Code review plus S25 |

## Their bugs to avoid
- T3 drops the line in remote VS Code links (`editor.ts:219`). Lesson: B4 with a test.
- T3's launch RPC takes any path with no containment check (`externalLauncher.ts:72,129-140`). Lesson: build paths only from the chat folder plus a listed relative path.
- T3's `~/` expansion guesses the home folder from the cwd (`fileLinks.ts:68-85`). Lesson: no `~` links.
- Zeron has no external editor at all (not found in code), only its own editor.

## Left out on purpose
T3's ~800-line launcher (PATH and app-bundle probing, Windows shims, WSL, file-manager detection), its sshd and Tailscale probing, and 17 more editors. Zeron's built-in editor. URL schemes do the job with no server code.

## Hard constraints
- No new server endpoint.
- The desktop allowlist change is a security setting, so it needs Zain's explicit OK before building (AGENTS.md).
- Each file is under 200 lines: `file-link-scan.ts` (pure, tested), `file-link.tsx`, `editor-url.ts` (pure, tested), `editor-settings.tsx`.

## Acceptance checklist
- [ ] Paths in tool output, inline code and diffs link only when they are in the file list (B1).
- [ ] All five position forms parse; 0 and trailing punctuation are handled (B2).
- [ ] Click opens the viewer at the line on desktop and phone (B3).
- [ ] Cmd-click opens VS Code, Cursor and Zed locally at the line (B4, B6).
- [ ] A VPS chat opens over SSH with the line kept (B4, B5).
- [ ] The desktop app opens only the three schemes, and agent Markdown with `vscode:` stays inert (B7).
- [ ] The S25 gates pass; S2 doesn't regress.

## Not verified
- That VS Code and Cursor honour `:line:col` in `vscode-remote` URLs. That `zed://ssh/` accepts a line. That `cursor://file/` matches VS Code's form. None were tried.
- That Tauri's WKWebView hands custom schemes to `open` the same way as http.
