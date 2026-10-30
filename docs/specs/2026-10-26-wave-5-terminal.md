# Wave 5: Terminal

2026-10-26. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @17d6416.

## Goal
A real interactive shell per chat, in the chat's folder, on the chat's machine, usable from the Mac and the phone.
It survives a reload and a switch of device. It is shell access as the server's user over Tailscale, so it is off
for a device until someone turns it on, and its output never touches disk.

## How it relates to the scripts runner
| | Scripts runner (wave 1, `crates/server/src/scripts/*`) | Terminal (this spec) |
|---|---|---|
| What runs | Named project scripts, `/bin/sh -c` (`script-process.rs:47-78`) | The user's login shell in a PTY |
| Input | None; stdin is only the kill-switch pipe (`script-supervisor.sh:1-12`) | Keystrokes and paste |
| Output | 32 KiB tail, newest wins, stored in SQLite (`script-output.rs:1`; `script-watch.rs:14`) | Memory only, ≤ 1 MiB per terminal, never stored |
| Colour | `NO_COLOR=1` (`script-process.rs:66`) | Full, `TERM=xterm-256color` |
| Ends | Exit, timeout ≤ 24 h, Stop (`script-rules.rs:10`) | Exit, Close, chat archived, idle, server stop |
| Durable | Yes, a run row with status (`script-run-row.rs:47`) | No; "ended" is shown, content is gone |

They share one thing: the process-group lifecycle. Both start the child in its own group, end it with TERM, a
grace and KILL (`script-process.rs:101-140`), and sweep leftover groups at boot by marker
(`crates/server/src/process/process-leftovers.rs`, `script-leftover.rs`). The terminal reuses that code; it does not
copy it. Scripts stay the way to run dev servers that the [preview browser](2026-10-26-wave-5-preview-browser.md)
finds. B10 adds "Open in terminal" for a script, which runs it as a terminal, not as a script run.

## Behaviours

