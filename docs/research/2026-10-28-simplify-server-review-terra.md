NEEDS FIX

Reviewed the locally available PR head `06222940e5dd8f1f14fc07c7b90dba76308208be` against merge base `4d66148cc08baac40f2a47cc028b588f469db52f`. All line numbers below refer to the PR head.

### Property dispositions

- **P1 1 — CLOSED at source level.** `crates/server/src/preview/preview-gateway-forward.rs:48` checks a WebSocket’s original Origin before `preview-headers.rs:106` replaces it. A browser handshake from slot A to slot B is refused before forwarding.
- **P1 2 — OPEN.** The new check verifies the current listener, not the peer of the socket it just connected. PID reuse and an incomplete Linux listener table provide additional ways to approve a replacement. See findings 1–2.
- **P1 4 — OPEN.** Uploads, pending requests, response streams, and established tunnels have session-end guards, and the ordinary successful-sweep path retains the earlier fix. A device-list read failure, however, leaves revoked owner sessions usable. See finding 3.

### P1 findings

1. **The listener check is not tied to the connected peer.** `crates/server/src/preview/preview-gateway-client.rs:90` connects first; `preview-listener-check.rs:34` then scans the *current listeners* and `preview-sweep-ports.rs:26` checks their PIDs. Suppose approved process A frees the port, B listens and accepts the gateway connection, B closes its listener while keeping the accepted socket, and A rebinds before the scan. The scan sees A, returns `Holds`, and the request is sent over B’s already-established socket. Address-reuse settings can permit the rebind while B’s accepted connection remains open.

   **Fix:** verify the peer of the specific established socket against the approved process incarnation using a platform mechanism that fails closed when identity cannot be established. A listener snapshot before or after `connect` alone does not close this race.

2. **The new check omits the process start marker, and Linux can accept a partial table.** `preview-registry-open.rs:48` records A’s start marker, but `preview-listener-check.rs:24` retains only its PID. If A exits and B obtains the same PID and port before the next `preview-sweep.rs:109` check, B passes verification. Separately, the previously reported partial-table issue remains: `preview-scan-parse.rs:49` skips a missing `/proc/net/tcp`, while `preview-scan-linux.rs:34` accepts the remaining table. With A on an IPv6-only wildcard and B on IPv4, the IPv6 wildcard is treated as covering IPv4 while B is hidden.

   **Fix:** bind verification to the recorded start marker and fail closed when a required address-family table is unavailable. The Linux mapped-address parser does normalize mapped IPv4 addresses when the table is present. The macOS parser does not normalize a mapped literal; actual macOS output and binding behavior need platform validation.

3. **Revocation fails open when the device list cannot be read.** This is inherited behavior. After a successful device revoke, an unreadable or invalid `devices.json` makes `preview-sweep.rs:79` return `None`; `preview-sweep.rs:137` then skips `drop_unknown`. `preview-access.rs:143` continues accepting the unexpired cookie, so requests and existing streams can remain usable beyond the five-second requirement while the read failure persists.

   **Fix:** notify preview sessions directly on revoke, or fail closed for owner-bound sessions and tickets when their device status cannot be verified. Expiry is still processed when the sweep reaches `cut_sessions`.

### P2 findings

4. **Slow Linux checks can accumulate outside the connection limit.** Each fresh connection starts a `spawn_blocking` scan at `preview-scan-linux.rs:151`. The two-second timeout at `preview-sweep-ports.rs:11` stops waiting but does not stop the blocking closure. Repeated requests during slow scans can therefore accumulate blocking work and eventually queue it without backpressure, affecting other server work. This exposure increases with the PR’s move from one sweep to per-connection scans.

   **Fix:** bound scan admission and hold the admission permit until the blocking work actually finishes; shed or fail closed for excess requests.

5. **Idle pool entries are not reaped on time.** `preview-gateway-client.rs:119` removes expired entries only when another request calls `take`; `:132` has no cleanup timer. An upstream with a long idle timeout can retain up to eight sockets per slot after browsing stops, potentially until the slot closes after its 30-minute idle period. The retained pool itself is bounded; this is a cleanup regression from the prior timed pool.

   **Fix:** reap ready idle senders on a timer, or use a pool with an actual idle timeout.

6. **The connection limit does not bound WebSocket tunnels.** This is inherited behavior. `preview-gateway.rs:43` acquires a permit for the HTTP connection, but after an upgrade the connection future ends and drops it; `preview-gateway-forward.rs:132` starts a tunnel without carrying that permit. An authenticated client can sequentially open more than the configured limit and retain the tunnels.

   **Fix:** keep the permit with the tunnel until it closes. Also verify stalled upgrades: `preview-gateway-tunnel.rs:17` waits for both upgrade futures before it starts watching session end.

For the requested path trace: pooled reuse sends on the existing TCP connection; an unsent retry opens a fresh connection and runs the same check; WebSocket handshakes use that client path. Discovery also sends its own fixed HTTP probe without this check at `preview-probe.rs:9`; that probe contains no forwarded user request.

The non-preview skim covered the security-sensitive MCP, dispatch, terminal, and redaction changes; it was not a full review of all 107 changed files. `git diff --check` passed and the checkout remains clean. **Confidence: 90%** in the source-level findings.

🟡 Fixes remain. No builds, tests, socket races, or platform behavior were run.
