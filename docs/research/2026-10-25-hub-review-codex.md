**NO-GO for deployment.** Reviewed merge `0e33db4` against its first parent. The reviewed code is unchanged on current `main`. Seven findings, ranked below. No files changed.

1. **P1 — Revoking a device leaves its push subscription active.**  
   [device-store.rs:103](/Users/zainzafar/projects/fun/zenro/crates/server/src/access/device-store.rs:103), [push-subscription-store.rs:14](/Users/zainzafar/projects/fun/zenro/crates/server/src/push/push-subscription-store.rs:14), [push-watch.rs:99](/Users/zainzafar/projects/fun/zenro/crates/server/src/push/push-watch.rs:99)

   **Failure:** A paired phone enables notifications and is subsequently revoked. HTTP access and SSE stop, but future conversation titles, IDs, completion statuses and approval tool names still reach that phone. Revocation only removes the device record; subscriptions have no device owner, and delivery never checks device authorization. Current `main` already acknowledges this gap in `docs/problems-log.md`.

   **Fix:** Bind subscriptions to authenticated device IDs, disable their subscriptions on revoke, and recheck authorization before dispatch and retries. Removing subscriptions alone does not stop already scheduled delivery tasks.

2. **P2 — The pool’s idle eviction is inactive, and retained connections have no limit.**  
   [peer-client.rs:33](/Users/zainzafar/projects/fun/zenro/crates/server/src/peer/peer-client.rs:33)

   **Failure:** Concurrent requests open multiple HTTP/1 connections. After completion, `.pool_idle_timeout(30s)` does not schedule cleanup because the client never installs a pool timer. The pinned `hyper-util 0.1.21` defaults that timer to `None` and the idle limit to `usize::MAX`. Connections can remain after the supposed expiry, including for removed peers. Normal traffic can keep reusing the newest connection while leaving older entries untouched.

   **Fix:** Install `.pool_timer(TokioTimer::new())` and configure a finite `.pool_max_idle_per_host(...)`. Verify that a completed burst releases connections after an otherwise quiet idle interval.

3. **P2 — Finite calls lose their timeout when response headers arrive.**  
   [peer-client.rs:46](/Users/zainzafar/projects/fun/zenro/crates/server/src/peer/peer-client.rs:46), [peer-route.rs:28](/Users/zainzafar/projects/fun/zenro/crates/server/src/peer/peer-route.rs:28), [peer-proxy.rs:114](/Users/zainzafar/projects/fun/zenro/crates/server/src/peer/peer-proxy.rs:114)

   **Failure:** A peer sends successful JSON/blob response headers and then stalls. The timeout around `client.request()` has already ended; the response body has no deadline. Consequently, the advertised 90-second or nine-minute `Forward::Call` budget does not bound the call, and its active connection can remain indefinitely while the downstream client stays connected. The bundled browser’s separate timeout reduces its exposure, but the hub itself supplies no bound.

   **Fix:** Preserve the `Forward` variant through body handling and enforce the remaining call deadline, or an explicit read-idle deadline. Keep SSE separate from finite calls. After headers have been sent, expiration must terminate the body and preserve the client’s “outcome unknown” handling.

4. **P2 — Request handling and revocation repeatedly perform complete synchronous credential-file reads.**  
   [peer-proxy.rs:51](/Users/zainzafar/projects/fun/zenro/crates/server/src/peer/peer-proxy.rs:51), [peer-store.rs:41](/Users/zainzafar/projects/fun/zenro/crates/server/src/peer/peer-store.rs:41), [access-auth.rs:86](/Users/zainzafar/projects/fun/zenro/crates/server/src/access/access-auth.rs:86), [revoke-cut.rs:25](/Users/zainzafar/projects/fun/zenro/crates/server/src/access/revoke-cut.rs:25), [private-file.rs:29](/Users/zainzafar/projects/fun/zenro/crates/server/src/access/private-file.rs:29)

   **Failure:** Every proxied request reloads and deserializes all of `peers.json`. Every device-authenticated request independently reloads all of `devices.json`; every device SSE additionally repeats that work every five seconds. Multiple tabs and peer streams multiply these allocations, filesystem operations and parsing even when nothing changes. All this synchronous work runs directly on Tokio workers, competing with forwarding and heartbeats.

   **Fix:** Maintain shared, indexed snapshots of peer and device state. Detect CLI updates through their atomic file replacements, perform blocking reloads away from async workers, and distribute revocation changes through shared state such as Tokio watch channels. Preserve fail-closed behavior when authorization state cannot be refreshed.

5. **P2 — Discovery waits for fresh health probes, then discards their results.**  
   [peer-status.rs:22](/Users/zainzafar/projects/fun/zenro/crates/server/src/peer/peer-status.rs:22), [use-hub-peers.ts:16](/Users/zainzafar/projects/fun/zenro/apps/web/src/environments/use-hub-peers.ts:16), [use-hub-peers.ts:33](/Users/zainzafar/projects/fun/zenro/apps/web/src/environments/use-hub-peers.ts:33)

   **Failure:** Every browser polls `/v1/peers` every minute. Each request launches probes for every peer, without shared results or a concurrency bound, and waits for all probes before returning any inventory. One slow peer can delay discovery by roughly six seconds across the separate header/body budgets. The hook then retains only peer IDs, throwing away status and environment identity; sessions perform their own environment requests afterward.

   **Fix:** Return inventory independently of health completion. Either derive health from existing sessions or share and coalesce bounded probes whose results the UI actually consumes.

