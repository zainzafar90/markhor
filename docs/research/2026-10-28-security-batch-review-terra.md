NEEDS FIX

Reviewed PR head `cb9ab217` against `origin/main`. The statuses below are based on source traces, not runtime reproductions; line numbers refer to the PR branch.

### Terminal

1. **CLOSED — Host token bypass.** `crates/server/src/terminal/terminal-access.rs:7` rejects an owner without a device ID, and `crates/server/src/http/capability-gate.rs:40` applies that decision to terminal routes. Traced the printed host-token request: it is refused. The local CLI can still grant a device access via `crates/server/src/access/device-cli.rs:87`.

2. **STILL OPEN — Partial write replay.** `crates/server/src/terminal/terminal-session-input.rs:77` records progress only *after* `write_all` returns; the counter lives inside the future at `crates/server/src/terminal/terminal-pty.rs:51`. Traced a partial PTY write followed by an HTTP/1 connection close before the two-second timeout: Hyper can drop the handler future, losing the counter, and the client retries the full batch. The prefix can execute twice. Store progress in session-owned state as each write succeeds, or make delivery survive request cancellation.

### Preview

1. **CLOSED — Cross-preview WebSocket.** `crates/server/src/preview/preview-gateway-forward.rs:48` checks the original Origin before rewriting it. A browser handshake from slot A to slot B is refused by `crates/server/src/preview/preview-headers.rs:39`.