B1 (Must). A Terminal pane per chat, with tabs: up to 4 per chat, 12 per server, refused (not cut) past that. The
shell is `$SHELL -l` (login, so the user's PATH works), else `/bin/zsh` on the Mac and `/bin/bash` on Linux. The
working folder is always the chat's folder or worktree. The client cannot pick a folder, shell or env.
Source: Zeron login shell (`comet/crates/engine/src/terminals.rs:225-239,426`), cap 32 (`:40`). T3 takes the cwd and
up to 128 env vars from the client and checks only that the folder exists (`t3code/apps/server/src/terminal/Manager.ts:1989-2001`;
`t3code/packages/contracts/src/terminal.ts:16-45`).

B2 (Must). Terminals keep running when every viewer leaves. Reopening, on any device, replays the kept output and
continues. Two devices can watch one terminal at once. The size follows the device that typed last.
Source: T3 attach with snapshot then events (`Manager.ts:2930-3010`), last-writer-wins resize (`:3152-3167`);
Zeron keeps live shells across detach (`terminals.rs:5-12`).

B3 (Must). Output is numbered. A viewer resumes from its last number. If that is older than the kept buffer, it
gets the current screen and a "earlier output dropped" line. A slow viewer whose queue passes 1 MiB is moved to
the screen snapshot; the shell is never blocked by a viewer.
Source: T3 ack window and 8 MiB queue with resubscribe (`t3code/apps/server/src/terminal/OutputProtocol.ts:9-186`);
Zeron replay window 1 MiB (`terminals.rs:42`) but unbounded channels (`comet/docs/memory-plan.md:64`).

B4 (Must). Input is numbered and applied once, so a phone that retries on a bad link never types twice. One write
is at most 64 KiB. Paste strips control bytes except tab and newline, and turns LF into CR; bracketed paste is
honoured.
Source: Zeron numbered input (`comet/crates/engine/src/terminals.rs:617-646`; `comet/crates/term-link/src/remote.rs:132`);
T3 paste rules (`t3code/apps/mobile/src/features/terminal/terminalInput.ts:14,56-72`).

B5 (Must). Ending: Close asks only if a process other than the shell is running. Archiving or deleting the chat
ends its terminals. A terminal with no viewer for 12 h (setting) is ended. A server stop ends all, and each tab
then shows "Ended: server restarted". The whole process group is ended every time.
Source: neither kills a process group (T3 `Manager.ts:1681-1745` signals the child; Zeron `terminals.rs:697-706`).

B6 (Must, phone). A key bar: Esc, Tab, Ctrl, Alt, arrows, `|`, `~`, `/`, `-`, Paste. The pane opens in View; tap
"Type" to raise the keyboard. Font size follows pinch and is remembered per device.
Source: T3 key bar (`t3code/apps/mobile/src/features/terminal/ThreadTerminalRouteScreen.tsx:554-580`).

B7 (Must). Select text, then "Add to chat": it joins the composer tray as a quoted reference block (the wave 3
[reply comments](2026-10-25-wave-3-reply-comments.md) tray), at most 64 KiB.
Source: T3 "Add to chat" and `<terminal_context>` (`t3code/apps/web/src/components/ThreadTerminalDrawer.tsx:353-387`;
`t3code/packages/contracts/src/composerContext.ts:36`).

B8 (Should). Links: a URL opens in the preview browser if it is loopback, else a new tab; a file path inside the
chat folder opens Markhor's viewer at the line (wave 3 open in editor rules).
Source: T3 `t3code/apps/web/src/terminal-links.ts`, `ThreadTerminalDrawer.tsx:923-960`.

B9 (Should). Find in the kept output (Cmd-F inside the pane). Neither has it (grep of both terminal UIs).

B10 (Should). "Open in terminal" on a project script, and on a shell code block in a reply (beside wave 1's Run).
The command is put on the prompt line, not run, until the user presses Enter.
Source: T3 types scripts into a terminal (`t3code/apps/web/src/components/chat/useChatTerminalActions.ts:268,303-313`).

B11 (Later). Typing prediction on slow links (Zeron `comet/crates/term/src/predict.rs:1-36`). Splits. `!` shell lines
in the composer (UX idea 11), which would reuse this security design. Agents reading or typing into a terminal.

## Markhor today
- No PTY, no terminal (grep for pty, xterm in `crates`, `apps/web/src` found nothing relevant).
- No WebSocket: axum is built without the `ws` feature (`Cargo.toml:12`). Live data goes over SSE (`crates/server/src/http/event-stream.rs`).
- Auth is a bearer header per device (`crates/server/src/access/access-auth.rs:26-108`); revoke cuts streams within
  5 s (`revoke-cut.rs:11`). POSTs share 120 per minute (`rate-limit.rs:6`), too few for keystrokes.
- The hub proxy forwards a fixed route list (`crates/server/src/peer/peer-route.rs:4-19`); terminals are not in it.

## Edge cases
- Phone on a bad link: input waits numbered on the device (≤ 256 KiB) and is sent once on return. Output resumes by number.
- Two devices type at once: both go in, in arrival order. The pane shows "Also open on <device>".
- Mac asleep: the terminal pauses with the Mac. The phone shows "Mac offline" and resumes on wake if the shell lives.
- Crash: the server dies, the shells die with their group (kill on drop) or are swept at boot by marker. Nothing is restored.
- Huge output (`yes`, `cat` of a 1 GB log): the server keeps 1 MiB, coalesces sends, and viewers get snapshots. CPU stays bounded.
- Full-screen apps (vim, htop, less): alt screen works; resume on the alt screen gives the screen snapshot.
- Removed worktree: opening is refused ("this chat's folder is gone"); a live shell keeps its old folder.
- Agents: a run and a terminal can share the folder. The terminal does not take the git-action lock; the user is in charge.

## Performance budget (S41)
| What | Target | How measured |
| --- | --- | --- |
| Keystroke to echo painted, loopback | p95 ≤ 25 ms | S41: Playwright types into `cat`, paint timestamps |
| Same over the tailnet, phone | p95 ≤ 80 ms | manual, logged |
| Reattach with 1 MiB kept | first paint ≤ 300 ms | S41 |
| 20 MB of output in 10 s | no frame > 50 ms; server CPU ≤ 1 core avg; RSS +≤ 8 MiB per terminal | S41 trace and RSS |
| Idle open terminal | 0 server wakeups; 0 renders | S6 trace |
| Terminal code | lazy chunk; main bundle +0 KB; chunk ≤ 300 KB gz | S18 sizes |

Bench group `terminal` in `tools/bench/src/bench-groups.ts`.

## Their bugs to avoid
- T3 writes 8 MiB of history per terminal to disk with no file mode set (`Manager.ts:95-98,1781-1790`). Lesson: memory only.
- T3 takes cwd and env from the client (`Manager.ts:1989-2001`). Lesson: the server picks both (B1).
- Neither ends the process group, so background jobs outlive Close. Lesson: B5.
- Zeron's unbounded per-viewer channels (`memory-plan.md:64`). Lesson: the 1 MiB queue in B3.
- T3 grants terminal operate to every pairing without `--scope` (`t3code/docs/user/remote-access.md:268-272`). Lesson: H1.

## Left out on purpose
T3's WASM Ghostty renderer and native phone terminals (`t3code/apps/web/src/terminal/ghostty/*`, 4,000+ lines;
`t3code/apps/mobile/modules/t3-terminal`), Zeron's WebRTC link and relay switching (`comet/crates/term-link`,
1,130 lines), OSC program status (`comet/crates/engine/src/terminals/program_status.rs`), splits, a Windows ConPTY
path. A maintained web renderer, lazy-loaded, covers both screens.

