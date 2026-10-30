# Zeron's cross-machine system, and a lite version for Markhor

> **Verified by Codex (gpt-6.1-sol max), 2026-10-25:** read `2026-10-25-zeron-relay-study-verify-codex.md` first. It marks every claim confirmed, wrong (with the correct fact) or unverifiable, and lists design corrections. Where they differ, the verify doc wins.

2026-10-25. Read-only study of Zeron (`~/explore/comet` @4443e6b; paths below are relative to it) and its GitHub
repo `zeronsh/comet` (issues and PRs read, nothing posted). Every Zeron claim cites code as `file:line` or
`function` + file. "Doc" means a comment or markdown file, which is often stale. Limits, quirk evidence and the
issue table are in [the appendix](2026-10-25-zeron-relay-study-appendix.md).

## 1. Architecture

**What runs where**

| Piece | Runs on | Holds |
|---|---|---|
| Engine (`zeron` daemon, Rust) | each Mac / Linux box | agents, repos, terminals, the local SQLite `docs.sqlite3`: Loro snapshots, outbox, processed-command ledger (`crates/sync/src/store.rs:36-74`) |
| Desktop UI (gpui) | Mac | nothing durable; talks RPC to its local engine, which forwards to other devices (`crates/engine/src/rpc.rs:2420-2427`) |
| iOS / Android | phone | client only: Swift/Kotlin over `zeron-client` through UniFFI (`crates/mobile/src/client_ffi/mod.rs:1-12`); `crates/mobile/Cargo.toml` has no engine dependency |
| Edge Worker | Cloudflare | JWT check, then forwards to Durable Objects (`edge/src/index.ts:140-369`) |
| `ChatRoom` DO, one per chat | Cloudflare | append-only log of opaque Loro update rows + one client-built checkpoint (`edge/src/chat-log.ts:1-10,31-36`) |
| `RegistryRoom` DO, one per user | Cloudflare | current-state rows: devices, spaces, chats, sessions, preferences, pins (`crates/doc/src/registry.rs:37-45`, `edge/src/registry-room.ts:1-25`) |
| `DeviceRoom` DO, one per device | Cloudflare | a byte pipe for RPC/terminal frames + a durable "nudge" queue (`edge/src/device-room.ts:1-16`, `device-nudges.ts`) |
| `PreviewRoom` DO | Cloudflare | WebRTC signaling only (`edge/src/preview-room.ts`) |
| R2 | Cloudflare | nightly JSON backups of chat and registry rooms (`chat-room.ts:655-690`, `registry-room.ts:761-771`), tool-output blobs (`index.ts:376-413`) |
| CloudAccount DO + Workflows + vault | Cloudflare + Boat sandboxes | hosted machines, billing, encrypted provider credentials (`edge/src/cloud/cloud-account.ts:1-30`, `edge/vault/README.md`) |

**How a chat reaches another device.** Each chat is a Loro CRDT document. Every device keeps a full local copy.
The edge never parses it: `ChatRoom` stores pushed bytes as numbered rows and relays them to live sockets
(`chat-room.ts:1-18`, `handlePush` 441-490). A device joins with `hello`, gets `{headSeq, seqFloor, frontier}`,
then loads the checkpoint over HTTP if its doc lacks that frontier, then asks for rows after its cursor
(`chat-frames.ts:18-50`, `handleHello` 400-425). The host posts a new checkpoint when rows pass 512 KB or 200
(`crates/engine/src/doc_host.rs:3057-3062`); the room then deletes the covered rows (`chat-log.ts:128-149`).
There is an HTTPS twin for networks that strip WebSockets (`chat-room.ts:188-294`). Synced docs are "thin": tool
output is cut to 160 characters (`crates/doc/src/parts.rs:18`); full text stays on the host.

The sidebar list is a separate per-user registry: rows of fields, each field with a clock; a write wins if its
clock string is larger (`edge/src/registry-core.ts:103-164`). Each socket gets merged rows broadcast after every
push (`registry-room.ts:611-625`).

**Consistency and conflicts.** Chat docs: CRDT merge, kept simple by single-writer rules: each device only appends
its own command entries; only the host writes outcomes and the agent's output (`crates/doc/src/commands.rs:1-9`).
Registry: per-field last-write-wins. The clock is `{ms}-{counter}-{device}` (`registry-core.ts:13-19`), and the
Rust clock only moves forward from the local wall clock; it never reads other devices' clocks
(`HlcClock::next`, `crates/doc/src/registry.rs:70-89`). So it is not a true hybrid logical clock. A device whose clock
runs behind loses its writes. PR #758 ("hardens device clocks") is still open.

