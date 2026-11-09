# Register decisions, 2026-11-08

All 152 open decisions in `docs/debt.md`, settled. Claude's pick was reviewed by Codex Sol 6.1 at max effort against the code, T3 Code and the rule that Markhor stays the lightest app and spends no extra agent tokens.

Source: **agreed** = Sol agreed with Claude's pick; **Sol** = Sol's change was taken; **mine** = Claude overrode Sol; **owner call** = Sol said it was the owner's choice, Claude picked.

Totals: 86 closed, 59 to build, 7 moved to the test checklist.

## To build

| | Issue | Question | Answer | Size | Source |
|---|---|---|---|---|---|
| D3 | iPhone agent switch: A switch can show "Agent default" until the model list reloads | show the agent name instead? | Show `<Agent> default` in mobile core until the model resolves. | S | agreed |
| D4 | Phone several servers: If a failed start's server is gone, its text lands on the selected server, shown in the chip | keep the draft and show an error instead? | Keep the failed draft bound to its original server; require explicit reselection if that server disappears. | S | agreed |
| D5 | Phone several servers: A failed model save only logs, so later messages use the default | tell the person with a one-shot note like the fetch warning? | Expose model-save failure through core/UniFFI and both apps. | M | agreed |
| D7 | Phone several servers: Android does not show a failed fetch note, since it has no branch menu yet | build the Android branch menu first? | Show the existing base-fetch note in Android’s creation flow immediately. | S | Sol |
| D8 | Phone several servers: A server removed during a run keeps its two idle threads until the next launch | drop a removed slot's two idle threads mid-run? | Retire removed slots and release their runtime after outstanding handles finish. | M | Sol |
| D14 | Apple design pass: Script editor lives in two places, Settings and Project settings | keep which place? | Scripts live in Project settings; remove the Settings entry. | S | owner call |
| D15 | Clean UI pass: The Agents section keeps cards, not rows | show Agents as rows? | Show Agents as rows (original pick), reusing AgentCard's actions. | S | owner call |
| D17 | New chat base branch: A saved base branch later deleted fails New chat with a clear error until Settings changes | silently fall back to the checked-out branch? | Preserve the error and add a change-base action to the creation failure UI. | S | agreed |
| D18 | Cursor adapter: A wrong "context lost" notice is worse than none, so none is shown | show a notice on a Cursor lost resume? | Show a UI-only “Cursor resume cannot be verified” hint; never assert proven loss or resend. | S | Sol |
| D20 | Cursor adapter: A tool that detaches into another process group survives Stop, a crash and a boot sweep; the fix needs cgroups on Linux and a subreaper or sandbox on macOS | accept detached tools surviving Stop? | Per-run OS containment for Cursor, with stated platform limits; later wave. | L | owner call |
| D21 | Process recovery: Output not read within 2 s of the leader exiting is dropped and the turn is `Unknown` | change the runtime end rules for late output? | Pause the post-exit drain deadline during downstream backpressure; retain Unknown without a terminal result. | S | Sol |
| D22 | Setup project step: It is the main app's shared component, so the setup restyle did not touch it | redesign it now? | Make the shared FolderBrowser field accept direct paths as well as filtering; reuse it in setup. | S | agreed |
| D25 | Phone send recovery: Download rename is not fenced | accept the one-syscall window between the pairing check and the rename? | Fence the final pairing check and rename together in mobile core; sync the part file beforehand. | S | Sol |
| D26 | Phone send recovery: A rejected (4xx) send ends Held "Not confirmed" and Retry resends the same id, so it is rejected again until discarded | offer only Discard for a 4xx-rejected send? | Persist rejected versus unknown state in core/outbox; show the reason and Edit/Discard, retaining transient retries. | M | Sol |
| D28 | Phone send recovery: Plain Cancelled hides prior uncertainty | keep this? | Preserve an execution-unknown recovery note after Cancel and display it across clients, sharing D43’s presentation work. | M | Sol |
| D30 | Native mobile phase 1: iOS uses round project dots where Android and desktop use lettered squares | use lettered squares on iOS? | iOS uses lettered squares like web, in Deck and New chat. | S | owner call |
| D38 | Web P1 batch: An `abort()` that throws releases the mic claim | keep releasing it? | Report abort failure and retain uncertain capture state until a real end event or explicit reload. | S | Sol |
| D43 | Claude recovery: Claude recovery caps the unseen text it returns at 64 KiB; the cut is named in the evidence but the tail is dropped | keep the cap? | Keep 64 KiB, but display existing recovery evidence for completed/interrupted recovery in web, core and both phones. | M | Sol |
| D46 | Strip cache and tab sync (needs owner OK): The cap counts chats, not bytes: 50 chats of 100k turns would be 80 MB, up to 160 MB after in-place appends double a list | cap the cache by bytes, not chats? | Cap the turn cache by capacity-weighted bytes at 32 MiB; the bench of the limit goes to the checklist. | S | mine |
| D50 | Move a chat: A fix holding a shared device lock for the whole hub request is parked on branch `held/hub-device-lock` | let a revoke wait behind a long move step, even one uploading files? | Serialize device recheck with each durable transfer mutation; hold no device lock across network/file transfer. | M | agreed |
| D51 | Move a chat: A chat on a non-default account lands on the target's Default account, with no account mapping across machines | map accounts by label? | Pick the destination account explicitly on a move and store it; never infer from labels. Blocked on schema. | M, contract, schema | owner call |
| D52 | Move a chat: A source lock has no expiry: if the hub is gone for good, the source stays locked until `resolve` or `cancel` can reach it | auto-unlock after N hours? | Add a recovery banner using guarded Resolve/Cancel; require hub recovery and target verification before unlocking. | S | Sol |
| D54 | Accounts: Symlinked existing account folders are resolved and accepted | accept symlinks? | Refuse symlinked account folder components without following them; keep alias and default-folder checks. | M | owner call |
| D55 | Accounts: Web: Continue on X only switches, what to resend is a product call | resend the last message on a switch? | Keep switching without resend; rename the web action to “Switch to X” and retain explicit send/retry actions. | S | Sol |
| D56 | Accounts: Default is not offered as a switch target | is Default a switch target in the limits menu? | Offer Default from named accounts when its native sign-in status permits; reuse status data on menu opening. | S | Sol |
| D64 | Sharing export: Redaction is word-based and best effort; no real-transcript corpus was run, the preview is the safeguard | leave as is? | Freeze the full export for review in the share UI; share those exact bytes and soften the masking guarantee. | M | Sol |
| D71 | Agent MCP server: An MCP-enabled turn never parks warm (a parked agent would outlive its token), so each turn cold starts in enabled projects | keep this? | Preserve token expiry; prevent MCP-process reuse with stale credentials, preserve active background work, then release on native idle. | M | Sol |
| D73 | Agent MCP server: If the journal write for a finished call fails, the call still returns and the failure is only logged | fail the call when its journal write fails? | Return already-executed results; journal successful database write tools inside their existing mutation transactions. | M | Sol |
| D76 | Preview browser: A paired device that confirms a port reaches any HTTP listener on the host's loopback that the user owns and Markhor does not exclude | add a per-device preview switch like the terminal's? | Per-device Preview switch like Terminal; existing devices keep it on; turning it off revokes tickets at once. | M, contract | owner call |
| D79 | Preview browser: Copy URL copies the local dev address, not the gateway's | copy the gateway URL, which carries an enter ticket? | Rename the action “Copy host-local URL” in `preview-more-items.ts`; keep the local address. | S | Sol |
| D84 | Agent CLI management: The hub forwards `agents` routes, so a hub device can start an update on a machine | may hub devices start agent updates? | Agent CLI updates need the owner on a direct host; enforce in routes and peer forwarding. | S | owner call |
| D86 | Voice mode: A voice send is a plain queued message: staged files, reply comments and multi-model send are not included | include them? | Label voice confirmation “text only” in `voice-mode-bar.tsx`; preserve staged extras and avoid automatic fan-out. | S | Sol |
| D95 | Scheduled tasks: The server does not see Mac wake; it checks wall time at least once a minute | accept the 1 min wall-time check? | Scheduler sleeps until the next due time, capped at 60 s so a Mac wake is noticed, and runs no tick while no task is enabled. | S | mine |
| D96 | Scheduled tasks: A send that cannot confirm is retried 3 times 2 s apart on derived ids, then left `pending` for boot to fail | keep this? | Preserve deterministic IDs; expose exhausted pending sends and recovery immediately in server/web schedule handling. | S | Sol |
| D100 | PR read: The header, checks, conversation and diff caches expire on their own clocks, up to 60 s apart outside Refresh | align the TTLs? | Poll PR checks every 15 s only while a check is pending and the PR pane is visible; stop otherwise. | S | mine |
| D102 | PR review writes: No per-draft write rate limit server side | is the 100 draft cap enough? | Apply the existing mutation limiter to draft PUTs and other mutation methods in `access-auth.rs`. | S | Sol |
| D107 | Dictation: On-device recognition is listed only for languages with downloaded assets, so a Mac in another system language gets "not available" with no download button | show a system settings hint? | Add a language/settings hint to `dictation-notice.ts`, reusing the existing settings action. | S | agreed |
| D108 | Git actions: An adapter that does not report warm activity is treated as idle and released before git runs | refuse git when an adapter reports no warm activity? | Reject Git operations when native activity is unknown in `warm-folder-admission.rs`; retain known-idle teardown. | S | Sol |
| D110 | Checkpoints: Ownership and ACL metadata are not preserved | accept this? | Checkpoints restore content and mode only; say so in the restore dialog. | S | owner call |
| D117 | Reply comments: A quote jump matches by text, not block id | put block ids into sent reply comments so jumps work after send? | Decline ambiguous quote matches in `reply-comment-find.ts`; keep IDs out of agent text. | S | Sol |
| D118 | Parked Claude agents: A Claude session file whose recorded folder cannot be verified is hidden from the import list instead of greyed out | grey out unverifiable import sessions instead of hiding them? | Return an existing `Unreadable` row from Claude `session-list.rs`; keep import disabled. | S | agreed |
| D120 | Agent hardening: A busy parked agent evicted by the cap or a launch-setting change still loses its background work | end a busy parked agent when launch settings change? | Refuse incompatible launch changes while native background work is busy, through settings and warm admission; share D141’s fix. | M | Sol |
| D122 | Attachments: Images over the limits are refused, not downscaled | downscale oversize images? | Add bounded, user-triggered resizing through the existing web image worker and native pickers; retain server validation. | M | agreed |
| D125 | Session import: A Codex first-start duplicate chat is possible | add a unique native-id owner column, a schema decision? | Add atomic native-session ownership across import and first-start registration, including an import gate while Codex identity is unresolved. | M, schema | Sol |
| D127 | Session import and to-do panel: Terminal-active is file mtime only (no process check), rechecked every 15 s and on focus | add a process check? | Keep mtime as advisory; remove the interval in `use-import-status.ts`, refreshing on focus or explicit action. | S | Sol |
| D130 | Agent stdin and held requests: Parked readers keep unbounded held requests (Claude, Codex) and Pi's stdin queue is unbounded | refuse or apply backpressure? | Bound parked requests and all three stdin paths by count and bytes; return typed overload errors while preserving accepted steers and control replies. | M, contract | agreed |
| D131 | Agent stdin and held requests: Claude images over 5 MiB ride as a path note without telling the sender | compress or add a notice kind? | Reject oversized Claude inline images before writing the prompt in `turn-input.rs`; use D122 resizing or explicit file delivery. | S | Sol |
| D135 | Tauri shell: The Keychain token mode is built but off, and the page still keeps its token in WebView storage | turn Keychain mode on? | Verified Keychain migration and memory-only desktop tokens; clear stored copies only after success. Later wave, reviewed alone. | M, contract | owner call |
| D137 | Tauri shell: No `markhor://pair` link, paste the pairing link instead | add the deep link? | Route confirmed markhor://pair links through existing pairing. Later wave. | M | owner call |
| D138 | Tauri shell: A server with a newer enum value in `MoveDirection` or `MoveStage` fails the parse, because a web test asserts they reject unknown values | allow unknown? | Deserialize only required count fields in desktop `conversation-counts.rs`; keep domain and mutation enums strict. | S | Sol |
| D140 | Phone push: A lost away report and tabs overwriting each other's presence need a window id in the report and retained notices | add a window id to the presence report, a contract change? | Add a window id to the presence report (original pick); keep presence beats, which run only while a tab is visible. | S, contract | mine |
| D141 | Warm chats: A launch-setting change still kills a busy parked agent (gracefully) instead of refusing | refuse or kill? | Apply D120’s shared busy guard before incompatible settings take effect; never kill background work to apply them. | M | agreed |
| D142 | Phone push: Push still keys devices by subscription id; switch to hub device ids so revoking a device stops its pushes | have the hub relay the Mac's run events into its push watcher and key devices by hub device id? | Relay peer notices over at most one event stream per peer, only while a phone is subscribed. Later wave. | M, contract | owner call |
| D144 | Phone push: Presence beats count against the global 120 per minute mutation limit | exempt `/push/presence` from the 120/min bucket or give it its own bucket? | Give /push/presence its own keyed bucket (original pick). | S | mine |
| D146 | Process cleanup: Needs a design step | use `cgroup.kill` on Linux only? | Add owned Linux cgroup-v2 containment with durable identity and guarded fallback in process handling; add no per-chat supervisor. | M, schema | agreed |
| D147 | Agent isolation: Options: deny agents read access to Markhor's data folder in each agent's permissions (partial), or run agents under a separate OS user (the real fix) | deny read access now and use a separate OS user later? | OS-enforced data isolation for agents; design first, later wave. | L | owner call |
| D148 | Reference folders: Agents' shell commands (Bash) can still write into a reference folder; only edit tools are blocked | accept and document? | Best effort (Zain, 2026-11-09): edit tools stay blocked, shell is not guarded, no mode is refused; the settings note says so. | — | owner |
| D149 | Reference folders: A reference folder inside the project stays writable by Codex's own workspace sandbox, and user `writable_roots` or full access still apply | accept this? | Best effort (Zain, 2026-11-09), same as D148: no Codex sandbox mode is refused. | — | owner |
| D152 | Process cleanup (roadmap): A process started between spawn and its record write, or a reconcile-only OpenCode server, can outlive a `kill -9` on a Mac (systemd's `KillMode=control-group` … | use `cgroup.kill` on Linux only? | Add durable pre-exec registration/gating in adapter launch paths and remove history-only OpenCode startup; keep the Mac orphan guarantee explicitly open. | L, schema | Sol |

## Closed, nothing to build

| | Issue | Question | Answer | Size | Source |
|---|---|---|---|---|---|
| D1 | Details panel: Claude and OpenCode expose no sign-in start, so their rows keep the hint | keep hint-only sign-in for them? | Keep native sign-in hints for Claude and OpenCode. |  | agreed |
| D6 | Phone several servers: Find counts text the web hides | re-index or take a slow path? | Keep the reply-only recount; it already exists. |  | agreed |
| D9 | iPhone new chat: Voice in the new chat composer is not built, keyboard dictation covers it | build voice in new chat? | Use keyboard dictation in New chat. |  | agreed |
| D10 | Chat restore: `/conversations/{id}/restore` and its undo route have no web or mobile caller | delete both routes? | Keep the restore route and its undo contract. |  | Sol |
| D11 | Comments: A few comment rewrites are best guesses (speech `SAFETY:` lines, desktop `speech-objc`, cursor `plan:`) | accept as is? | Keep the inspected comment rewrites; make no runtime-safety claim from them. |  | agreed |
| D12 | Phone core: Not reviewed: iOS shell, Desktop Deck waves A and C, v0.1.0 bench, dictation, project search index, reply comments, turn diffs, bookmarks, activity line, open i… | schedule reviews of these areas? | Keep these areas queued for independent reviews; do not mark them reviewed. |  | agreed |
| D13 | Apple design pass: No two-finger swipe back | build it? | Leave two-finger navigation out. |  | agreed |
| D16 | New chat base branch: The base-branch pill on the new-chat screen is not built, since the chat exists before that screen shows | build the pill? | Keep base selection in the new-worktree dialog. |  | agreed |
| D23 | Native mobile phase 3: Attach in New chat is not built, since uploads need an existing conversation | build upload before chat? | Defer attachment staging before chat creation. |  | agreed |
| D24 | Phone send recovery: No design survives every write failing | accept the wipe repeating after a kill when every write fails? | Accept repeated fail-closed recovery when every durable write fails. |  | agreed |
| D27 | Phone send recovery: `abandoned_commands` rows are never pruned | how long to keep them and what runs the sweep? | Keep tombstones until the protocol can reject stale IDs independently; add no periodic prune. |  | Sol |
| D29 | Native mobile phase 1: Revisit only if the server gains a link-scoped approval token | keep the accepted race until then? | Keep the accepted race and server-side pending-approval validation. |  | agreed |
| D31 | Native mobile phase 1: Plex fonts are not bundled, the repo has woff2 only | bundle Plex on phones, which needs ttf or otf and changes all type? | Keep native system fonts on phones. |  | agreed |
| D32 | Worktree server: The Git older than 2.41 fallback is tested with a shim, not a real old git | install git 2.40 in CI? | Keep the shim and real fallback-command assertions. |  | agreed |
| D33 | Worktree server: Worktrees-parity items B14 to B17 are not built | build them? | Defer the unfinished items explicitly; do not erase them on the claim that their spec disappeared. |  | Sol |
| D34 | iOS app shell: Extra haptic events not built | which extra haptic events? | Close the missing-haptic-code decision; retain the separate device gate. |  | agreed |
| D36 | Android shell (Tauri 2): Vendored OpenSSL is kept (rustls needs rustls-platform-verifier's Maven AAR and JNI init) with the NDK ar and ranlib PATH workaround in `docs/android.md` | keep vendored OpenSSL? | Keep vendored OpenSSL in the frozen legacy shell until T1 removes it. |  | agreed |
| D37 | Fork native boundary: An OpenCode fork inherits the source's current instruction state, since v2.1.4 cannot freeze it | accept this? | Accept native OpenCode fork semantics without reconstructing instructions through prompts. |  | agreed |
| D39 | Agent identity refactors: A fifth copy of process-group and waitid handling sits in adapter-acp; a shared adapter-process crate would save about 150 lines per adapter | do this big refactor, which also touches the root Cargo.toml? | Defer the shared process crate. |  | agreed |
| D40 | Handoff and move speed: A move builds and writes the patch three times with about 9 serial git spawns each (needs a bench run); move block pages recount the window per page; copies run… | sync once at file end? | Keep per-chunk sync under the current transfer protocol. |  | agreed |
| D41 | ACP agent identity: A hostile local executable can fake that identity | pin the hermes binary by path or hash? | Hermes trust is the user-configured absolute path; no further pin. |  | owner call |
| D42 | Steer and drafts: Thought masking is exact only for a line up to 3 KB before the shown window; a longer line falls back to dropping the first word | raise the 3 KB line cap? | Keep the bounded scan and conservative fallback. |  | agreed |
| D44 | Claude recovery: Steers of runs started before the uuid change used random v7 uuids, so recovery gives Unknown for them | accept Unknown for old steers? | Keep Unknown for old steers that cannot be identified reliably. |  | agreed |
| D45 | Claude recovery: A steer's native uuid keeps 74 command-dependent bits; a collision is possible in principle and would need a stored mapping | accept the collision risk? | Accept the scoped collision risk for generated command IDs. |  | agreed |
| D48 | Strip cache and tab sync (needs owner OK): The change table behind the cache holds one temp row per touched user turn until commit, so rewinding a 25k-turn chat holds about 2.5 MB briefly | accept this? | Accept: the temp table is connection-local and holds about 2.5 MB briefly. |  | mine |
| D49 | Bench regressions: A file rewind still spends about 500 ms on 50 files in the safety snapshot, which starts one `git hash-object` per file (`checkpoint-restore-safety.rs`), under … | batch them with `--stdin-paths`? | Keep handle-based hashing and existing bounded concurrency. |  | agreed |
| D53 | Move a chat: The queue banner reads `Queue paused · moved from <machine>` | what exact wording, since the spec's wording is not in the repo? | Keep 'Queue paused · moved from …'. |  | owner call |
| D57 | Accounts: OpenCode accounts are Later | build OpenCode accounts? | Defer OpenCode accounts without adding servers or credential-copying machinery. |  | agreed |
| D58 | Continue in another agent: A failed first attempt leaves its divider above the failed message and the retry reuses it | should a retry open a new divider? | Reuse the existing divider on retry. |  | agreed |
| D59 | ACP agents: Every turn starts a new process and reloads the session (`session/load` replays history), so a slow-loading agent pays it every turn | keep ACP processes warm? | Keep per-turn ACP processes and prefer advertised native resume; add no warm-per-chat pool. |  | Sol |
| D60 | ACP agents: Reference folders cannot be kept read-only, so a turn with references is refused | allow references on ACP agents with a warning? | Keep refusing unsupported read-only references. |  | agreed |
| D61 | ACP agents: The only usage event is the context meter from `usage_update` | leave as is? | Keep reported context usage; leave unavailable spend unknown. |  | agreed |
| D62 | ACP agents: The fake-agent tests need python3 on PATH | skip them when python3 is missing? | Keep python3 as an explicit test prerequisite. |  | agreed |
| D63 | Sharing export: Images list names only: no embedding, 20 MiB cap, no Markdown links | embed images? | Keep image names, the cap and self-contained text exports. |  | agreed |
| D65 | Onboarding: The device token mint cannot be checked against the peer name first, it runs before `peer add` in the pipe | mint the token before peer add? | Keep mint-first tokens with explicit revoke recovery. |  | owner call |
| D66 | Onboarding: Enter and Esc inside setup are fixed keys, not shortcut registry rows, and setup stops Cmd and Ctrl chords reaching the app's hotkeys | add a Continue setup shortcut row behind the setup modal? | Keep Enter/Esc local to setup and suppress underlying app shortcuts. |  | agreed |
| D67 | Onboarding: The what's new step, shortcuts tour and per-step illustrations are out | build the tour? | Leave the tour and additional illustrations out. |  | agreed |
| D68 | Shortcut editor: The phone has no shortcuts page | build one? | Keep the existing phone-width web Shortcuts page; add no duplicate native editor without native bindings. |  | Sol |
| D69 | Shortcut editor: Sequences, per-project keys and syncing stay out | build them? | Keep sequences, per-project bindings and syncing deferred. |  | agreed |
| D70 | Agent MCP server: Pi gets no tools, the extension bridge was not built and pi's extension API is unverified | build it? | Defer the Pi bridge because it adds agent-facing tool context, not because no implementation reference exists. |  | Sol |
| D72 | Agent MCP server: The 6-a-minute and 120-calls-a-minute windows live in memory and reset on restart | persist the MCP rate windows? | Keep rate windows in memory with request-driven expiry. |  | agreed |
| D74 | Agent MCP server: `read_chat` returns the last assistant block of each turn, not every block | return every block? | Keep bounded final-reply text rather than returning every block. |  | agreed |
| D75 | Agent MCP server: Preview and PR tools, a child on another machine, and use outside MCP clients stay Later | build them? | Keep preview/PR tools, cross-machine children and external MCP use deferred. |  | agreed |
| D77 | Preview browser: The `MARKHOR_ORIGIN` marker is set on terminals and script runs only, so a server an agent starts through its own shell tool is not listed | mark agent-shell servers? | Keep existing origin propagation; add no prompt instrumentation. |  | Sol |
| D78 | Preview browser: Body URLs are not rewritten, so Next.js absolute asset URLs are not fixed | rewrite body URLs? | Keep streaming bodies unchanged. |  | agreed |
| D80 | Preview browser: No Screenshot to chat | build it? | Omit Screenshot to chat for this version. |  | agreed |
| D81 | Preview browser: A page served over https cannot frame the http gateway, and it says so | change this? | Keep the explicit mixed-content refusal. |  | agreed |
| D82 | Agent CLI management: Through the hub the terminal is not forwarded, so the card shows the host command | forward it? | Keep the host command and direct-host terminal boundary. |  | agreed |
| D83 | Agent CLI management: Pi checks a fixed list of five providers (anthropic, openai-codex, openai, google, github-copilot), and its login is `pi` then `/login`; OpenCode shows only sig… | change the Pi provider list? | Retain the existing bounded CLI-discovered providers plus five fallbacks. |  | Sol |
| D85 | Voice mode: Read-aloud credential masking is left as is, secrets in the user's own content are not ours | leave as is? | Accept best-effort masking of spoken content. |  | owner call |
| D87 | Voice mode: Spoken summaries, talking over the reply and realtime voice are not built | build them? | Omit generated summaries and realtime voice. |  | agreed |
| D88 | Chat group (multi-model send): Projectless and in-folder groups need Ask for every target | change this? | Retain Ask for projectless and shared-folder groups. |  | agreed |
| D89 | Read aloud: Per-chat "Read replies aloud" (auto-read on the sending, foreground device) is not built | build it? | Keep manual read-aloud; omit automatic playback. |  | agreed |
| D91 | Terminal: The "terminal through the hub" switch does not exist, the hub never forwards terminals | add it? | Keep hub terminal forwarding unavailable. |  | agreed |
| D92 | Terminal: Loopback links open a new tab until the preview lane adds its callback | wait for the preview lane? | Keep the existing terminal-to-preview callback. |  | Sol |
| D93 | Terminal: No "Also open on <device>" notice | show it at all? | Omit cross-device terminal presence notices. |  | agreed |
| D94 | Terminal: `@xterm/xterm` 6.0.0 was added as the web renderer although the spec names no package | keep xterm? | Keep the existing lazy-loaded xterm renderer. |  | agreed |
| D97 | PR review web: Drag-to-select a range is not built, it is tap then tap again | build drag-select lines in PR review, a new feature? | Retain the existing drag-range implementation. |  | Sol |
| D98 | PR review web: With no chat (project PR list), hand-offs, Add to agent and Merge are hidden | show them with a chat picker? | Keep the existing explicit project-chat picker for agent actions. |  | Sol |
| D99 | PR review web: Pickers stay Later | build them? | Close the project-chat picker gap; add no duplicate picker. |  | Sol |
| D101 | PR review writes: Drafts are one owner per server, with no user column | add a user column? | Keep drafts scoped to the single-owner server. |  | agreed |
| D103 | File browser: The open set stores at most 2,000 folders per chat | keep the cap? | Keep 2,000 persisted folder expansions. |  | agreed |
| D104 | Rich replies: Only a worker engine meets it (the WASM mermaid renderer, partial syntax) | close as accepted? | Close as an accepted Mermaid budget exception, without claiming the gate passed. |  | agreed |
| D106 | Rich replies: Line numbers, HTML and SVG preview buttons and per-turn screenshots are Later | build them? | Omit the additional preview and screenshot features. |  | agreed |
| D109 | Retry and edit: Keep files is a button beside restore, not a toggle | make it a toggle? | Keep the two explicit send actions. |  | owner call |
| D111 | Checkpoints: Restore after a crash needs every later turn saved, a crashed last turn blocks it | let a crashed last turn restore, which needs a definition of the last end tree? | Keep file restoration refused without the saved end tree; retain chat-only rewind. |  | Sol |
| D112 | Rewind and fork: Rewind and Fork buttons sit on the user row though the spec says the reply | put them on the reply or keep the user row? | Keep rewind actions on the user row. |  | owner call |
| D113 | Project search index: Folders over 300,000 files stay on `git grep` | keep that cap? | Keep the 300,000-file cap and on-demand Git fallback. |  | agreed |
| D114 | Live activity line: No hidden-tab activity titles | put activity in the tab title? | Keep approval attention as the tab-title owner. |  | agreed |
| D115 | Message row: Bookmarks across chats and clock skew are not built | build them? | Retain per-chat bookmarks; omit global bookmark and clock-sync machinery. |  | agreed |
| D116 | Reply comments: The send limit (200,000 characters) was invented | keep it? | Keep the 200,000-character formatted-send cap and visible refusal. |  | agreed |
| D119 | Agent hardening: Full access or Auto blocked by Claude settings or root is refused with the reason, not downgraded, and a downgrade needs a notice kind in the contract | keep refusing instead of downgrading? | Keep explicit native refusal; drop speculative downgrade-notice work. |  | Sol |
| D121 | Steer: Requeued steers wait while the queue is paused after Stop, failure or restart | should a requeued steer run while the queue is paused? | Preserve the pause for requeued steers. |  | agreed |
| D123 | Attachments: Claimed attachments are never deleted, Markhor has no chat delete | delete claimed attachments? | Retain claimed attachments while durable messages reference them. |  | agreed |
| D124 | Attachments: Thumbnails use their own 4 MiB URL cache, not the 16 MiB cap | share one budget? | Keep the separate thumbnail and Markdown cache budgets. |  | agreed |
| D126 | Session import and to-do panel: "Other folders" is not built | build it? | Omit Other folders for this version. |  | agreed |
| D129 | Session import and to-do panel: OpenCode and pi session import and "Show full history" are Later | build them? | Keep bounded imports and the current supported harnesses. |  | agreed |
| D132 | Find and minimap: Cmd/Ctrl+F is a fixed key | change this? | Keep the existing rebindable Find action. |  | Sol |
| D133 | Layout parity: Diff sheet focus is not trapped, non-modal by design | keep it non-modal? | Keep columns non-modal and the existing narrow-sheet focus handling. |  | Sol |
| D134 | Composer power: `@` waits for the full listing (no 300 ms partial answer) and searches only the first 25,000 files | stream partial `@` results past 25,000 files? | Keep the 25,000-file cap and existing truncation note; omit a streaming protocol. |  | agreed |
| D136 | Tauri shell: The menu bar follows only the window's server, not paired peers | follow paired peers too, which needs the page to hand other servers' tokens to the shell? | Keep the shell limited to its current server origin. |  | agreed |
| D139 | Tauri shell: Launch at login and updates are later | build them? | Keep existing installer/service launch and update handling; omit another shell updater. |  | agreed |
| D143 | Phone push: Best effort: no durable outbox, so pushes still retrying are lost on restart and runs that end while the server is down never push | accept best-effort push? | Accept best-effort push; keep the journal and chat state authoritative. |  | agreed |
| D145 | Seen marks: Fine unless the columns are damaged; then those chats show unread | accept this? | Accept unreconstructable legacy seen positions; do not promise that every corruption becomes unread. |  | Sol |
| D150 | Seamless across machines (Zain's wish): Pairing changes are auth changes and need Zain's sign-off | which candidate first? | Keep per-server pairing. |  | owner call |
| D151 | Web UI gaps: Cmd+N is usually taken by Chrome and Safari for a new window | change this? | Keep Cmd/Ctrl+N as app-only; retain browser buttons, palette and rebinding. |  | agreed |

## Moved to the test checklist

| | Issue | Question | Answer | Size | Source |
|---|---|---|---|---|---|
| D2 | Fast panes: Preview slot reuse cannot be shown in the mock because its previews are `data:` URLs and a real port needs a local server, so only unit tests cover it | give the mock real ports with a local server? | Keep the static mock; bench reuse against the real gateway. |  | agreed |
| D19 | Cursor adapter: Print mode has no approval channel, so only Full access exists, and plan mode is the read-only option | accept Full access only for Cursor? | Cursor runs full-access only; live-check plan mode before calling it read-only. |  | owner call |
| D35 | Debt batches A to C: Tauri items of batch E wait for the mobile work | drop them with T1? | Retire mobile-only batch items after S15/T1; retain desktop Tauri debt. |  | Sol |
| D47 | Strip cache and tab sync (needs owner OK): The v44 covering index adds about 0.9 MB of disk per 25k user turns and warms the page cache | accept this? | Keep the covering index provisionally; bench disk, RSS and timeline latency together. |  | agreed |
| D90 | Read aloud: Pause on the desktop is SIGSTOP, so queued audio may play for a moment | change this? | Keep SIGSTOP provisionally; check buffered playback and resume on real speakers. |  | agreed |
| D105 | Rich replies: The first chunk grows 1.7 KiB gzip for callout, table, code and lazy-loading glue, spec said +0 | accept? | Benchmark the current initial chunk and rendering costs before waiving the +0 budget. |  | Sol |
| D128 | Session import and to-do panel: Claude `TaskList` output is parsed by guess and `~/.claude/tasks` is read only when that output is unreadable, so a task list made in a terminal before import a… | show Claude TaskList from `~/.claude/tasks` on import, with no real fixture? | Validate a real task-file/list-identity fixture before adopting an import-time read; never request TaskList from the agent. |  | Sol |

## Owner calls, 2026-11-09

Zain took these picks:

- Submodules and start-from-remote for new chat worktrees stay out.
- The never-reviewed areas get a Sol review in wave 6.
- Phone send recovery: the case where all three 401 writes fail is accepted; the Terra review is replaced by a Sol review in wave 4.
- Worktrees parity: B16 (agent worktree tools) is dropped for agent tokens; B17 stays Later.
- Limit, model, command and usage probes stay on the Default folder; no per-account probe processes.
- Read-only share links, live guest view and gist posting stay out.
- Agent preview tools are dropped; element picking, logs and Mac previews through the hub stay Later.
- The four-worktree target is 3.5 s warm, since four plain `git worktree add` runs take 2.95 s.
- No HEIC decoder dependency; HEIC converts only where the browser decodes it.
- Running agents as a separate OS user, and one place across the VPS and the Mac, stay open as design work.
- Buttons default to soft corners, not pills.
- The max-effort jet animation stays in the effort control.
- Onboarding shows the folder picker above the added projects.
- Read aloud sender provenance is dropped; its meaning was never set.