## Hard constraints
- H1. Terminal access is a per-device permission, off for every device by default, turned on by the host's CLI or
  by a device that already has it. The phone gets it only by an explicit turn-on.
- H2. Refused when the server runs with `--allow-public-bind` (`crates/server/src/access/bind-guard.rs:27-40`).
- H3. Not forwarded through the hub unless the target machine turns on "terminal through the hub" (off by default).
  Otherwise a taken-over VPS would be a shell on the Mac.
- H4. Output and input are never written to the journal, SQLite, logs, backups, push notices or search.
- H5. Logs record open, attach, close and refusals with device, chat and terminal id; never content.
- H6. Revoking a device refuses its input at once and ends its streams within 5 s.
- H7. Terminal input has its own limit (≤ 200 writes/s, ≤ 1 MiB/s per terminal). Opening counts against the 120/min limit.
- H8. Shell env is the server's env minus Markhor's own variables, plus `TERM`, `COLORTERM`, `MARKHOR_PROJECT_ROOT`,
  `MARKHOR_WORKTREE_PATH` and a `MARKHOR_ORIGIN` marker for the preview. No Markhor token is ever in it.
- Files named `terminal-*`, each under 200 lines. Contract changes through the integrator.

## Acceptance checklist
- [ ] A new device cannot open a terminal until turned on (H1); a revoked one loses it within 5 s (H6).
- [ ] The shell starts in the chat folder with the login PATH; a client-sent cwd is refused (B1).
- [ ] Reload and phone switch replay output and continue the same shell (B2, B3).
- [ ] A retried input batch types once (B4).
- [ ] Close ends `sleep 999 &` started in the shell (B5).
- [ ] `yes` for 10 s keeps the UI under 50 ms frames and RSS bounded (S41).
- [ ] No terminal bytes in the database, journal, logs or backups after a session (H4).
- [ ] The hub refuses terminal routes for the Mac by default (H3).

## Not verified
- Which web terminal renderer meets the S41 paint and bundle numbers in WKWebView and iOS Safari.
- iOS Safari keyboard behaviour with a terminal canvas (Ctrl combos, autocorrect off).
- Whether SSE plus numbered POSTs meets the 80 ms tailnet echo target, or a WebSocket is needed.
