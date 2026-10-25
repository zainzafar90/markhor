**NO-GO on treating the study as fully verified or implementing the lite design unchanged.** The hub approach is viable, but the documents contain factual errors and overstate what Zenro’s existing client can reuse.

Verified against Zeron `4443e6b589d7f53fc68c064fcd459f184372c9d7` and Zenro `4845d2b77075cb790ee48f9910817ab974c514c8`. Both checkouts were preserved. GitHub reads used read-only `gh` where it worked, then the read-only connector after connectivity failures. `zeronsh/comet` redirects to `zeronsh/zeron`.

Below, **S** means a line in the [study](/Users/zainzafar/projects/fun/zenro/docs/research/2026-10-25-zeron-relay-study.md); **A** means a line in the [appendix](/Users/zainzafar/projects/fun/zenro/docs/research/2026-10-25-zeron-relay-study-appendix.md). **C/** paths are under `/Users/zainzafar/explore/comet`; **Z/** paths are under `/Users/zainzafar/projects/fun/zenro`. Repeated claims are consolidated.

**CONFIRMED** means the evidence supports the stated scope. Historical incidents and billing figures are confirmed *as source reports*, not independently observed production events.

| Location | Claim | Verdict | Evidence and correction |
|---|---|---|---|
| S3; A3 | Subject checkout is `4443e6b`. | CONFIRMED | Read-only `git rev-parse HEAD` returned the full SHA above; checkout was clean. |
| S14 | Rust engine owns agents, repositories, terminals and local document persistence. | CONFIRMED | `C/crates/engine/src/lib.rs:239–248`; local store schema at `C/crates/sync/src/store.rs:36–74,99–117`. |
| S14 | `docs.sqlite3` contains snapshots, publication outbox and processed-command ledger. | CONFIRMED | `C/crates/sync/src/store.rs:36–74`; engine store initialization at `C/crates/engine/src/lib.rs:239–248`. |
| S15 | Desktop UI holds “nothing durable.” | WRONG | It persists `ui-settings.json` and other preferences. See `C/crates/ui/src/settings.rs:74,489–635,2197–2232` and `C/crates/ui/src/state.rs:919–921`. Correct: authoritative chat persistence belongs to the engine. |
| S15 | Desktop UI uses RPC through its engine, which forwards device-addressed calls. | CONFIRMED | `C/crates/engine/src/rpc.rs:2420–2472`. |
| S16 | Swift/Kotlin mobile clients use `zeron-client` through UniFFI, without an engine dependency. | CONFIRMED | `C/crates/mobile/src/client_ffi/mod.rs:1–12`; `C/crates/mobile/Cargo.toml:23–43`. |
| S17 | Worker authenticates protected traffic before forwarding to Durable Objects. | CONFIRMED | `C/edge/src/index.ts:140–149`. This is not every route: health, installation, pre-login, operator and runner-enrollment routes have separate handling at `:108–138`. |
| S18 | ChatRoom stores opaque, numbered update rows and one client-built checkpoint. | CONFIRMED | `C/edge/src/chat-log.ts:6–9,31–36,65–89,128–149`. “Append-only” describes admission; checkpointing deletes covered rows. |
| S19 | RegistryRoom is one object per user. | WRONG | Its namespace is per **organization and user**: `reg1/{orgId}/{userId}`. `C/edge/src/registry-room.ts:1–4`; `C/edge/src/env.ts:9–11`. |
| S19 | Registry stores current devices, spaces, chats, sessions, preferences and pins. | CONFIRMED | `C/crates/doc/src/registry.rs:36–47`; `C/edge/src/registry-room.ts:6–18`. |
| S20 | DeviceRoom is a device-addressed RPC/terminal relay with durable nudges. | CONFIRMED | `C/edge/src/device-room.ts:1–16,85–89,219–263`; `C/edge/src/device-nudges.ts:6–38`. |
| S21 | PreviewRoom holds “signaling only.” | WRONG | It also persists and distributes service-discovery metadata in `preview_catalog`. It does **not** relay preview payload bytes. `C/edge/src/preview-room.ts:54–59,84–89,104–108,144–160`. |
| S22 | R2 contains JSON backups of chat and registry rooms. | CONFIRMED | `C/edge/src/chat-room.ts:655–690`; `C/edge/src/registry-room.ts:740–773`. These are dirty-triggered daily backups, not a guarantee that every room is backed up every calendar night. |
| S22 | R2 provides blob storage for tool-output-related payloads. | CONFIRMED | Endpoint at `C/edge/src/index.ts:371–413`; frozen subagent transcripts upload through `C/crates/engine/src/sessions.rs:4270–4287,4820–4835`. Ordinary full tool-output sidecar uploads are parked at `:4674–4679`. |
| S23 | CloudAccount, Workflows, Boat sandboxes and the vault provide hosted execution, billing and encrypted credentials. | CONFIRMED | `C/edge/src/cloud/cloud-account.ts:1–29`; `C/edge/src/env.ts:37–77`; `C/edge/vault/README.md:1–38`. Boat is the default provider, rather than the only provider abstraction. |
| S25 | Chats use Loro documents. | CONFIRMED | `C/crates/doc/src/schema.rs:4–15`; local publication hooks at `C/crates/engine/src/doc_host.rs:1829–1851`. |
| S25 | Every device keeps a full local copy of every chat. | WRONG | Documents are opened and hydrated on demand; mobile preloads only selected sessions. `C/crates/client/src/client.rs:1234–1280,1723–1738`. Once loaded, a chat uses a local document rather than a server-rendered transcript. |
| S26–27 | ChatRoom does not materialize the CRDT; it stores bytes and relays accepted rows. | CONFIRMED | `C/edge/src/chat-log.ts:6–9,65–89`; `C/edge/src/chat-room.ts:441–490`. Legacy Loro-aware SessionRoom routes still exist; this statement should remain scoped to chat2. |
| S27–29 | `hello` returns head/floor/checkpoint information and frontier bytes. | CONFIRMED | `C/edge/src/chat-room.ts:400–424`; wire definitions at `C/edge/src/chat-frames.ts:18–45`. |
| S28 | Client downloads the checkpoint, **then requests** subsequent rows. | WRONG | It sends `ROWS_REQ` **before** fetching the checkpoint, downloads them in parallel, and buffers rows until checkpoint import. `C/crates/sync/src/chat_client.rs:1127–1175,1202–1233`. |
| S29–30; A13 | Host checkpoint threshold is more than 200 rows or 512 KB. | CONFIRMED | Precisely **512 KiB**: `row_bytes > 512 * 1024 || row_count > 200`. `C/crates/engine/src/doc_host.rs:3057–3062`. |
| S30; S139; A40 | Checkpoint installation deletes covered rows. | CONFIRMED | `C/edge/src/chat-log.ts:128–149`, particularly `DELETE … WHERE seq <= ?` at `:142`. |
| S31 | Chat transport has an HTTPS alternative to WebSockets. | CONFIRMED | GET/POST `/rows` at `C/edge/src/chat-room.ts:188–294`. |
| S32; A25 | Synced tool output has a strict 160-character maximum. | WRONG | Long output takes up to **160 content characters plus `…`**, so it can persist 161 characters. `C/crates/doc/src/parts.rs:33–65`; explicit test at `:1087–1095`. |
| S32 | Ordinary full tool output stays in the host’s run journal. | CONFIRMED | `C/crates/engine/src/sessions.rs:4674–4679`; `C/crates/doc/src/parts.rs:20–30`. |
| S34–35 | Registry resolves fields independently using clock comparisons. | CONFIRMED | `C/edge/src/registry-core.ts:114–163`. |
| S35–36 | Every registry push broadcasts merged rows. | WRONG | Broadcast happens only when `applied > 0`; no-op pushes do not broadcast. `C/edge/src/registry-room.ts:603–625`. Runner recipients also receive filtered rows. |
| S38–39 | Chat commands use writer ownership: issuers append commands; host produces execution outcomes/output. | CONFIRMED | `C/crates/doc/src/commands.rs:3–9`. Qualification: an issuer may cancel its own pending command; these are client conventions, not cryptographic protection against another trusted account device. |
| S40; A41 | Registry clock format is milliseconds, counter and device suffix. | CONFIRMED | Padded format at `C/edge/src/registry-core.ts:13–22`; Rust equivalent at `C/crates/doc/src/registry.rs:54–89`. |
| S41–43; A41 | Rust’s “HLC” advances locally and does not merge observed remote clocks. | CONFIRMED | `C/crates/doc/src/registry.rs:69–90,779–785`. It handles its own clock regression/restart, but lacks remote-clock observation. |
| S42–43; S144 | A behind-clock device can lose later writes. | CONFIRMED | Conflicting writes lose while their generated clock is below the stored field clock: `C/edge/src/registry-core.ts:150–159`. This does not mean every write from that device loses. |
| S45–46 | Local execution can work without cloud sync; publication survives disconnection. | CONFIRMED | Local-only architecture at `C/ARCHITECTURE.md:76–101,119`; durable outbox at `C/crates/sync/src/store.rs:54–63`; enqueue/replay at `C/crates/sync/src/chat_client.rs:650–693`. |
| S47 | Suspend and network recovery are both detected by comparing wall and monotonic clocks. | WRONG | That comparison detects suspend. Network recovery uses successful-dial notifications and OS path signals. `C/crates/sync/src/wake.rs:25–70` versus `:76–115`. |
| S48 | Chat replication has no alternative LAN/direct transport when Edge is unavailable. | CONFIRMED | Chat joins use Edge WS/HTTPS at `C/crates/engine/src/doc_host.rs:2391–2440`; no alternate chat-replication path was found. WebRTC serves other features. |
| S52–54 | Run, Steer, Interrupt and RespondInput are durable document commands; mobile writes them locally. | CONFIRMED | `C/crates/doc/src/commands.rs:17–24`; `C/crates/client/src/session/mod.rs:599–617,1140–1205`. |
| S55 | Host drains commands in response to document changes. | CONFIRMED | `C/crates/engine/src/doc_host.rs:6570–6613`; drain implementation at `:5178–5352`. |
| S56 | Already processed command IDs are skipped. | CONFIRMED | `C/crates/doc/src/commands.rs:138–146`; local ledger read at `C/crates/sync/src/store.rs:540–554`. |
| S56–58; A18; A42 | Commands universally expire at sender time plus 24 hours. | WRONG | **24 hours is the default**. Explicit `expires_at` overrides it. `C/crates/doc/src/commands.rs:77–103,145–146`; normal mobile commands set sender-derived expiry at `C/crates/client/src/session/mod.rs:599–611`. |
| S57–58 | A newer pending interrupt supersedes an older interrupt. | CONFIRMED | `C/crates/doc/src/commands.rs:150–160`; “newer” is based on sender `issued_at`. |
| S58 | An interrupt aimed at a past turn is moot; steers do not coalesce. | CONFIRMED | `C/crates/doc/src/commands.rs:148–170`. Past-turn suppression applies when it is no longer the current turn. |
| S59 | Command execution is “exactly once, per host.” | WRONG | Mark-before-execute can produce **zero executions** if the process crashes after claiming. The sweep rejects the stranded command; it does not prove exactly-once execution. `C/crates/engine/src/doc_host.rs:5213–5245,5313–5348`. There is no cross-host exactly-once guarantee. |
| S59–61; A44–45 | Host records a durable local claim before execution; a sweep rejects abandoned pending claims. | CONFIRMED | Ledger insert at `C/crates/sync/src/store.rs:557–570`; execution/sweep at `C/crates/engine/src/doc_host.rs:5213–5245,5320–5348`. |
| S62 | Commands follow document order, with controls bypassing the prompt lock. | CONFIRMED | `C/crates/engine/src/doc_host.rs:5195–5202,5247–5268`. Qualification: this is not strict global execution order, because controls can overtake blocked prompt work. |
| S63 | `batchId` uniqueness deduplicates row replays. | CONFIRMED | `C/edge/src/chat-log.ts:61–89`. Its database dedupe lasts while that row remains; checkpoint pruning also removes its unique-key record. CRDT re-import and command dedupe remain separate safeguards. |
| S64 | Registry operations can be replayed without replacing equal/newer field clocks. | CONFIRMED | Strict `>` comparisons at `C/edge/src/registry-core.ts:107–112,150–163`. Tombstone GC/full-resync is a separate recovery boundary. |
| S65–68 | Accepted chat rows and their host-wake obligation commit together. | CONFIRMED | `C/edge/src/chat-room.ts:551–567`. Conditional on a valid host hint naming another device. |
| S67–68 | Clients also POST device nudges. | CONFIRMED | URL construction at `C/crates/client/src/live/urls.rs:112`; durable nudge handling at `C/edge/src/device-room.ts:219–231`. |
| S68–71 | Desktop engine has a delayed `RelayCommand` fallback; mobile lacks it. | CONFIRMED | `C/crates/engine/src/doc_host.rs:4536–4608,4863–4934`; mobile has no engine dependency or equivalent relay-command execution path. |
| S72; A20 | Offline-host nudges persist, coalesce and replay on reconnect. | CONFIRMED | `C/edge/src/device-nudges.ts:16–38`; `C/edge/src/device-room.ts:219–263`. An unclaimed DeviceRoom initially returns 404; ChatRoom wake retries can retain that obligation. |
| S73–75; A86–87; S174 | Nothing here wakes a sleeping physical Mac. | CONFIRMED | Nudge delivery requires an engine connection; Cloud startup is a separate provider operation. `C/edge/src/device-room.ts:219–263`; `C/edge/src/cloud/routes.ts:391–416`. No Mac power-wake mechanism was found. |
| S74; A86–87 | A nudge can start an eligible sleeping Cloud machine. | CONFIRMED | Worker nudge path at `C/edge/src/index.ts:360–368`; eligibility and account call at `C/edge/src/cloud/routes.ts:399–416`. Merely viewing/dialing does not start one. |
| A50; A96 | ChatRoom’s internal wake bypasses `autoWakeCloudDevice`. | CONFIRMED | It calls DeviceRoom directly at `C/edge/src/chat-room.ts:602–613`, bypassing the Worker path above. |
| A50; A96 | Therefore a sleeping Cloud machine may miss automatic startup through that delivery path. | CONFIRMED | Code-supported possibility: the internal request only queues/delivers a nudge. It cannot itself invoke Cloud startup. Actual field occurrence was not verified; explicit Cloud wake and the client’s own nudge remain separate paths. |
| S81 | Files, diffs and worktrees use device-addressed relay RPC. | CONFIRMED | Forwardable methods at `C/crates/engine/src/rpc.rs:2023–2126`; routing at `:2422–2472`. |
| S81 | The complete remote-login flow uses only relay RPC and needs no other transport. | WRONG | Login control calls use relay RPC, but desktop loopback callbacks can require a direct P2P login tunnel. `C/crates/engine/src/rpc.rs:1348–1421`. Mobile callbacks have their own relay flow at `C/crates/client/src/providers.rs:156–215`. |
| S82 | Terminals use direct WebRTC when available, fall back to relay, and switch during a session. | CONFIRMED | `C/crates/term-link/src/remote.rs:332–424,562–572,650–724`. |
| S82 | Direct-terminal retries range from 15 to 300 seconds. | CONFIRMED | `C/crates/term-link/src/remote.rs:39–44,683–697`; network/app changes can reset the retry delay. |
| S83; A53 | Remote previews use WebRTC through a local proxy on port 7331, without payload relay fallback. | CONFIRMED | `C/crates/preview/src/service.rs:229–239,304–325`; failure at `C/crates/preview/src/peer.rs:330–354`. |
| S84 | Attachment upload chunks contain 510,000 raw bytes. | CONFIRMED | `C/crates/client/src/live/relay.rs:20–25,192–206,225–268`. This is application chunking, unlike WebSocket fragmentation. |
| S86; A53 | Production defaults use Google STUN and no configured TURN. | CONFIRMED | `C/crates/preview/src/peer.rs:88–94`. The implementation also has `set_ice_servers` at `:100–110`; “hard-coded” should not imply there is no replacement API. |
| S86–87 | Previews necessarily fail behind symmetric NAT or CGNAT. | WRONG | Correct: they fail **when ICE cannot establish a usable direct path**, and no TURN fallback is configured. NAT category alone does not establish that outcome. `C/crates/preview/src/peer.rs:330–354`; [ICE specification](https://www.rfc-editor.org/rfc/rfc8445.html#section-2.1). |
| S87; A54 | DeviceRoom imposes no application payload-size or rate quota of its own. | CONFIRMED | Decoding/routing at `C/edge/src/device-room.ts:265–307,337–343` has no such quota. Structural frame validation still exists. |
| S88; A54 | Cloudflare’s WebSocket cap is 1 MiB. | WRONG | It is **32 MiB for received messages**. Cloudflare raised it from 1 MiB on October 31, 2025. The comments at `C/crates/client/src/live/relay.rs:22–25` are stale. [Official change](https://developers.cloudflare.com/changelog/post/2025-10-31-increased-websocket-message-size-limit/), [current limits](https://developers.cloudflare.com/durable-objects/platform/limits/). |
| S88–89; A58 | `ARCHITECTURE.md` incorrectly says WebRTC is gone. | CONFIRMED | `C/ARCHITECTURE.md:32,293` conflicts with live `C/crates/preview` and `C/crates/term-link` implementations. |
| S93–95 | Ordinary sign-in uses WorkOS AuthKit and JWKS verification; API key stays in Worker code. | CONFIRMED | `C/edge/src/auth.ts:51–88`; `C/edge/src/workos.ts:1–10`. Cloud runner JWTs are an additional authentication path. |
| S94–95 | Engine refresh token is persisted in mode-0600 `session.json`. | CONFIRMED | `C/crates/engine/src/auth.rs:191–199,1200–1219,1505–1519`. Source was read; credential files were not accessed. |
| S96 | Sync device registration “does not exist.” | WRONG | Device metadata registration exists: boot upsert at `C/crates/engine/src/workspace_host.rs:304–316`; registry implementation at `C/crates/doc/src/registry.rs:1052–1120`. Correct: ordinary sync identity lacks cryptographic device enrollment/binding. |
| S96–98 | Ordinary device ID is a stable random local file and travels in query parameters. | CONFIRMED | `C/crates/engine/src/lib.rs:1591–1607`; `C/crates/rpc/src/device_room.rs:222–234`. |
| S97 | That device ID is accepted as attribution rather than cryptographic proof. | CONFIRMED | `C/edge/src/forward.ts:47–54` checks syntax. Authorization comes from verified account identity, not possession of a device-specific key. |
| S98–99 | First host can claim DeviceRoom; subsequent same-owner sockets may connect. | CONFIRMED | `C/edge/src/device-room.ts:145–180`. Provisioning can also preclaim through `/claim` at `:213–216`. |
| S99 | ChatRoom uses first-user claim and owner checks. | CONFIRMED | `C/edge/src/chat-room.ts:100–124,127–129,152–158`; claiming also occurs through HTTP paths, not just WebSocket dialing. |
| S100–102; A55 | Ordinary same-account devices broadly trust each other for remote workspace control and terminals. | CONFIRMED | Trust boundary at `C/ARCHITECTURE.md:103–109`; RPC routing at `C/crates/engine/src/rpc.rs:2023–2136,2420–2472`; terminal gate at `C/crates/engine/src/terminals/link.rs:46–72`. |
| S101–102 | Direct terminal access rejects Cloud peers. | CONFIRMED | `peer_allowed` requires a known non-Cloud peer: `C/crates/engine/src/terminals/link.rs:46–49`. Surrounding account/signaling admission remains necessary. |
| S102–103 | Devices cannot be removed at all. | WRONG | Ordinary laptop/sync-device removal is incomplete, but Cloud deletion tombstones Cloud devices and vault keys are revocable. `C/edge/src/cloud/cloud-account.ts:1139–1177`; `C/edge/vault/src/devices.ts:221–255`. |
| S104 | Only the vault has real device keys. | WRONG | Cloud runners also have Ed25519 device keys and signed token requests. `C/crates/engine/src/runner.rs:480–495,660–701`; `C/edge/src/cloud/cloud-account.ts:1498–1525`. |
| S104–105 | Vault uses Ed25519 grants and replay fences for provider access. | CONFIRMED | `C/edge/vault/src/devices.ts:1–19,268–330`; timestamp window and increasing timestamp are checked. |
| S23; S104–105 | Provider credentials are encrypted. | CONFIRMED | AES-256-GCM with a Worker-held KEK: `C/edge/vault/src/crypto.ts:1–18,109–135`. This protects a storage dump; it is **not E2EE against the Cloudflare account/runtime**, which can access the KEK and ciphertext. |
| S106 | “The cloud sees everything.” | WRONG | Cloudflare can access synced document content, but ordinary full tool outputs remain host-local, and direct preview/terminal payloads do not traverse the chat store. `C/crates/engine/src/sessions.rs:4674–4679`; `C/crates/preview/src/peer.rs:330–354`. |
| S106–107; A56 | Chat document bytes lack application-layer E2EE and are backed up to R2 without it. | CONFIRMED | Raw update storage at `C/edge/src/chat-log.ts:65–89`; base64 backup at `C/edge/src/chat-room.ts:655–679`. Binary Loro encoding/base64 is not encryption. |
| S107; A56 | `PARITY.md` says document E2EE is “not designed.” | CONFIRMED | Exact statement at `C/docs/PARITY.md:100–102`. It is a historical document, not evidence that no later E2EE proposal exists. |
| S108; A52 | Authentication tokens travel in WebSocket URLs. | CONFIRMED | `C/edge/src/auth.ts:44–49`; `C/crates/rpc/src/device_room.rs:222–234`; registry/chat URLs at `C/crates/client/src/live/urls.rs:31–79`. |
| S109 | Local machines can continue operating alone during Edge outage. | CONFIRMED | Local snapshots/profiles at `C/crates/engine/src/workspace_host.rs:243–300,387–414`; local document operation at `C/crates/engine/src/doc_host.rs:239–246`. |
| S109–110 | During Cloudflare outage, remote control, list, previews and Cloud all stop. | WRONG | New relay/control/signaling operations fail, and cross-device registry updates stop. Cached lists remain; established direct channels may continue temporarily; already-running sandboxes are not proven to stop. `C/crates/preview/src/signaling.rs:69–84,96–166`; `C/crates/term-link/src/remote.rs:235–240`; `C/crates/engine/src/workspace_host.rs:639–653`. |
| S114–117 | Ordinary project chats run on the project’s device; spaces associate device and folder; projectless chats choose a device. | CONFIRMED | `C/crates/client/src/client.rs:40–48,741–783`; `C/crates/engine/src/workspace_host.rs:1050–1072`. Explicit hosted/Cloud creation overrides the ordinary project owner. |
| S116–117 | Cloud placement is selected in chat creation, rather than implemented live migration. | CONFIRMED | Creation flow at `C/crates/engine/src/rpc.rs:3241–3290`. |
| S118; A88–89 | `SetChatHost` is a real callable RPC operation. | CONFIRMED | Mutation enum/dispatch at `C/crates/engine/src/rpc.rs:681–683,1777–1782`. Qualification: it is a `Mutate` operation, not a method automatically routed by `targetDeviceId`; `Mutate` is absent from `forwardable`. |
| S118–120 | `set_chat_host` changes the registry host ID without migrating checkout, agent session or processed ledger. | CONFIRMED | `C/crates/engine/src/workspace_host.rs:1336–1346`; local ledger at `C/crates/sync/src/store.rs:36–46,557–570`. The RPC additionally retires voice state at `C/crates/engine/src/rpc.rs:1777–1778`. |
| S120 | A new host does not inherit old host’s processed claims. | CONFIRMED | Those claims live in the host/profile-local SQLite store; the host-change operation contains no ledger transfer. Same citations as above. |
| S120–122; A44; A88–89 | No UI/client/mobile call to `SetChatHost` exists in the searched directories. | CONFIRMED | Searches of `crates/ui`, `crates/client`, `crates/mobile` and `apps` found no caller. Its implementation remains live engine RPC code. |
| S121 | Its comment describes a future migration flow. | CONFIRMED | `C/crates/engine/src/workspace_host.rs:1336–1338`. |
| S123–125; A43 | `is_host` returns true for missing rows and read errors. | CONFIRMED | `C/crates/engine/src/workspace_host.rs:820–830`. |
| S124–125; A96 | Missing/stale ownership plus independent ledgers could allow two engines to execute a command. | CONFIRMED | Code-supported possibility: ownership check at `C/crates/engine/src/doc_host.rs:5192–5194`, independent claims/execution at `:5313–5348`, local claiming at `C/crates/engine/src/workspace_host.rs:846–859`. No field occurrence or live reproduction was established. |
| S129; A57 | Every current push invariably writes exactly five billed rows. | WRONG | Five is the **steady-state baseline reported by PR #746**, not an invariant of every path. Current code also has conditional backup metadata and wake writes: `C/edge/src/chat-room.ts:551–574`; registry batches may touch multiple rows. |
| S129; A57 | Each push rewrites `pushOutcomes` JSON metadata. | CONFIRMED | `C/edge/src/chat-room.ts:533–549`; registry equivalent at `C/edge/src/registry-room.ts:719–730`. |
| S131–133; A39 | `s2/` and `d2/` came from a WorkOS identity change. | CONFIRMED | Recorded explicitly in `C/edge/src/index.ts:172–176,344–347`. These particular namespace changes were not caused by CRDT replay failure. |
| S131–133; A39 | `ws3`→`ws4` followed causally broken persisted updates; server-side Loro problems motivated chat2. | CONFIRMED | Source account at `C/edge/src/index.ts:223–230`; design account at `C/docs/chat2-sync.md:7–28`. This confirms the documented incident account. |
| S139–140; A40 | Checkpoint content is trusted after limited structural/head/floor checks. | CONFIRMED | `C/edge/src/chat-log.ts:119–149`; HTTP checks additionally reject invalid/empty frontier and oversized payloads at `C/edge/src/chat-room.ts:127–147`. The server does not prove semantic coverage. |
| S140; A40 | “Add Tweets” motivated the empty-frontier checkpoint guard. | CONFIRMED | Explicit source incident account at `C/edge/src/chat-room.ts:136–143`, naming August 18, 2026. No independent incident log was checked. |
| S141–143; A51; A96 | Reset can permit a partial registry reseed to overwrite the previous backup. | CONFIRMED | Reset deletes rows **and all metadata**, including `backupSeq`, at `C/edge/src/registry-room.ts:428–442`. A later nonempty partial reseed can pass the backup comparison at `:761–770`. Reset alone, with sequence zero, does not do it. |
| S143; A51; A96 | Registry backup overwrite is only an unreported inference. | WRONG | [PR #746](https://github.com/zeronsh/zeron/pull/746) explicitly says a reviewer reproduced the existing reset→partial-reseed→alarm overwrite on `main`. No committed regression test for it was found in this checkout. |
| S145–146; A58 | DeviceRoom comment says 15-second pings; implementation uses ten seconds. | CONFIRMED | Comment: `C/edge/src/device-room.ts:74–77`; implementation: `C/crates/rpc/src/device_room.rs:48–66`. |
| A9 | Chat row cap is 1 MiB; client publication cap is 1 MiB minus 4 KiB. | CONFIRMED | `C/edge/src/chat-log.ts:18,72–73`; `C/crates/sync/src/chat_client.rs:61,670–680`. These application caps remain real despite the stale platform-limit explanation. |
| A10; S137–138 | Push quota is 300 pushes and 8 MiB per 60 seconds, reset by hibernation. | CONFIRMED | `C/edge/src/chat-room.ts:50–54,83–84,519–530`. Scope is **device within a ChatRoom**, not a single fleet-wide device quota. Both budgets must be satisfied. |
| A11 | Checkpoint upload cap is 32 MiB. | CONFIRMED | `C/edge/src/chat-room.ts:45–47,144–145`. |
| A12 | Entire HTTPS pull response is strictly capped at 4 MiB. | WRONG | The **row-frame budget** is 4 MiB. The state/frontier frame and completion framing are additional. Truncated pages omit `rowsDone`. `C/edge/src/chat-room.ts:202–239`. |
| A14 | Connect/hello/backfill/checkpoint deadlines are 20/15/120/300 seconds. | CONFIRMED | `C/crates/sync/src/chat_client.rs:27–50`. |
| A15 | Backoff base/cap is 250 ms/16 seconds, reset after 30 stable seconds. | CONFIRMED | `C/crates/sync/src/chat_client.rs:33–40`. |
| A16 | Default quiet-room probe interval is 900 seconds. | CONFIRMED | `C/crates/sync/src/chat_client.rs:45,69–73`. |
| A17; A98–99 | Stream commit window is 120 ms. | CONFIRMED | Constant at `C/crates/doc/src/constants.rs:15`; active scheduling/flush at `C/crates/engine/src/sessions.rs:4015–4031,4813–4816`. |
| A98–99 | Every 120 ms tick/commit necessarily becomes exactly one pushed row. | WRONG | Only dirty changes commit; opening/finalizing entries can add commits. Normal local-update callbacks produce durable batches, and the push loop sends each batch separately—there is no later ordinary time-window coalescing. Concurrent callback reordering can combine ranges; oversized batches instead require checkpoint recovery. `C/crates/doc/src/schema.rs:1297,1363–1425,1432–1443`; `C/crates/engine/src/doc_host.rs:1829–1847`; `C/crates/engine/src/chat2_host.rs:650–689`; `C/crates/sync/src/chat_client.rs:662–692,1719–1751`. |
| A19; S66–67 | Wake retry uses exponential 1–60-second delays and a 1,440-attempt budget. | CONFIRMED | `C/edge/src/chat-wakes.ts:22–23,42–45`; new queued work resets the receipt/attempt counter at `:29–31`. “About a day” is an approximation, not a fixed expiration timestamp. |
| A20; S72 | Nudge page is 64, cap 4,096, resend alarm five seconds. | CONFIRMED | `C/edge/src/device-nudges.ts:2–3,16–28`; `C/edge/src/device-room.ts:237–263`. The cap counts coalesced chat IDs, not individual commands. |
| A21 | Host liveness window is 75 seconds. | CONFIRMED | `C/edge/src/device-room.ts:62–78,346–363`; selection considers connection/pong evidence, rather than guaranteeing the application itself is healthy. |
| A22 | Device-room client ping/silence timings are 10/25 seconds. | CONFIRMED | `C/crates/rpc/src/device_room.rs:48–66`. |
| A23 | Registry permits 500 operations per batch. | CONFIRMED | `C/edge/src/registry-room.ts:43–47` and push validation. |
| A23 | Registry operation/frame limits are byte-accurate 16 KiB/1 MB. | WRONG | Constants are 16,384 and 1,000,000, but enforcement uses JavaScript **string `.length`**, not UTF-8 byte length. `C/edge/src/registry-core.ts:60,85`; `C/edge/src/registry-room.ts:47,455–456`. |
| A24 | Registry tombstones have 30-day retention and GC advances `gcFloor`, forcing stale cursors to resync. | CONFIRMED | `C/edge/src/registry-room.ts:39–42,365–374,744–759`. Age is evaluated from stored clock values. |
| A26 | Blob upload endpoint cap is 1 MiB. | CONFIRMED | `C/edge/src/index.ts:92–95,388–398`. |
| A27 | Preview signaling limits are 1 MiB, 120 messages per ten seconds, 16 devices. | CONFIRMED | `C/edge/src/preview-room.ts:5,66–67,93–100`; message-rate accounting belongs to the socket. |
| A28 | WebRTC mux uses 8 KiB chunks, 64 KiB per-stream window, 64 streams. | CONFIRMED | `C/crates/preview/src/mux.rs:20–22`. |
| A29 | Terminal output/relay replay buffer is 256 KiB. | WRONG | The cited 256 KiB is **unacknowledged viewer input** retained across path changes. Host output replay is **1 MiB**. `C/crates/term-link/src/remote.rs:129–149`; `C/crates/engine/src/terminals.rs:40–42,89–107`. |
| A49 | Oldest dead-host selection was replaced by live-host selection. | CONFIRMED | Historical account and current selector at `C/edge/src/device-room.ts:62–78,346–363`. |
| A100 | Workspace text previews have an 8 MiB configured limit. | CONFIRMED | `C/crates/engine/src/workspace_files.rs:46,1744–1756`; larger files return no text with `TooLarge`/`truncated`. |
| A100 | Large text reads are application-chunked below the supposed 1 MiB relay cap. | WRONG | Text reads return one unary JSON reply. WebSocket transport fragments messages into 4 KiB continuation frames, which **does not** split them into independently capped application messages. `C/crates/rpc/src/server.rs:71–90`; `C/crates/rpc/src/device_room.rs:590–603`; `C/crates/sync/src/socket.rs:24–46`. |
| A100 | Image previews use the same unchunked path as text. | WRONG | Images have their own 8 MiB total limit and **384 KiB application chunks**, base64-encoded per reply. `C/crates/proto/src/entities.rs:766–790`; `C/crates/engine/src/workspace_files.rs:1535–1625`. |
| A100 | The 8 MiB versus 1 MiB comparison proves large reads cannot traverse the relay. | WRONG | The platform limit is now 32 MiB. Ordinary 8 MiB text replies can fit; image replies are chunked. However, JSON escaping can substantially expand control-heavy text, so raw-file size is not a guaranteed encoded-message bound. Serialization path above; [Cloudflare limit](https://developers.cloudflare.com/durable-objects/platform/limits/). |
| A62 | Repository has 186 issues. | CONFIRMED | Read-only GitHub issue search returned `total_count: 186`, `incomplete_results: false`, excluding PRs. [API query](https://api.github.com/search/issues?q=repo%3Azeronsh%2Fzeron%20is%3Aissue). |
| A62 | About 150 issues are open. | CONFIRMED | Approximate only: exact count at verification was **139**. [API query](https://api.github.com/search/issues?q=repo%3Azeronsh%2Fzeron%20is%3Aissue%20is%3Aopen). |
| A62 | Issues have no labels. | CONFIRMED | All 186 matched `is:issue no:label`. [API query](https://api.github.com/search/issues?q=repo%3Azeronsh%2Fzeron%20is%3Aissue%20no%3Alabel). |
| A62 | About 840 PRs exist. | CONFIRMED | Exact count was **843**. [API query](https://api.github.com/search/issues?q=repo%3Azeronsh%2Fzeron%20is%3Apr). |
| A62–63 | Sync failures are “mostly” documented in PR bodies rather than issues. | UNVERIFIABLE | The cited examples demonstrate several PR reports, but no exhaustive classification/count establishes “mostly.” |
| S137–138; A48; A67 | Issue #905 is open and reports Loro poisoning, body/stream sync stopping until restart, registry surviving and quota-limited recovery. | CONFIRMED | [Issue #905](https://github.com/zeronsh/zeron/issues/905), including its version-specific incident account and outbox follow-up. It does not establish that every current Loro panic necessarily has that outcome. |
| S107; A56; A68 | Issue #234 is open and requests E2EE because session documents/backups are unencrypted. | CONFIRMED | [Issue #234](https://github.com/zeronsh/zeron/issues/234). |
| S102–103; A69 | Issues #480 and #862 are open requests to remove/forget devices. | CONFIRMED | [#480](https://github.com/zeronsh/zeron/issues/480), [#862](https://github.com/zeronsh/zeron/issues/862). |
| A69 | Device-removal PRs #554 and #887 are open. | CONFIRMED | [#554](https://github.com/zeronsh/zeron/pull/554), [#887](https://github.com/zeronsh/zeron/pull/887). |
| A70 | Issue #657 is open: phone model/reasoning changes can fail to affect a Mac-created session. | CONFIRMED | [Issue #657](https://github.com/zeronsh/zeron/issues/657); its discussion links the proposed fix. |
| A70 | PR #664 is open and addresses those iOS session-setting changes. | CONFIRMED | [PR #664](https://github.com/zeronsh/zeron/pull/664). |
| A71 | Issue #406 is closed: empty-composer Enter interrupted a live prompt; #412 fixed it. | CONFIRMED | [Issue #406](https://github.com/zeronsh/zeron/issues/406), including the explanatory comment; [merged PR #412](https://github.com/zeronsh/zeron/pull/412). |
| A53; A72 | #343 requests relay-based preview access; #342 reports absent iOS previews; both are open. | CONFIRMED | [#343](https://github.com/zeronsh/zeron/issues/343), [#342](https://github.com/zeronsh/zeron/issues/342). More precisely, #343 asks to bypass the Mac loopback-proxy requirement; current remote preview already uses WebRTC. |
| A73 | Issue #730 requests disabling local execution; PR #761 is open. | CONFIRMED | [Issue #730](https://github.com/zeronsh/zeron/issues/730), [PR #761](https://github.com/zeronsh/zeron/pull/761). |
| A74 | Issues #3 and #7 document WorkOS “user not found” during alpha access. | CONFIRMED | [#3](https://github.com/zeronsh/zeron/issues/3) is closed; [#7](https://github.com/zeronsh/zeron/issues/7) remains open. They describe `account_not_found`/alpha-access behavior. |
| A75 | PRs #34 and #36 merged chat2 relay and migration work. | CONFIRMED | [#34](https://github.com/zeronsh/zeron/pull/34), [#36](https://github.com/zeronsh/zeron/pull/36). |
| A76 | PR #18 merged the row-registry replacement for the workspace Loro document. | CONFIRMED | [PR #18](https://github.com/zeronsh/zeron/pull/18). |
| A77 | PRs #168, #170 and #159 merged delivery/network/relay reliability work. | CONFIRMED | [#168](https://github.com/zeronsh/zeron/pull/168): durable delivery/recovery; [#170](https://github.com/zeronsh/zeron/pull/170): connectivity hysteresis/staging race; [#159](https://github.com/zeronsh/zeron/pull/159): relay deadlines/durable worktree creation. |
| S60–61; A45; A78 | PR #172 merged a fix for dead processed attempts and stuck “Sending…” state. | CONFIRMED | [PR #172](https://github.com/zeronsh/zeron/pull/172). |
| S134; A46; A78 | PR #211 merged repair for HTTPS push-before-pull cursor advancement. | CONFIRMED | [PR #211](https://github.com/zeronsh/zeron/pull/211). |
| S134; A46; A78 | PR #259 merged repair for rows parked on missing causal history. | CONFIRMED | [PR #259](https://github.com/zeronsh/zeron/pull/259). |
| S135; A47; A78 | PR #777 merged the mobile-suspend/cold-host delivery fix. | CONFIRMED | [PR #777](https://github.com/zeronsh/zeron/pull/777). |
| S135–136; A30; A78 | PR #550 merged caps of 28 clients/profile and 32 sockets/process. | WRONG | The numbers are right, but scope matters: **28 sync clients per profile and 32 chat-socket lifetimes per process**, not 32 total sockets of every kind. [PR #550](https://github.com/zeronsh/zeron/pull/550). |
| A79 | PRs #975 and #1007 merged direct WebRTC terminals for desktop, then iOS. | CONFIRMED | [#975](https://github.com/zeronsh/zeron/pull/975), [#1007](https://github.com/zeronsh/zeron/pull/1007); both retain relay fallback. |
| S122; A80 | PR #704 is open, implements live chat movement and is stacked on #670. | CONFIRMED | [PR #704](https://github.com/zeronsh/zeron/pull/704) explicitly states the stack relationship. This is proposed PR behavior, not merged checkout behavior. |
| S122; A80 | PR #670 is open device-file-transfer work. | CONFIRMED | [PR #670](https://github.com/zeronsh/zeron/pull/670), including direct WebRTC and relay fallback. |
| S43; A41 | PR #758 is open device-clock hardening work. | CONFIRMED | [PR #758](https://github.com/zeronsh/zeron/pull/758). |
| S107; A56 | E2EE PR #252 is open. | CONFIRMED | [PR #252](https://github.com/zeronsh/zeron/pull/252); explicitly WIP, not generally activated encryption in the pinned checkout. |
| S129; A57; A81 | PR #746 reports $10–12/day, roughly 94% of row writes from pushes, and a five-row steady-state baseline. | CONFIRMED | [PR #746](https://github.com/zeronsh/zeron/pull/746) states all three figures and proposes stage-one 5→3 writes. These are author-reported billing measurements; no billing export was available. |
| A57; A81 | PRs #746 and #798 are open cost-reduction work. | CONFIRMED | [#746](https://github.com/zeronsh/zeron/pull/746) is open; [#798](https://github.com/zeronsh/zeron/pull/798) is an open draft proposing stage-two 3→2 writes. Projected savings are estimates. |
| A82 | PR #317 merged self-hosting with `AUTH_MODE=none`. | WRONG | [PR #317](https://github.com/zeronsh/zeron/pull/317) is **closed and unmerged**: `merged_at = null`. Its body describes a proposal, not shipped support. |
| A82 | Current auth knows “only `dev`.” | WRONG | It has a special `dev` branch, WorkOS verification otherwise, and runner JWT handling. `C/edge/src/auth.ts:51–87`; production config names `workos`; `C/edge/src/env.ts:19–28`. |
| A82 | Setting `AUTH_MODE=none` currently enables anonymous self-hosting. | WRONG | Non-`dev` values fall through to WorkOS verification, and a bearer is still required. `C/edge/src/auth.ts:60–93`; health reports non-dev as `workos` at `C/edge/src/index.ts:108–109`. |
| A82 | No dedicated self-host deployment guide from #317 exists in this checkout. | CONFIRMED | The proposed `docs/SELFHOST.md`/self-host packaging is not present. This does not mean self-host compatibility is undocumented altogether. |
| A90 | The checkout contains no statement that self-hosting is not a promised compatibility surface. | WRONG | It says exactly that at **`C/ARCHITECTURE.md:111–115`**: a supported self-host backend contract is deferred; endpoint/bearer overrides are deployment/development seams. |
| A86–92 | The earlier gap document’s physical-host wake and “only tests use SetChatHost” statements needed correction. | CONFIRMED | Earlier statements at `Z/docs/research/2026-10-25-feature-gaps-zeron-t3.md:42,48`; actual nudge and live-RPC paths are cited above. |
| A91–92 | Remaining machine-sync description supports a shared list, doc commands and relay control without ordinary device pairing. | CONFIRMED | Registry, command and relay evidence above. “No pairing” is scoped to ordinary sync devices, not vault/Cloud runner enrollment. |
| A91–92, referencing earlier machine section | Pins, sections and seen marks synchronize; an All-spaces view exists. | CONFIRMED | `C/crates/doc/src/registry/sidebar_pins.rs`; `C/crates/doc/src/registry/sidebar_sections.rs:9`; chat seen marks at `C/crates/doc/src/registry.rs:1269,1312–1320`; All-spaces filtering at `C/crates/ui/src/shell/spaces.rs:3049`. |
| S150 | Zenro has one token per server. | CONFIRMED | More precisely, one token per server data directory: `Z/crates/server/src/access/access-token.rs:40–98`; loaded at `Z/crates/server/src/server-start.rs:72–104`. |
| S151 | Zenro’s SQLite journal is gapless. | CONFIRMED | Next sequence at `Z/crates/server/src/journal/journal-append.rs:24–26`; gapless/append-only database triggers at `Z/crates/server/src/store/store-schema.rs:22–28`; commit handling at `Z/crates/server/src/store/store-handle.rs:16–84`. |
| S151–152 | SSE resumes with `Last-Event-ID`. | CONFIRMED | Server prioritizes it over `after`: `Z/crates/server/src/http/event-stream.rs:94–103`; emits sequence IDs at `:128–136`. Browser sends it using fetch at `Z/apps/web/src/api/event-stream.ts:36–48`. |
| S151–152 | A generation change always causes `resync_required`. | WRONG | Server checks generation only when the request supplies `?generation=`. Current browser supplies only `after`; it detects changed generation when an event arrives. An idle restored journal can therefore escape immediate detection. `Z/crates/server/src/http/event-stream.rs:46–75`; `Z/apps/web/src/api/event-stream.ts:121–130`; `Z/apps/web/src/sync/sync-session.ts:49–63`. |
| S152 | `command_id` receipts make retries idempotent. | CONFIRMED | Same ID/fingerprint returns the existing receipt; changed payload conflicts. `Z/crates/server/src/command/command-submit.rs:86–101`; unique receipt key at `Z/crates/server/src/store/store-schema.rs:47–69`. |
| S153 | `expected_environment_id` rejects a misrouted command. | CONFIRMED | Checked before persistence/dedupe at `Z/crates/server/src/command/command-submit.rs:77–84`. It is optional in the server contract; browser-generated commands supply it. It does not protect every other API mutation. |
| S153–154 | Browser maintains independent sessions and outboxes for paired environments. | CONFIRMED | `Z/apps/web/src/environments/environment-spec.ts:31–50`; `use-environment-sessions.ts:6–55`; send records/restoration at `Z/apps/web/src/send/send-record.ts:56–80` and `send-outbox.ts:176–190`. |
| S154 | Browser has persistent last-known transcript snapshots. | CONFIRMED | IndexedDB pages/meta at `Z/apps/web/src/sync/snapshot-idb.ts:4–8,25–63`; cache at `snapshot-cache.ts:93–145`. This is not a durable sidebar catalog. |
| S155 | Current Zenro servers are not connected to each other. | CONFIRMED | Browser-to-each-server architecture at `Z/docs/mac.md:52–72`; no peer/proxy routes in `Z/crates/server/src/http/http-router.rs:35–95`. |
| S159–162 | Peer discovery plus existing environment sessions can produce one online list. | CONFIRMED | Existing UI already combines conversations across sessions: `Z/apps/web/src/shell/use-workspace-index.ts:99–146`; `Z/apps/web/src/conversations/sidebar-groups.ts:121–170`. The new discovery/spec construction still needs implementation. |
| S161 | `/v1/peers/{id}` is mechanically usable as the API `baseUrl`. | CONFIRMED | HTTP and SSE concatenate that prefix with `/v1/...`: `Z/apps/web/src/api/http-call.ts:85–93`; `event-stream.ts:126–130`. The proxy must expose the resulting nested path exactly. |
| S161–162 | Existing pairing, query keys, storage and snapshots work unchanged, keyed by peer `environment_id`. | WRONG | Query keys use `EnvironmentRef.key`; pairing uses an origin; outboxes combine URL namespace and environment ID; snapshots use origin/token hash. `Z/apps/web/src/environments/environment-pairing.ts:63–87`; `environment-spec.ts:19–49`; `env-query-keys.ts:1–27`; `Z/apps/web/src/sync/snapshot-cache.ts:37–40,101`. |
| S162; S173 | Existing snapshot isolation is already safe for additional peers. | WRONG | All caches share one IndexedDB database. Eviction, retain and clear can delete **other environments’** snapshots. `Z/apps/web/src/sync/snapshot-idb.ts:4–8,25–61`; `snapshot-cache.ts:58–67,142–156`; unauthorized clearing at `Z/apps/web/src/app/session-host.tsx:60–66`. A focused in-memory probe of the actual functions confirmed cross-environment eviction. |
| S159 | Mac can already mint a separate hub-specific token. | WRONG | Current auth has one global token per data directory, without token issuance/scopes/revocation. `Z/crates/server/src/access/access-token.rs:40–98`; `access-auth.rs:14–31`. This requires auth work or use of the existing master token. |
| S163–166 | Proposed streaming proxy and specified timeouts already provide the stated behavior. | UNVERIFIABLE | No such proxy exists in the current router. These are requirements, not verified behavior. `Z/crates/server/src/http/http-router.rs:35–95`. |
| S166 | `503 peer_unreachable` fits the existing error contract unchanged. | WRONG | That error code is absent from Rust and TypeScript contracts. An unrecognized body becomes transport-unknown. `Z/crates/contract/src/reply.rs:17–45`; `Z/apps/web/src/contract/reply-contract.ts:10–40`; `Z/apps/web/src/api/http-call.ts:45–48`. |
| S166 | A uniform 30-second POST timeout preserves current API behavior. | WRONG | Existing client budgets include 60 seconds for Git operations, eight minutes for publishing and eleven minutes for cloning. `Z/apps/web/src/api/http-workspace-api.ts:11–14,42–45,61–84`. |
| S167–168 | Transport-unknown command submissions retry using the same command ID. | CONFIRMED | `Z/apps/web/src/send/send-decision.ts:34–52`; `send-outbox.ts:71–104`; Mac dedupe at `Z/crates/server/src/command/command-submit.rs:86–101`. This is not blanket permission to retry every POST. |
| S168 | Ordering remains the Mac’s journal order. | CONFIRMED | A transparent per-peer proxy can preserve that order and IDs. It does not create one global order across machines. `Z/crates/server/src/http/event-stream.rs:128–154`. |
| S168–169 | HTTPS at one browser origin removes browser-to-Mac mixed-content/CORS problems. | CONFIRMED | Provided all browser peer requests stay under the hub origin. [Tailscale Serve](https://tailscale.com/docs/reference/tailscale-cli/serve) supplies tailnet HTTPS/reverse proxying; it does not itself implement Zenro peer discovery/auth. |
| S169 | Phone needs only the VPS, from any device/network. | WRONG | It need not reach the Mac directly, but **Tailscale Serve remains tailnet access**. The phone still needs an admitted Tailscale connection and policy access, unless another public-access design is added. [Serve documentation](https://tailscale.com/docs/features/tailscale-serve). |
| S170–172 | Transcript-based continuation/migration already exists. | UNVERIFIABLE | This is a proposed feature. Branch transfer alone does not implement transcript import, native-session continuation, archival links or recovery semantics. |
| S172 | `SetChatHost` purports to be a complete migration feature. | WRONG | Its own comment calls it tooling/seeds for a future flow. `C/crates/engine/src/workspace_host.rs:1336–1338`. Criticize its limitations without implying it promises finished migration. |
| S173 | Any newly paired phone can show all offline Mac chats using existing snapshots. | WRONG | Conversation lists are fetched live and held in query memory; snapshots store transcript pages, not a durable chat catalog. `Z/apps/web/src/shell/use-workspace-index.ts:39–75,99–119`; `Z/apps/web/src/sync/snapshot-cache.ts:93–145`. |
| S173–174 | With no hub queue, pending sends depend on the browser outbox; Mac cannot execute while asleep. | CONFIRMED | Browser retry timers/restoration at `Z/apps/web/src/send/send-outbox.ts:71–104,176–190`. Browser suspension/closure stops active delivery until resumed/reopened. |
| S175–177 | This design avoids a new server-side CRDT, per-chat replication sockets, registry LWW and STUN-only preview transport. | CONFIRMED | As an architectural choice: reuse per-environment HTTP/SSE and keep each conversation on its existing owner. It remains one stream per environment, not zero streaming connections. |
| S175–176 | It eliminates per-host ledgers, tokens in URLs, third-party plaintext exposure and hosted cost. | WRONG | Each host still has command receipts; current pairing uses `#token=`; the trusted VPS sees proxied content and its provider remains infrastructure; the VPS still costs money. It avoids an additional Zeron-style hosted relay service and bearer **query-string transport**. `Z/crates/server/src/command/command-submit.rs:86–101`; `Z/crates/server/src/access/pair-url.rs:8–12`. |
| S177 | Tailscale supplies direct connectivity with encrypted relay fallback. | CONFIRMED | [Official connection model](https://tailscale.com/docs/reference/connection-types): direct, peer relay and DERP paths, encrypted with WireGuard. This solves network transport, not application authorization or Mac sleep. |
| S178–179 | Zeron’s registry, wake receipts and push services can all be discarded without losing promised behavior. | WRONG | Their implementations can be omitted, but their product responsibilities remain if required: durable catalog/offline access, delivery after sender suspension, reconciliation and notifications. The proposed proxy does not replace those responsibilities. |
| S181–188 | S/M/L effort estimates are established facts. | UNVERIFIABLE | No implementation breakdown or measured delivery evidence supports these estimates. Auth, cache isolation, protocol errors and offline catalog work are undercounted. |
| S190 | Pairing/auth changes require Zain’s explicit approval in this repo. | CONFIRMED | `Z/AGENTS.md` safety rules require explicit approval for auth/security changes. This review made none. |
| S191–192 | Compromising a broadly authorized hub can reach its Mac peers; one hub bearer can become a master key. | CONFIRMED | Consequence of the proposed credential substitution and current all-routes bearer authorization: `Z/crates/server/src/access/access-auth.rs:14–31`; protected route surface at `http/http-router.rs:37–82`. |
| S193–195 | Per-device revocation, proxy route scope and Tailscale ACLs are unresolved design decisions. | CONFIRMED | They are explicitly proposed decisions, not current capabilities. Filesystem browsing, clone, publish and removal routes make scope consequential: `Z/crates/server/src/http/http-router.rs:57–77`. |

**Design critique**

The VPS hub can deliver **one combined list and remote control of online machines** without CRDT replication. Zenro already has the client-side list aggregation and per-server command durability. That makes this a sensible direction for a personal Mac/VPS setup.

It does **not**, as written, deliver Zeron’s complete cross-device experience.

1. **One list everywhere needs durable metadata somewhere.**

   A new phone can discover “Mac” from `/v1/peers`, but cannot discover that Mac’s chats while it is offline. A previously loaded browser may retain a list in memory, but that is neither a durable nor cross-device catalog.

   If “all chats remain listed while machines sleep” is required, the hub needs a cached catalog containing stable peer/environment identity, conversation summaries, projects, update position and freshness. A simple SQLite projection is enough; it does not require CRDTs. If the hub stores no catalog, describe the product as online federation with limited browser-local offline access.

   The existing transcript cache also needs repair first. Its shared-store eviction and clearing violate environment isolation.

2. **Driving an existing chat works only while its execution host is available.**

   The proxy can submit sends, interrupts, approvals and answers to an online Mac. It cannot execute work on a sleeping Mac, and Tailscale does not change that.

   Browser-only pending delivery is weaker than Zeron’s accepted durable command rows. Close or suspend the originating phone before the Mac returns, and no hub process continues delivery. Another device also cannot inspect that pending send.

   A hub queue is optional only if the product explicitly accepts that limitation. Otherwise it needs durable receipts, same-ID forwarding, retries and reconciliation. A queued command must remain bound to its original environment; never silently execute it on the VPS.

3. **SSE is proxyable, but “do not buffer” is insufficient specification.**

   Preserve the raw stream: `id`, `data`, event names, heartbeat comments, `resync_required`, query parameters and `Last-Event-ID`. Keep cursors independent per environment. Do not merge streams while preserving their bare numeric IDs: sequence `42` on the Mac is unrelated to sequence `42` on the VPS.

   Zenro sends heartbeats every 15 seconds and its client watchdog expires after 45 seconds. Every proxy layer must flush them promptly, propagate backpressure with bounded memory, and cancel upstream work when the browser disconnects. Upstream EOF must close downstream promptly.

   Add a response-header deadline as well as a connection timeout. “No total SSE timeout” should allow a healthy long-lived stream, not an indefinitely stalled handshake. These requirements come directly from [server SSE](/Users/zainzafar/projects/fun/zenro/crates/server/src/http/event-stream.rs:23) and [client SSE](/Users/zainzafar/projects/fun/zenro/apps/web/src/api/event-stream.ts:77).

4. **Replay needs generation and identity handling, not just header forwarding.**

   Fix the browser’s missing generation parameter. Currently, forwarding `Last-Event-ID` perfectly still leaves the idle-restored-journal gap identified above.

   Pin each peer mapping to the environment identity returned during enrollment. If an address starts serving another environment, fail closed before mutations. `expected_environment_id` protects command submission when supplied; it does not protect every clone, publish, settings or removal request.

   Introduce an explicit peer environment constructor. Do not feed same-origin proxy paths through the current origin-only pairing parser. Keep transport URL, stable peer identity, server environment ID, cache namespace and authorization identity distinct.

5. **Retries are safe for command submissions, not every `/v1` mutation.**

   Preserve command bodies and IDs exactly after uncertain transport outcomes. Do not automatically replay clone, publish or other mutations merely because the proxy timed out.

   Likewise, keep durable `dispatch_unknown` distinct from a lost HTTP response. The former requires reconciliation; forwarding it repeatedly does not establish whether an agent already acted.

   The blanket 30-second POST budget would truncate legitimate existing Git operations. Use operation-appropriate deadlines and preserve the upstream error contract. Define `peer_unreachable` explicitly rather than relying on malformed error bodies becoming “unknown.”

6. **Auth is substantial work, not merely a header swap.**

   The current Mac cannot mint a separately revocable hub credential. Either the VPS holds the Mac’s existing master token, or Mac-side credential issuance must be implemented.

   Authenticate the browser before selecting a peer. Keep upstream tokens out of peer-list responses, redirects and logs. Treat configured destinations as an allowlist; prevent arbitrary destinations, path traversal and recursive/self-proxy routes.

   Distinguish hub authentication failure from an expired/revoked upstream credential. Blindly forwarding a Mac’s 401 can make the browser treat its valid hub login as invalid; today unauthorized handling can also clear every environment’s cached snapshots.

   Tailscale ACLs constrain network reachability. They do not replace device revocation or application authorization. The hub remains a trusted plaintext and credential boundary.

7. **Zeron supplies product behavior the proposal currently omits.**

   The useful missing capabilities are:

   - A durable shared catalog independent of execution-host availability.
   - Locally replicated chat content for previously hydrated conversations.
   - Accepted commands that survive sender suspension and later host reconnection.
   - Durable host discovery, delivery reconciliation and acknowledgement.
   - Cross-device pins, sections and seen state.
   - Push notifications when background clients cannot maintain a stream.
   - Existing remote files, terminals, attachments, previews and provider-login routing.

   Zenro need not copy Zeron’s implementation for any of these. But a proxy only exposes capabilities Zenro already has; it does not create remote terminals, file transfer, preview routing or notification delivery.

8. **Transcript continuation should be presented as a new conversation.**

   The proposed branch/transcript/handoff approach is reasonable, but it does not move a live native agent session. Define handling for uncommitted files, untracked files, attachments, references, pending commands and an active source run. Do not archive the source until target creation and handoff succeed.

   Zeron’s `SetChatHost` has the same fundamental limitation, and its comment acknowledges that it is unfinished migration plumbing.

My judgment is **GO for the hub architecture after revising the design; NO-GO for the “existing plumbing works unchanged” claim**. The minimum complete design needs explicit peer identity/auth, repaired cache isolation, correct SSE generation/replay behavior, operation-specific failure handling, and a decision on durable catalog and pending delivery.

Verification included source traces, live read-only GitHub evidence, official platform documentation and a focused in-memory execution of Zenro’s cache functions. No Zeron code, builds, full test suites, live agents, proxy deployment or outage scenarios were run. **Confidence: 97% overall; production billing and incidents remain source-reported evidence.**

🟢 Complete claim audit and design critique delivered; both checkouts preserved.

