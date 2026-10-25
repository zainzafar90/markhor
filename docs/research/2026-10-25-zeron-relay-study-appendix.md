# Appendix: Zeron relay study, evidence

Companion to [the study](2026-10-25-zeron-relay-study.md). Zeron paths are relative to `~/explore/comet` @4443e6b.

## A. Limits and timers (code)

| What | Value | Where |
|---|---|---|
| Chat row cap / client push cap | 1 MiB / 1 MiB − 4 KiB | `edge/src/chat-log.ts:18`, `crates/sync/src/chat_client.rs:61` |
| Per-device push quota (in memory, resets on hibernation) | 300 pushes or 8 MiB per 60 s | `edge/src/chat-room.ts:50-54` |
| Checkpoint upload cap | 32 MiB | `chat-room.ts:47` |
| HTTPS rows pull body (truncates, no `rowsDone`) | 4 MiB | `chat-room.ts:216-238` |
| Host checkpoint trigger | rows > 200 or > 512 KB | `crates/engine/src/doc_host.rs:3057-3062` |
| Chat client: connect / hello / backfill / checkpoint fetch | 20 s / 15 s / 120 s / 300 s | `chat_client.rs:27-50` |
| Chat client backoff | 250 ms to 16 s, reset after 30 s stable | `chat_client.rs:33-40` |
| Quiet-room probe | 900 s | `chat_client.rs:45` |
| Host stream commit cadence | 120 ms | `crates/doc/src/constants.rs:15` |
| Command TTL (sender's clock) | 24 h | `constants.rs:27` |
| Wake receipt retry | 1 s doubling to 60 s, 1440 attempts | `edge/src/chat-wakes.ts:22-46` |
| Nudge queue | page 64, cap 4096, re-send alarm 5 s | `edge/src/device-nudges.ts:2-3`, `device-room.ts:253` |
| Host liveness in DeviceRoom | 75 s since last auto-pong | `device-room.ts:78` |
| Device-room client: ping / silence lease | 10 s / 25 s | `crates/rpc/src/device_room.rs:56,66` |
| Registry: ops per batch / op size / frame | 500 / 16 KiB / 1 MB | `registry-room.ts:45-47`, `registry-core.ts:60` |
| Registry tombstones kept | 30 days, then `gcFloor` forces a full resync | `registry-room.ts:40-42,744-759` |
| Tool output kept in synced doc | 160 chars | `crates/doc/src/parts.rs:18` |
| R2 tool blob | 1 MiB | `edge/src/index.ts:95,392` |
| Preview signaling | 1 MiB msgs, 120 msgs/10 s, 16 devices | `edge/src/preview-room.ts:5,67,96-99` |
| WebRTC mux | 8 KiB chunks, 64 KiB window per stream, 64 streams | `crates/preview/src/mux.rs:20-22` |
| Terminal relay replay buffer | 256 KiB | `crates/term-link/src/remote.rs:132` |
| Sync connection caps (PR #550) | 28 clients per profile, 32 sockets per process | PR #550 body |

The WebRTC rows (preview, mux, terminal) come from a delegated read. I checked `peer.rs:88-94`,
`terminals/link.rs:46-49` and `device_room.rs:233` myself; the other numbers I did not re-open.

## B. Quirk evidence

| Quirk | Code / doc | Seen in the field |
|---|---|---|
| Server-side Loro replay wedged DOs; fixed by renaming rooms | `index.ts:172-176` (`s2/`), `:223-230` (`ws4` after "causally-broken update rows"), `:344` (`d2/`); `docs/chat2-sync.md:7-21` | August 2026 incidents named in comments |
| Client checkpoint deletes covered rows; the server checks only floor and head | `chat-log.ts:119-149`; the empty-frontier guard was added after "Add Tweets" (`chat-room.ts:136-143`) | 2026-08-18 incident (comment) |
| Registry "HLC" never merges remote clocks | `HlcClock::next`, `crates/doc/src/registry.rs:70-89`; merge is a plain string compare (`registry-core.ts:22`) | PR #758, open |
| Command expiry uses the sender's `issued_at` | `commands.rs:100-104,145` | none found |
| `is_host` true when the row is missing or unreadable | `crates/engine/src/workspace_host.rs:822-831` | none found (inferred) |
| Processed ledger is per device; `SetChatHost` does not carry it | `store.rs:557-566`; `set_chat_host` at `workspace_host.rs:1336-1346` | none (no UI caller) |
| Mark-before-execute left dead "Sending…" commands | sweep in `drain_command_kind`, `doc_host.rs` | PR #172 |
| Cursor advanced past rows it had not applied | — | PR #211 (HTTPS push-before-pull), PR #259 (parked rows) |
| Cold host never told to open the room; phone suspend stranded the first turn | wake receipt committed with the row: `chat-room.ts:551-567` | PR #777 |
| One doc-lock panic stops chat sync until restart | — | issue #905, open |
| The DeviceRoom picked the oldest dead host socket | fixed by `pickLiveHost`, `device-room.ts:62-78,352-363` | comment |
| ChatRoom wake goes straight to the DeviceRoom and skips `autoWakeCloudDevice` | `deliverWake`, `chat-room.ts:602-613` vs `index.ts:363-367` | none (inferred: a sleeping Cloud machine may only wake from the client's own nudge) |
| Registry backup can be overwritten after reset | `registry-room.ts:433-434` clears `backupSeq`; `:763-771` | none (inferred) |
| Tokens in URLs | `auth.ts:44-49`, `device_room.rs:233` | — |
| No TURN; Google STUN hard-coded; previews have no fallback | `crates/preview/src/peer.rs:88-94`; `docs/preview-networking.md` | issue #343 (asks for relay previews) |
| Device relay has no size or rate limit | `device-room.ts:265-307`; relies on the 1 MiB platform cap (`relay.rs:22`) | none found |
| Every owner device can drive every terminal | `peer_allowed`, `terminals/link.rs:46-49` | — |
| Plaintext content at Cloudflare and in R2 backups | `chat-room.ts:655-690`; `docs/PARITY.md:101` | issue #234, PR #252 (open) |
| Cost: 5 rows written per push, 94% of rows, $10–12 a day | `recordPush` meta rewrite, `chat-room.ts:533-549` | PR #746, PR #798 (open) |
| Stale docs | `ARCHITECTURE.md:32,293` say WebRTC is gone; `device-room.ts:74` says a 15 s ping, the code uses 10 s | — |

## C. GitHub issues and PRs (zeronsh/comet, read 2026-10-25)

The repo has 186 issues (about 150 open, no labels) and about 840 PRs. Sync failures are mostly documented in
PR bodies, not issues.

| # | Kind, state | What |
|---|---|---|
| 905 | issue, open | A Loro panic poisons the chat doc lock. The body and stream stop syncing until restart, while the registry keeps working |
| 234 | issue, open | Session docs are unencrypted in the DO and the R2 backup; asks for E2EE |
| 480, 862 | issues, open | Cannot remove or forget old devices (PRs #554 and #887 open) |
| 657 | issue, open | Model changes made on the phone do not apply to a session started on the Mac (PR #664 open) |
| 406 | issue, closed | Enter on an empty composer sent an interrupt, which cancelled the prompt (fixed in #412) |
| 343, 342 | issues, open | Previews only over WebRTC; no iOS preview |
| 730 | issue, open | "Disable local execution", so the desktop is only a UI (PR #761 open) |
| 3, 7 | issues | WorkOS sign-in "user not found" during the alpha |
| 34, 36 | PRs, merged | chat2 dumb-relay ChatRoom and migration |
| 18 | PR, merged | Loro workspace doc replaced by the row registry |
| 168, 170, 159 | PRs, merged | Delivery on bad networks, an HTTPS fallback, relay deadlines |
| 172, 211, 259, 777, 550 | PRs, merged | Stuck and lost sends (see B) |
| 975, 1007 | PRs, merged | Terminals over direct WebRTC (desktop, then iOS) |
| 704, 670 | PRs, open | Move a live chat to another device; device file transfer |
| 746, 798 | PRs, open | Cut DO row writes for cost |
| 317 | PR, merged | Self-host the edge with `AUTH_MODE=none`. The current code knows only `dev` (`auth.ts:60`), and I found no self-host doc |

## D. Corrections to `2026-10-25-feature-gaps-zeron-t3.md`

- "A durable nudge with retries wakes the host later": only a host whose engine is already connected gets it. A
  sleeping Mac is not woken. Only Cloud machines start (`index.ts:360-367`).
- "`SetChatHost` … only tests use it": it is a live RPC `MutateParams::SetChatHost` (`rpc.rs:683,1777`) that any
  device can call. No UI calls it.
- "Self-hosting … not a promised compatibility surface": I found no such text in this checkout.
- The rest of its machine-sync section matches the code: one registry list, commands as doc entries, the
  device-room relay for files and terminals, previews without a fallback, no pairing beyond WorkOS.

## E. Least certain

- The relay and Cloud wake paths inferred in B (`autoWake` bypass, double host, registry backup). I read them
  from code and did not test them.
- Whether every 120 ms stream commit becomes its own chat row, or whether pushes are coalesced further. This
  affects the cost estimate.
- Whether large file reads (up to an 8 MiB preview) are chunked under the 1 MiB relay cap. I did not trace it.
