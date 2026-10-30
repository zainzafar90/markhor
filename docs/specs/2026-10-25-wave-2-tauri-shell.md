# Wave 2: Tauri desktop shell

2026-10-25. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @999cb85.

## Goal
A small Mac app around the existing Markhor web UI: its own window, a menu bar item, shortcuts. It connects to a Markhor server that is already running (Mac launchd agent or the VPS) and only starts one itself when none exists. It adds no new product features.

## Behaviours
1. **Window loads the web UI from a server. Must.** The app shows the same `apps/web` build the browser gets. No second UI.
   Source: T3 opens a window on its own backend (t3code/apps/desktop/src/app/DesktopApp.ts:335-350). Markhor: apps/web served by the server (`--web-dir`, crates/server/src/serve-cli.rs:65).
2. **Prefer an existing server. Must.** On launch, try the saved servers (Mac `127.0.0.1:7420`, VPS). Use the first that answers. Start a bundled server only if the Mac one is absent AND the user allowed it (B4).
   Source: T3 always spawns its own backend (t3code/apps/desktop/src/backend/DesktopBackendManager.ts:436). Zeron not found in code. Markhor: launchd agent (deploy/macos/markhor-plist.sh:22-26, docs/mac.md).
3. **Never kill what it did not start. Must.** Quit, crash and update must not stop a launchd server, a VPS, or any running agent turn. Only a server this app spawned may be stopped, and it is stopped with SIGTERM so boot recovery stays clean.
   Source: T3 stops its backends on quit (t3code/apps/desktop/src/app/DesktopApp.ts:342-346); T3 users lost agents this way (pingdotgg/t3code#12930). Markhor: SIGTERM handled, runs marked at next boot (crates/server/src/main.rs:51-60, crates/server/src/server-running.rs:34).
4. **Own server is opt-in, detached. Should.** If no server exists, offer "Start Markhor here". The server it starts keeps running after the app quits (same data dir `~/.markhor`, same lock). Better path: offer to install the launchd agent (docs/mac.md) so there is one way to run it.
   Source: Markhor data-dir flock, one server per dir (crates/server/src/store/store-lock.rs:4-20).
5. **Port taken. Must.** Port 7420 busy and answers as Markhor: attach to it. Busy and not Markhor: say so, name the port, let the user pick another. Never kill the holder.
   Source: Markhor bind error is explicit (crates/server/src/server-start.rs:50-54 `StartError::Bind`). T3 not found in code for port conflicts.
6. **Server crash while open. Must.** Show the existing offline notice, retry with backoff (first retry within 1 s, cap 10 s). If this app started the server, restart it; if launchd owns it, only wait (launchd already restarts it, throttle 5 s).
   Source: T3 backoff 500 ms to 10 s (t3code/apps/desktop/src/backend/DesktopBackendManager.ts:34-35,283). Markhor: `ConnectionNotice` (apps/web/src/connection/connection-status.tsx:30-45), KeepAlive (deploy/macos/markhor-plist.sh:22-26).
7. **Menu bar item. Must.** Shows state: connected, needs you (permission or question waiting), offline. Menu: Open Markhor, active runs count, Server: <name>, Quit. Icon changes when something needs the user. It is the desktop twin of the attention favicon.
   Source: T3 has a dock badge count, no tray in code (t3code/apps/desktop/src/ipc/methods/notificationBadge.ts:32-41). T3 asked for a tray, closed (pingdotgg/t3code#5511). Zeron: tray not found in code. Markhor: apps/web/src/shell/use-attention-favicon.ts:6-18.
8. **Close hides, Quit quits. Must.** Closing the window keeps the app and menu bar item alive (Cmd+W closes the window, never the app). Cmd+Q quits. If the app spawned the server and runs are active, ask first.
   Source: T3 quit by accident killed agents (pingdotgg/t3code#12930, #10161, #10697). T3 has a hold-to-quit guard (t3code/apps/desktop/src/window/QuitHold.ts:5-6). Markhor: nothing.
9. **Global shortcut. Should.** One user-set key combo brings the window forward and focuses the composer. Tell the user if the combo is taken. Default off.
   Source: T3 probes availability before registering (t3code/apps/desktop/src/snapShot/DesktopSnapShot.ts:725-733). Zeron registers one global hotkey on Mac (comet/crates/ui/src/appshots/macos.rs:116, comet/crates/ui/src/appshots/shortcut.rs:137).
10. **App shortcuts and menu. Must.** Standard Mac menu (About, Settings, Edit with copy/paste, View with zoom, Window). The web app's own shortcuts (palette, new chat, switch) work unchanged inside the window.
    Source: T3 menu (t3code/apps/desktop/src/window/DesktopApplicationMenu.ts). Markhor: palette shortcuts in apps/web/src/palette.
11. **Single instance. Must.** A second launch focuses the first window and passes the link or chat to it.
    Source: T3 (t3code/apps/desktop/src/app/DesktopClerk.ts:109-120). Zeron: not found in code (a data-dir lock exists, comet/apps/zeron/src/auth_cli.rs:231).
12. **Two windows. Should.** "New window" opens a second window on the same server and the same token. Each keeps its own chat. Sync already handles two clients.
    Source: Markhor two-device sync (docs/roadmap.md:9).
13. **Deep link. Should.** `markhor://chat/<id>` and the pair link open the right server and chat. Unknown or malformed links are ignored with a visible message.
    Source: T3 registers a protocol (t3code/apps/desktop/src/electron/ElectronApp.ts:63, t3code/apps/desktop/src/app/DesktopLinuxUrlHandler.ts:124). Zeron: not found in code. Markhor pair link: crates/server/src/access/pair-url.rs.
14. **Native notification on "needs you". Should.** When the window is not focused and a run needs approval or an answer, post one macOS notification; clicking it opens that chat. No notification while focused.
    Source: Zeron posts and handles clicks (comet/crates/notify/src/lib.rs:62-72). T3 clears badge when focused (t3code/apps/desktop/src/ipc/methods/notificationBadge.ts:28).
15. **Launch at login. Later.** Off by default. Not needed while launchd runs the server.
    Source: T3 asked (pingdotgg/t3code#5510, closed). Zeron: not found in code.
16. **Window size and place remembered. Should.** Size, position and which server restore on launch; if the saved screen is gone, fall back to the main screen.
    Source: T3 window state not found in code (rg window state in apps/desktop/src: no hit).
17. **Update. Later.** First release: manual download. Later: signed update check.
    Source: T3 uses electron-updater (t3code/apps/desktop/src/electron/ElectronUpdater.ts:7). Zeron: sha256 manifest (comet/crates/update/src/lib.rs:1-12).
18. **Sleep and wake. Must.** On wake, the connection is rechecked within 2 s and the UI resumes from its last event with no reload; missed events replay. A VPS or Mac server that slept shows offline, then recovers.
    Source: Markhor replay on reconnect (apps/web/src/sync/sync-session.ts); bench S5 offline.
19. **Credentials in the Keychain. Must (needs Zain's OK).** The shell stores each server's token in the macOS Keychain, not in a file or WebView storage another app can read. See Hard constraints.
    Source: web today keeps it in localStorage (apps/web/src/auth/auth-token.ts:1-12). Server file is mode 600 and refused otherwise (crates/server/src/access/access-token.rs:51,79). T3 has secret storage for Linux (t3code/apps/desktop/src/linuxSecretStorage.ts).

## Markhor today
- Server: `markhor serve`, default bind `127.0.0.1:7420`, data in `~/.markhor`, token file, pair link `http://host:7420/#token=...` (crates/server/src/serve-cli.rs:32-35; docs/mac.md).
- launchd agent `local.markhor`, RunAtLoad, KeepAlive on failure (deploy/macos/markhor-plist.sh:22-26). The Mac server binds the Tailscale address, not loopback (docs/mac.md).
- Web reads `#token=` from the link and keeps it in localStorage (apps/web/src/auth/auth-token.ts:20-30). Connection state is `connecting | connected | reconnecting | offline` (apps/web/src/sync/sync-session.ts:11).
- Attention signal: favicon swap only (apps/web/src/shell/use-attention-favicon.ts).
- Missing: everything desktop. No `tauri` code, no `apps/desktop`. `docs/roadmap.md:35` lists a native GPUI client as optional; this shell is the cheaper step.

## Edge cases
| Case | Must happen |
|---|---|
| Offline VPS | Window opens, shows the offline notice and the other servers. Never a blank page. Retry with backoff. |
| Server crash or restart | Same as B6. Active runs are marked by boot recovery; the UI shows them after reconnect. |
| App crash | Next launch re-attaches to the same server. Nothing on the server is lost. |
| Browser and app on one chat | Both tabs stay in sync. Two clients is the normal case. |
| Phone | Unchanged. The app is Mac only and never needed for the phone. |
| Large chats | Same budgets as web (bench S1, S6). The shell adds no extra copy of the transcript. |
| Wrong or revoked token | Show the token screen for that server only. Others keep working. |
| Web origin | The server must accept the shell's page origin (peer-origin list, crates/server/src/serve-cli.rs:41). Not verified for Tauri. |
| Update during a run | Never restart the server because the app updated. |

## Performance budget
Baselines: cold open S6 70 ms, S1 90 ms (docs/perf/2026-10-25-full.md:27,43). No shell numbers exist yet; these are new gates.
| What | Target | How measured |
|---|---|---|
| Installed app size | 15 MB or less (no bundled browser) | New S18 gate: size of the .app |
| Launch to first painted rows (server already running) | 800 ms or less on an M-class Mac | New S18: process start to first `.transcript-row`, median of 5, same probe as S6 |
| Web-only cost inside the shell | S6 within 1.5x of WebKit browser result | S6 run under WebKit (feature 8 gate) vs the shell |
| Idle memory, window hidden, menu bar only | 80 MB or less total | New S18: sample RSS of app plus WebView process after 60 s idle |
| Idle CPU, hidden | 0.5% or less averaged over 60 s | New S18: `ps` sample, 60 s |
| 5 chats streaming at 80 tokens/s | Existing S4 gates hold in the shell | S4 under the shell |
| Menu bar state change | Under 1 s from server event | New S18: event time to icon change |
| Wake to usable | 2 s or less | New S18: wake then first event shown |

## Their bugs to avoid
- Quit or a stray click kills running agents (pingdotgg/t3code#12930, #10161): B3, B8.
- Backend fails to start in a bad state after an update and login is rejected (pingdotgg/t3code#17367): B2, B17; a failed start must say why.
- Backend crash loops leave "Connecting" forever (pingdotgg/t3code#14393): B6 needs a visible failure after repeated tries.
- Confirm before closing while agents run was requested (pingdotgg/t3code#10697): B8.
- T3 spawns its own backend only; users with a remote or existing server fight it: B2.
- Comet issues: not checked, GitHub rate limit hit during search; the zeronsh/comet search returned nothing readable.

## Hard constraints
- Native Claude Code, Codex and OpenCode only. The shell runs no agent and touches no agent login (AGENTS.md).
- Token auth changes need Zain's explicit OK (AGENTS.md:Safety). Keychain storage (B19) and any new origin rule are proposals, not approved.
- The token must never go in a URL query, a log, or a plain file other apps can read. The server's own token file stays mode 600.
- A server the shell did not start is never stopped or restarted by it.
- Code signing and notarisation with Apple Developer ID are required for a build others can open. Needs Zain's account; the agent cannot buy or sign.
- Mac uses WKWebView (WebKit). Web must pass the WebKit gate first: docs/specs/2026-10-25-wave-2-webkit-gate.md (feature 8, may not exist yet).
- No change to `crates/contract`. The shell only uses the existing HTTP and event API.
- Files under 200 lines (ENGINEERING.md).

## Acceptance checklist
- [ ] Launch with the launchd server running: no new server starts, UI loads (B1, B2).
- [ ] Quit the app: `launchctl print` shows the agent still running, an active run keeps going (B3).
- [ ] Occupy 7420 with a non-Markhor listener: clear message, nothing killed (B5).
- [ ] Kill the server: offline notice, reconnect after restart, no reload (B6).
- [ ] Menu bar icon changes on a pending approval and clears after answering (B7).
- [ ] Cmd+W keeps the app; Cmd+Q asks when it owns a server with active runs (B8).
- [ ] Global shortcut focuses the composer; a taken combo shows an error (B9).
- [ ] Second launch focuses the first window (B11); two windows stay in sync (B12).
- [ ] `markhor://` link opens the right chat; a bad link does nothing harmful (B13).
- [ ] Unfocused window gets one notification per needs-you; click opens the chat (B14).
- [ ] Sleep the Mac 5 minutes, wake: UI is live within 2 s (B18).
- [ ] No token in any readable file, URL or log (B19; after Zain's OK).
- [ ] All S18 numbers in the budget table are measured and recorded.

## Not verified
- Tauri itself: no code tried; plugin support for tray, global shortcut, single instance and deep link is assumed.
- Whether a Tauri page origin passes the server's CORS rules.
- Whether the Mac server's Tailscale-only bind is reachable at launch when Tailscale is down (docs/mac.md says the installer stops without an address).
- Zeron has no tray, single-instance or deep-link code that I found; T3 has no tray or window-state code that I found.
- Budget numbers are targets, not measured. Feature 8 spec path is a guess.
- GitHub search was rate limited; zeronsh/comet issues were not read.