2. **STILL OPEN — Replacement listener.** On Linux, `crates/server/src/preview/preview-scan-parse.rs:28` treats an IPv4 wildcard listener as owning both loopback families; `crates/server/src/preview/preview-sweep-ports.rs:21` trusts that result. Traced this sequence: approved process A closes its `::1:5173` listener but remains alive and binds `0.0.0.0:5173`; process B binds `[::1]:5173` with `IPV6_V6ONLY`. The sweep incorrectly concludes A still owns `::1`, so new requests reach B indefinitely. Linux permits the two family-specific bindings on one port. The macOS parser has the same family conflation at `preview-scan-netstat.rs:12`. Preserve address family and verify the actual upstream listener; fail closed when ownership cannot be established. [Linux socket documentation](https://www.kernel.org/pub/linux/docs/man-pages/book/man-pages-6.17.pdf).

3. **STILL OPEN — Native microphone denial.** The original `MediaDevices.prototype.getUserMedia` bypass is blocked by `apps/desktop/src-tauri/src/window/preview-window-deny.js:8`, but the requested native denial was not implemented. `preview-window.rs:54` installs JavaScript, and line 55 permits navigation to external HTTP(S) pages that do not receive the gateway’s policy header. The pinned Wry 0.55.1 delegate still grants native capture requests. **I did not establish a way through the new JavaScript lock**, so this is an unmet native security control and a platform validation gap, not a reproduced recording exploit. Deny in the native delegate and test a pop-out with an existing macOS microphone grant.

4. **STILL OPEN — Revoked streams.** Response bodies and completed WebSocket tunnels now observe session end, but `crates/server/src/preview/preview-gateway-forward.rs:82` forwards a streaming request body and awaits upstream headers without that guard. A device revoked during a slow upload can continue sending bytes upstream. Also, `preview-sweep.rs:45` waits for listener scanning before cutting sessions; macOS `netstat` may take five seconds (`preview-scan-macos.rs:11`), so a stale device snapshot plus another sweep can exceed the five-second limit. Guard uploads and pending upstream requests, and make revocation independent of listener scanning.

### Agent MCP

1. **STILL OPEN — Token reaches command environments on a supported Codex version.** `crates/adapter-codex/src/spawn-extras.rs:55` puts the token in Codex’s environment, while the new exclusion is at line 22. Markhor supports Codex **0.146** (`codex-version.rs:7`); that version’s default shell snapshot captures inherited exports and later sources them into login-shell commands, restoring the token despite the exclusion. A repository command can therefore print it. This is a source trace against the supported version, not a live CLI test. [Codex 0.146 snapshot source](https://raw.githubusercontent.com/openai/codex/rust-v0.146.0/codex-rs/core/src/shell_snapshot.rs), [snapshot replay source](https://raw.githubusercontent.com/openai/codex/rust-v0.146.0/codex-rs/core/src/tools/runtimes/mod.rs).

2. **STILL OPEN — Existing-child ceiling.** The new check correctly refuses a *new* message after the parent is lowered (`crates/server/src/mcp/mcp-tool-message.rs:53`). But a message accepted while parent and child are FullAccess can remain queued; after the parent is changed to Ask, `crates/server/src/queue/queue-claim.rs:51` dispatches it using the child’s FullAccess setting without rechecking the parent. Fence queued delegated work when the ceiling changes or recheck it at dispatch.

3. **CLOSED — Creation uses stale settings.** For the reported race, lowering the parent while worktree preparation is paused causes `crates/server/src/mcp/mcp-tool-create.rs:135` to recheck in the transaction and build the child from `current`, rather than the earlier settings. This is source-verified; the race test was not run.

4. **STILL OPEN — Switch-off race.** The specific stale **mint** is fenced by `crates/server/src/mcp/mcp-sessions.rs:66`. An already authenticated call retains a copied scope, however: `mcp-http.rs:61` resolves it once, and `mcp-tool-create.rs:129` can wait in worktree preparation while switch-off completes, then commit a new child at line 135 without checking enablement or a generation. Reauthorize in the effect transaction and cancel or reauthorize pending reads before returning their results.

For question **(c)**: a write that has already committed before switch-off can finish according to the existing child-lifecycle policy. A write whose effect commits **after** switch-off should be refused; an outstanding wait should not disclose child output after revocation.

### New bugs

- **P1 — Codex override weakens the user’s policy.** `spawn-extras.rs:22` replaces the existing `exclude` array. For example, a user’s `exclude = ["DATABASE_URL"]` is lost, exposing that value to commands. With the newer keyed `filters` configuration, adding legacy `exclude` can also make Codex reject the mixed configuration. A candidate that preserves other exclusions is a leaf override such as `-c 'shell_environment_policy.set.MARKHOR_MCP_TOKEN=""'`, together with disabling `features.shell_snapshot` for affected versions. This leaves an empty variable rather than the token and needs a dummy-token test across supported versions; it is not proof for every Codex execution path. [Codex 0.164 policy parser](https://raw.githubusercontent.com/openai/codex/rust-v0.164.0/codex-rs/config/src/shell_environment_policy.rs).

- **P2 — Preview weakens unrelated upstream permissions.** `crates/server/src/preview/preview-headers-response.rs:56` discards the entire upstream `Permissions-Policy` and replaces it with only capture restrictions. An upstream `geolocation=()` restriction is therefore lost, allowing a page to request location where the original response forbade it. Preserve unrelated directives while enforcing the capture restrictions.

- **P2 — Another project’s switch-off drops tools.** The generation at `crates/server/src/mcp/mcp-sessions.rs:31` is global. If project A is minting while project B is switched off, A’s mint returns `None` at line 73 and that turn starts without tools despite A remaining enabled. Scope the generation to the project.

- **P2 — A changed retry can be acknowledged.** `crates/server/src/terminal/terminal-input-log.rs:53` compares only the delivered prefix. After `echo ` is delivered from `echo safe\n`, a retry for the same sequence containing `echo unsafe\n` passes and sends the changed suffix; a retry containing only `echo ` can be acknowledged with the original suffix missing. Retain an identity for the complete original payload as well as its offset.

- **P2 — Linux scan treats unreadable FDs as no listener.** `crates/server/src/preview/preview-scan-linux.rs:40` turns an FD-directory read failure into an empty list. If a previously approved process becomes non-dumpable or `/proc` access is restricted, the next sweep marks its still-live preview stopped. Distinguish an inspection error from a confirmed missing socket, while refusing to forward when ownership is unknown.

The only small removal I identified is the loop in `crates/server/src/preview/preview-session-end.rs:15`: its sole sender never sends a value, so one `changed().await` suffices under that invariant.

`git diff --check` passed and the checkout remains clean. **Confidence: 90%** in the source-level findings; the native capture outcome remains unproven.

Not run: branch builds or tests, Linux socket probes, and WKWebView tests; the environment does not permit the required isolated worktree and build output.  
🟡 Security fixes and platform verification remain before merge.