**Offline.** The engine works with sync off: commands commit to the local doc and push when a room connects
(`doc_host.rs:5-9`). The outbox is a durable table (`store.rs` migration v3, `chat_outbox`). Suspend and network
return are detected by comparing wall and monotonic clocks every second (`crates/sync/src/wake.rs:1-28`). With the
cloud down, nothing crosses machines: there is no LAN or direct path for chats (search for mdns/bonjour: none).

## 2. Command plane (send, steer, stop, answer from device B to host A)

- **A command is a doc entry, not an RPC.** Kinds are `Run`, `Steer`, `Interrupt`, `RespondInput`
  (`commands.rs:18-24`). The phone writes one with `queue_command` (`crates/client/src/session/mod.rs:1076-1200`)
  and it syncs as a chat row.
- **The host drains** on every doc change (`drain_command_kind`, `doc_host.rs:5178`). The rules (`evaluate_command`,
  `commands.rs:138-173`): skip if in the processed ledger; expire after 24 h measured from the *sender's*
  `issued_at` (`constants.rs:27`, `commands.rs:100-104`); a newer interrupt supersedes an older one; an interrupt for
  a finished turn is moot; steers never coalesce.
- **Exactly once, per host.** The host writes the id to its *local* ledger before it runs the command
  (`DocsStore::mark_processed`, `store.rs:557-566`). A crash between the claim and the outcome left a command
  "Sending…" forever (PR #172), so a sweep now rejects such entries (`drain_command_kind`, `doc_host.rs`).
- **Ordering:** doc order, but controls (interrupt, answers) skip the prompt lock (`drain_command_kind`).
- **Retries and idempotency:** a row has a client `batchId`; `UNIQUE` dedupes replays (`chat-log.ts:61-89`).
  Registry pushes are safe to replay because clocks must be strictly newer (`registry-core.ts:112`).
- **Three delivery roads.** (1) chat rows; (2) a wake: the `ChatRoom` stores a wake receipt in the same
  transaction as the row and forwards it to the host's `DeviceRoom`, with retries for about a day
  (`acceptRow`/`deliverWake`, `chat-room.ts:551-633`; `chat-wakes.ts:22-23`); clients also POST
  `/device/:id/nudge` (`crates/client/src/live/urls.rs:112`); (3) the desktop engine, if rows are not acked
  after a grace period, sends the command over the device-room RPC (`RelayCommand`); the host claims the id so the
  later row is a no-op (`spawn_command_delivery`, `ingest_relayed_command`, `doc_host.rs:4537-4870`). The phone has
  no road 3.
- **When A is offline:** the rows wait in the room; nudges wait in the DeviceRoom queue (cap 4096) and replay when
  the host's socket joins (`device-nudges.ts:2-28`, `device-room.ts:219-254`). **Nothing wakes a sleeping Mac.**
  Only Cloud machines are started, by a nudge (`index.ts:360-367`, `autoWakeCloudDevice` in `cloud/routes.ts:399-416`).
  The gap doc's "a durable nudge wakes the host" is wrong for real Macs.

## 3. Files, diffs, terminals, previews on another machine

| Feature | Transport | Fallback |
|---|---|---|
| Files, diffs, worktrees, logins | device-room relay RPC with `targetDeviceId` (`forwardable`, `rpc.rs:2023`) | none needed: it is the relay |
| Terminals | WebRTC DataChannel when a direct link exists, else device-room relay; switches mid-session (`crates/term-link/src/remote.rs:1-22`) | relay, retries direct every 15 s to 300 s |
| Web previews | WebRTC DataChannel only, through a local proxy on port 7331 (`crates/preview/src/service.rs`, `proxy.rs`) | none: fails with "Could not connect directly" (`peer.rs:353`) |
| Attachments | relay RPC chunks of 510,000 bytes (`crates/client/src/live/relay.rs:21-26`) | n/a |

STUN is hard-coded to Google and there is no TURN (`crates/preview/src/peer.rs:88-94`). So previews fail behind
symmetric NAT or CGNAT. The device-room relay sets no size or rate limit of its own (`device-room.ts:265-307`) and
depends on Cloudflare's 1 MiB WebSocket cap (`relay.rs:22`, comment). Stale docs: `ARCHITECTURE.md:32` and `:293`
say WebRTC is gone, but it is live.

## 4. Identity and trust

- **Sign-in:** WorkOS AuthKit. The edge checks the JWT against WorkOS JWKS (`edge/src/auth.ts:51-88`). The API key
  stays in the Worker (`edge/src/workos.ts:1-10`). The refresh token sits in `session.json`, mode 0600
  (`crates/engine/src/auth.rs:1512-1518`).
- **Device "registration" for sync does not exist.** A device id is a random local file (`load_or_create_device_id`,
  `crates/engine/src/lib.rs:1592-1601`), sent as a query string and trusted as given (`forward.ts:47-54`). The
  `DeviceRoom` is claimed by the first host socket; after that, any socket with the same user id may connect
  (`device-room.ts:151-160`). Chat rooms are claimed by the first user to dial them (`chat-room.ts:108-113`).
- **What one device may do to another:** everything. Any of the user's sessions can call every forwardable RPC and
  attach to any of the host's terminals. Over the direct link only Cloud devices are refused
  (`peer_allowed`, `crates/engine/src/terminals/link.rs:46-49`). Devices cannot be removed: issues #480 and #862 are
  open.
- **Only the vault has real device keys:** Ed25519 per device, with grant replay fences, used only for provider
  credentials (`edge/vault/src/devices.ts:1-22`).
- **What the cloud sees:** everything. Chat rows are plaintext Loro bytes in DO SQLite, copied nightly to R2 as JSON
  (`chat-room.ts:655-690`). `docs/PARITY.md:101` says E2EE is "not designed". Issue #234 asks for it, and PR #252 is
  open. Tokens also travel in the URL (`?token=`): `auth.ts:44-49`, `crates/rpc/src/device_room.rs:233`.
- **If Cloudflare is down:** each machine still works alone. Remote control, the shared list, previews (signaling)
  and Cloud all stop.

## 5. Placement and moving

- **New session:** the host is the project's device. A "space" is one device plus one folder
  (`SessionTarget`, `crates/client/src/client.rs:40-48`; `create_chat_hosted`,
  `crates/engine/src/workspace_host.rs:1050-1061`). A projectless chat names a device. Cloud is a checkout choice
  at creation only (`cloud_chat_host`, `rpc.rs:3253`).
- **`SetChatHost`** is a real RPC any device can call (`rpc.rs:683,1777-1782`). It only rewrites the row's
  `deviceId` (`set_chat_host`, `workspace_host.rs:1336-1346`). It moves no checkout, no agent session and no
  processed ledger. The ledger is per-host, so a new host does not know the old host's claims. No UI calls it (grep
  of `crates/ui`, `crates/client`, `crates/mobile`, `apps`). Its comment says "a future device migration flow". The
  gap doc's "only tests use it" understates it. Real moving is PR #704, which is open and stacked on #670.
