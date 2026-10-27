NEEDS FIX

Reviewed `origin/fix/security-terminal-preview-mcp` at **`2fb280b0`**. The findings below are source traces; line numbers refer to that branch head.

### Findings

1. **P1 — Codex 0.146 still exposes the MCP token through its snapshot file.** `crates/adapter-codex/src/spawn-extras.rs:55` gives the token to the app-server process. The leaf override at line 22 makes a normal command environment empty, but Codex 0.146’s default snapshot captures inherited exports and writes them to `CODEX_HOME/shell_snapshots`; a command with access to that file can read the token. Disable snapshots for affected versions or use an injection mechanism that keeps the token out of snapshot capture. Verify with a dummy token. [Codex 0.146 snapshot source](https://raw.githubusercontent.com/openai/codex/rust-v0.146.0/codex-rs/core/src/shell_snapshot.rs), [default feature setting](https://raw.githubusercontent.com/openai/codex/rust-v0.146.0/codex-rs/features/src/lib.rs).

2. **P1 — The delegated ceiling check can approve different controls from those launched.** `crates/server/src/queue/queue-claim.rs:54` snapshots the child’s mode into the claim. If the parent and child are both lowered from FullAccess to Ask after the claim, `crates/server/src/dispatch/dispatch-run.rs:73` checks their *current* database modes and passes, but line 107 launches the old FullAccess `claim.controls`. Check the actual claimed controls against the parent’s ceiling and coordinate the check with dispatch.

3. **P1 — Linux can still forward to a replacement listener.** `crates/server/src/preview/preview-scan-parse.rs:28` treats an IPv6 wildcard as covering IPv4, but line 35 discards IPv4-mapped IPv6 listeners. If approved process A holds `[::]:5173` with `IPV6_V6ONLY` and process B holds `[::ffff:127.0.0.1]:5173`, B is omitted while A appears to cover `127.0.0.1`; `preview-sweep-ports.rs:26` therefore accepts the ownership check. Discovery can also probe B as A. Account for mapped listeners and establish actual family coverage before forwarding.

4. **P2 — An in-flight MCP call survives an off/on cycle.** `crates/server/src/mcp/mcp-http.rs:61` copies the scope at authentication. If `create_chat` pauses in worktree preparation, tools are switched off and then on, `mcp-tool-create.rs:138` sees only that tools are currently enabled and commits using the revoked scope. A wait can likewise return after the cycle. Carry and check the token or project generation at the effect and before returning reads.

5. **P2 — A revoked create can still make an orphan worktree.** A call authenticated before switch-off can wait for `mcp-tool-create.rs:75`, then run `prepare` at line 130 after switch-off. `crates/server/src/worktree/worktree-add.rs:69` creates the Git worktree and branch before the database check rejects the call; the returned `AddedWorktree` has no cleanup. Reauthorize before preparation and clean up newly created worktrees if the final authorization fails.

6. **P2 — A malformed upstream policy can erase the capture denial.** `crates/server/src/preview/preview-permissions-policy.rs:35` appends the capture directives to unvalidated upstream text. An upstream value such as `geolocation=(` produces an invalid combined header, which Chromium’s structured-header parser rejects entirely. The browser-enforced capture denial is then absent, subject to the browser’s other permission and secure-context rules. Validate the upstream policy and fall back to a valid denial if it cannot be merged. [Chromium parser](https://chromium.googlesource.com/chromium/src/third_party/%2B/3b923b26fd689940fd996ea4c7e415c38708b7c0/blink/renderer/core/permissions_policy/permissions_policy_parser.cc).

7. **P2 — Linux accepts an incomplete listener table as complete.** `crates/server/src/preview/preview-scan-linux.rs:14` skips an unreadable TCP table and line 34 succeeds if the other table was read. If `/proc/net/tcp` is inaccessible while `tcp6` is readable, an IPv4 competitor can be invisible while an approved IPv6 wildcard appears to cover IPv4. Treat incomplete ownership information as unverified.

### Earlier review dispositions

- **Terminal host-token bypass — CLOSED.** `terminal-access.rs:12` refuses owners without a device ID; `capability-gate.rs:40` applies it to terminal access.
- **Terminal partial-write replay — CLOSED.** `terminal-pty.rs:83` records each successful write in session-owned state via `terminal-session-input.rs:79`.
- **Cross-preview WebSocket — CLOSED.** `preview-gateway-forward.rs:48` checks the original Origin before rewriting.
- **Replacement listener — STILL OPEN.** The reported IPv4-wildcard-to-`::1` sequence is blocked, but the mapped-address sequence in finding 3 defeats the broader ownership check.
- **Native microphone denial — CLOSED at source level.** `apps/desktop/src-tauri/src/window/preview-window.rs:47` returns `Deny` for every permission kind, and line 60 installs it. No WKWebView test was run.
- **Revoked streams — CLOSED for the reported scenarios.** `preview-gateway-body.rs:55` cuts uploads, `preview-gateway-forward.rs:90` guards pending requests, and `preview-sweep.rs:60` cuts sessions before the bounded listener read.
- **Codex token in command environment — STILL OPEN for token exposure.** The direct `printenv` scenario is addressed; finding 1 exposes the same token through the 0.146 snapshot file.
- **Existing-child ceiling — STILL OPEN.** The original queued-before-lowering sequence is checked, but finding 2 launches stale claimed controls.
- **Creation with stale settings — CLOSED.** `mcp-tool-create.rs:139` rechecks and uses the current parent settings in the creation transaction.
- **Switch-off race — STILL OPEN.** Findings 4 and 5 show effects that can outlive revocation.
- **Codex override weakens the user’s policy — CLOSED.** `spawn-extras.rs:22` changes one `set` key instead of replacing `exclude`; it does not introduce the 0.164 legacy `exclude`/`filters` conflict.
- **Unrelated upstream permissions removed — CLOSED for the reported valid policy.** `preview-permissions-policy.rs:35` preserves `geolocation=()`; malformed input remains the separate finding 6.
- **Another project’s switch-off drops tools — CLOSED.** `mcp-sessions.rs:31` and `:62` use per-project generations.
- **Changed terminal retry acknowledged — CLOSED.** `terminal-input-log.rs:67` compares the full payload before returning its remainder.
- **Unreadable Linux FDs treated as no listener — CLOSED for FD permission errors.** `preview-scan-linux.rs:136` propagates the inspection error; `preview-sweep.rs:146` marks the slot unverified instead of stopped. The incomplete-table case is finding 7.

The suggested `SessionEnd` simplification is also present: `preview-session-end.rs:20` awaits one change.

The **leaf override order** is correct in both tagged versions: explicit overrides are restored after snapshot replay. Codex 0.164 additionally filters explicitly overridden exports when rendering its snapshot; 0.146 does not. [0.146 replay](https://raw.githubusercontent.com/openai/codex/rust-v0.146.0/codex-rs/core/src/tools/runtimes/mod.rs), [0.164 snapshot rendering](https://raw.githubusercontent.com/openai/codex/rust-v0.164.0/codex-rs/shell-command/src/shell_snapshot_render.rs).

`git diff --check` exited successfully and the checkout remains clean. **Confidence: 88%** in the source-level verdict: the failure paths are concrete, but the races and platform behavior were not run.

Not checked: builds, tests, Linux socket behavior, live Codex, or WKWebView. I found no definite Linux compile error by inspection; that is not a compile result.