6. **P2 — Removed peers retain browser resources.**  
   [use-hub-peers.ts:35](/Users/zainzafar/projects/fun/zenro/apps/web/src/environments/use-hub-peers.ts:35), [environment-spec.ts:43](/Users/zainzafar/projects/fun/zenro/apps/web/src/environments/environment-spec.ts:43), [snapshot-idb.ts:93](/Users/zainzafar/projects/fun/zenro/apps/web/src/sync/snapshot-idb.ts:93)

   **Failure:** The peer cache only inserts entries. A long-lived tab that observes peer additions/removals retains every historical `EnvironmentSpec`, including its snapshot-cache closures and IndexedDB connection. Session disposal does not close those connections. An adjacent existing problem compounds this: [use-environment-sessions.ts:33](/Users/zainzafar/projects/fun/zenro/apps/web/src/environments/use-environment-sessions.ts:33) disposes removed sessions without removing them from `started`, retaining their session graphs.

   **Fix:** Prune absent peer IDs, delete disposed sessions from `started`, and give IndexedDB connections an explicit shared lifetime or close/release operation.

7. **P2 — A valid domain rejection is incorrectly reported as a broken hub token.**  
   [peer-proxy.rs:69](/Users/zainzafar/projects/fun/zenro/crates/server/src/peer/peer-proxy.rs:69), [project-update.rs:78](/Users/zainzafar/projects/fun/zenro/crates/server/src/project/project-update.rs:78), [reply.rs:55](/Users/zainzafar/projects/fun/zenro/crates/contract/src/reply.rs:55)

   **Failure:** With valid credentials, update an existing peer project with a reference outside its home directory—for example `/etc`. The peer correctly returns `403 path_outside_home`. The hub converts every 403 into `502 peer_rejected`, discards the actual error and tells the user to mint another token. Replacing credentials cannot resolve the rejected path.

   **Fix:** Translate authentication 401 responses into `peer_rejected` and preserve domain 403 responses. If authentication-related 403 responses must also be supported, distinguish them by a bounded contract error body.

The useful T3/Zeron comparisons are specific:

- **T3 publishes inventory before health checks finish and retains health/error results.** See [discovery.ts:188](/Users/zainzafar/explore/t3code/packages/client-runtime/src/relay/discovery.ts:188) and [discovery.ts:264](/Users/zainzafar/explore/t3code/packages/client-runtime/src/relay/discovery.ts:264). That directly informs finding 5. T3 also uses unbounded status fan-out, so it is not evidence for a concurrency limit.
- **Zeron explicitly owns cancellation and bounds stream queues.** [device-room.ts:309](/Users/zainzafar/explore/comet/edge/src/device-room.ts:309) forwards client closure; [client.rs:63](/Users/zainzafar/explore/comet/crates/rpc/src/client.rs:63) cancels subscriptions on drop; [client.rs:11](/Users/zainzafar/explore/comet/crates/rpc/src/client.rs:11) bounds queues to 256 messages. Its [connection path](/Users/zainzafar/explore/comet/crates/rpc/src/device_room.rs:918) also shares connections and suppresses repeated dead-peer dialing.
- **Their reachability architecture differs.** T3 uses a [managed tunnel](/Users/zainzafar/explore/t3code/apps/server/src/cloud/ManagedEndpointRuntime.ts:603); Zeron multiplexes clients through [one host socket](/Users/zainzafar/explore/comet/edge/src/device-room.ts:163). Zenro requires direct hub-to-peer tailnet reachability. Outbound relay access would be an additional capability.

I found **no demonstrated orphaned SSE or revoke-polling task leak**. The proxy forwards `Incoming` directly, preserves `Last-Event-ID`, and introduces no detached body pump. Dropping the body follows Hyper’s cancellation/close path; the revoke future belongs to that body. Large bodies are streamed rather than collected by this proxy. No token logging leak or allow-list escape was established. The pairing `claims` map also does not grow indefinitely in the current flow: the page captures one pairing code.

**Verification:** All **17 focused web tests passed** across pairing, environment parsing, SSE reconnect and outbox retries. An in-memory probe using the real hook/spec code with mocked React/storage ports retained **101 specs with zero visible peers**, making 101 snapshot-port-open calls. This was not a browser connection measurement. Rust integration tests, socket/RSS measurements, slow-consumer tests, real IndexedDB behavior and live push delivery were not run.

**Confidence: 95%** in the findings, based on the pinned source, dependency implementation and focused checks; runtime resource measurements remain unverified.

🟢 Read-only review complete; deployment verdict: NO-GO.