- **`is_host` fails open:** with no row, or on a read error, every engine thinks it is the host
  (`workspace_host.rs:822-831`). Together with per-host ledgers, two machines could each run one command. I
  inferred this from the code; I did not see it reported.

## 6. Quirks and bugs (details and citations in the appendix)

1. **Cost.** PR #746: the DO bill is "$10–12 a day". Pushes write 5 SQL rows each, 94% of rows written. In code,
   each push also rewrites a `pushOutcomes` JSON meta row (`recordPush`, `chat-room.ts:533-549`).
2. **The CRDT-on-server failures forced restarts under new room names.** `s2/` and `d2/` came from an identity
   break; `ws3`→`ws4` came after a room was "causally-broken" (`index.ts:172-176,223-230,344`). This led to the
   chat2 "dumb relay" rewrite (`docs/chat2-sync.md:7-21`).
3. **Lost and stuck sends:** cursor jumps over unapplied rows (PR #211), rows parked on missing history (PR #259),
   the mark-then-crash gap (PR #172), cold hosts never told to open a room (PR #777), and repeated "Sync queued"
   under connection caps (PR #550: 28 sync clients per profile, 32 sockets per process).
4. **A Loro panic poisons a doc lock until restart.** The outbox then drains through the per-device quota of 300
   pushes per minute (issue #905, open; quota at `chat-room.ts:50-54`).
5. **A client checkpoint deletes rows on trust** (`chat-log.ts:119-149`). One bad checkpoint already hid rows: the
   "Add Tweets" incident (`chat-room.ts:136-143`).
6. **The registry backup can be overwritten by a hollow copy after `/reset`.** `/reset` deletes `backupSeq`
   (`registry-room.ts:433-434`), so the next alarm's `seq > 0` test passes (`:763-771`), which contradicts its own
   comment. I inferred this; there is no test.
7. **Wall-clock dependence:** LWW writes from a skewed device lose, and the 24 h command TTL uses the sender's clock.
8. **Comment drift:** `device-room.ts:74` says hosts ping every 15 s; the code pings every 10 s
   (`crates/rpc/src/device_room.rs:56`).

## 7. A lite design for Markhor

**Markhor today:** each server has its own token (`crates/server/src/access/access-token.rs`). Each server has a
gapless SQLite journal and SSE that resumes by `Last-Event-ID`, with `resync_required` on a generation change
(`http/event-stream.rs`). `command_id` receipts make sends idempotent (`command/command-submit.rs:86-101`), and
`expected_environment_id` stops a misrouted command. The browser keeps one session per paired server (`apps/web/src/
environments/*`), a localStorage outbox per environment, and last-known snapshots. Nothing connects one server to
another.

**Design: the VPS is a hub that forwards requests to its peers. No cloud, no CRDT, no new sync model.**

- **(a) One list everywhere:** the VPS stores its peers (Mac url + a token the Mac minted for it, file mode 0600)
  and serves `GET /v1/peers`. The browser pairs once with the VPS. Then, for each peer, it builds an environment
  spec with `baseUrl = /v1/peers/{id}` on the same origin. The existing per-env sessions, query keys, SSE replay
  and offline snapshot cache work unchanged, keyed by the peer's own `environment_id`.
- **(b) Drive any machine from any device:** `/v1/peers/{id}/v1/*` is a streaming reverse proxy over Tailscale.
  It swaps the browser's Authorization for the peer token and forwards GET/POST, the body and `Last-Event-ID`.
  It does not buffer SSE, and it closes the client's stream when the upstream stream closes. Rules: connect
  timeout 5 s, POST timeout 30 s, no total timeout on SSE, and `503 peer_unreachable` when the Mac sleeps.
  A timeout is an unknown outcome. The browser outbox retries with the same `command_id`, which the Mac already
  dedupes. Ordering stays the Mac's journal order. The phone then needs only the VPS (HTTPS via `tailscale serve`),
  which also removes the mixed-content and CORS issues.
- **(c) Move a chat (optional, later):** "continue on another machine". Push the branch, create a new conversation
  on the target with the transcript imported and a handoff prompt, then archive the source with a link. The
  agent's own session files stay behind. That is honest, unlike Zeron's `SetChatHost`.
- **Offline Mac:** the sidebar shows last-known chats as offline. Sends wait in the browser outbox. Lite does not
  queue on the hub and does not wake the Mac. Zeron cannot wake a Mac either.
- **Avoids:** server-side CRDTs and wedges, per-chat sockets and caps, wall-clock LWW and TTLs, three delivery
  roads, per-host ledgers, plaintext content at a third party, tokens in URLs, a hosted bill, and STUN-only WebRTC.
  Tailscale already gives a direct path with a relay fallback.
- **Drop as bloat:** Loro docs, the registry, presence, checkpoints, wake receipts, the device-room byte pipe,
  WebRTC/mux, APNs push, R2 sidecars, WorkOS, Cloud sandboxes, billing and the vault.

| Step | Effort |
|---|---|
| Hub peer store + `GET /v1/peers` + `markhor peer add` CLI | S |
| Streaming proxy route with header swap, timeouts and tests (SSE resume, 503, replayed `command_id`) | M |
| Web: environment specs from the hub's peer list | S |
| Per-device tokens with revoke (the hub token becomes a master key) | M |
| Optional durable forward queue on the hub | M |
| Continue a chat on another machine | L |

**Auth decisions Zain must sign off** (roadmap: pairing changes are auth changes):
1. The VPS stores a Mac-minted peer token. A VPS compromise then reaches the Mac.
2. One hub token opens every machine: pair once, get everything.
3. Add per-device tokens with revoke before or together with the hub.
4. Proxy scope: all `/v1` routes, or deny some (for example `/browse`, `/projects/clone`) through the hub.
5. A Tailscale ACL so the Mac's port accepts only the VPS (and optionally the phone).
