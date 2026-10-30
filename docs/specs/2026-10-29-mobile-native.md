# Mobile native: iOS and Android on a Rust core

2026-10-29. Build spec, in build: phases 0–2 built (phase 2 needs S15 on a real phone and T1 before it counts as done) (decision 58). Replaces the Phase 2 note (M12) in [mobile-apps](2026-10-29-mobile-apps.md): the phones get native apps now, not after the Tauri shells ship. Sources: Zeron (`zeronsh/comet`, MIT, © 2026 Wing; paths below are from its repo root, line counts from the clone of 2026-10-29), Markhor main @b14c4e21. Markhor paths are repo-relative. Look and feel: [desktop-deck](2026-10-29-desktop-deck.md) (R4). Code rules: `ENGINEERING.md`.

## Goal

Pair a phone once, see which agents need you, read the real command and approve or deny it, answer a question, stop a run, read the chat as it streams, and send, steer or queue a message with a photo. It must scroll at 60 fps, open in under 1.5 s, look like Markhor's R4 and not like Zeron, and never approve anything you cannot see.

## The split

Zeron's rule, kept: **Rust decides what to show; Swift and Kotlin paint, scroll and handle gestures.** Zeron's data layer is not kept: it syncs Loro documents with its edge (`crates/client`, 16,351 lines). Markhor speaks HTTP and SSE to its own server, and its behaviour already lives in `apps/web`. So the core is a **port of Markhor's web logic to Rust**, wrapped in **Zeron's UniFFI structure**, with native shells that borrow Zeron's screen structure and wear R4.

## Architecture

**A1 (Must). One core crate.** `crates/mobile-core`, package `markhor-mobile`, lib `markhor_mobile`, `crate-type = ["lib", "staticlib", "cdylib"]`, UniFFI 0.32 proc-macros only (no UDL), namespace `markhor_core`, plus a `uniffi-bindgen` bin behind a `bindgen` feature. Why: Zeron's setup (`crates/mobile/Cargo.toml`, `uniffi.toml`) already builds for both OSes; proc-macros keep one source of truth. Joins the main workspace (`crates/*`), so `cargo clippy -D warnings` and the unwrap/expect deny lints apply. Cargo profiles `mobile` and `mobile-dist` copied from Zeron's root `Cargo.toml` (always optimised; thin LTO for release).

**A2 (Must). The core owns these, each a folder of ≤200-line kebab-case files (`#[path]` as in `crates/contract`).** Why port the web and not Zeron: the web fold is the tested definition of Markhor's behaviour; Zeron's data model is another product's.

| Folder | Owns | Ported from |
|---|---|---|
| `pair/` | parse `https://host/#pair=code` and `markhor://pair?link=…`, secure-server policy, `POST /v1/pair`, probe storage before claiming | `apps/desktop/src-tauri/src/mobile/pair-link.rs` (124), `mobile-policy.rs` (116), `pair-claim.rs` (113), `pair-record.rs` (37) |
| `wire/` | one reqwest client (rustls, webpki roots, 15 s timeout), Bearer auth, `Accept: application/json; markhor-worktrees=1; markhor-summary=1`, `ApiResult` = ok / rejected (status, error, retry-after) / unknown, same-command-id retry | `apps/web/src/api/http-call.ts` (170), `idempotent-retry.ts` (53) |
| `stream/` | one `/v1/events` SSE per server, `Accept: text/event-stream; markhor-worktrees=1`, `Last-Event-ID` resume, 45 s heartbeat watchdog, backoff, `resync_required` and journal-generation change → refetch, 401 → unpaired | `sse-parser.ts` (82), `sse-reconnect.ts` (146), `event-stream.ts` (91), `retry-backoff.ts` (7) |
| `inbox/` | conversation list + event folds, status (queued/working/needs you/done/failed/stopped/idle), steps fraction from todos, inbox order, card view models | `status/chat-status.ts` (68), `deck/deck-model.ts` (115), `deck-next-up.ts` (69), `deck-ask.ts` (25) |
| `chat/` | block pages (`GET …/blocks?before=`), the event fold, tool groups, rows with stable keys, composer rules (can send / steer / queue / stop), outbox | `transcript/transcript-store.ts` (200), `transcript-fold*.ts` (~690), `tool-groups.ts` (34), `tool-summary.ts` (129), `send/send-outbox.ts`, `steer/steer-gate.ts` |
| `rich/` | markdown → rich blocks (paragraph, heading, list, code, quote, table, rule) with inline spans; streaming mend; reparse only from the last top-level block | pulldown-cmark directly; mend from `markdown/markdown-mend*.ts` (511); reparse idea from Zeron `crates/markdown/src/parser.rs` |
| `usage/` | `/v1/usage/limits`, island view model | `usage/usage-island-model.ts` (89) |
| `cache/` | per-server JSON snapshots: last list + seq, last 100 blocks of the 30 most recent chats, pending sends | new, ~150 lines |
| `ffi/` | `MarkhorClient` object, `ChatHandle` object, `ClientListener` and `CredentialVault` foreign traits, `CoreError` enum, `core_version()` | structure from Zeron `crates/mobile/src/client_ffi/mod.rs` (692) |

**A3 (Must). Contract types in, view models out.** The core depends on `markhor-contract` and decodes with its serde types; native never sees contract JSON. FFI records are view models (`InboxCard`, `ChatRow`, `ApprovalDetail`, `ComposerState`, `UsageIsland`). Why: `crates/contract` is integrator-owned, so no UniFFI derives go there, and native should paint, not interpret. An event whose `type` the core does not know is skipped (cursor advances) and sets a "server is newer than this app" banner; a known type that fails to decode triggers a resync, as the web does.

**A4 (Must). Threading.** The core owns one tokio runtime. Requests are UniFFI `async` (Swift `async`, Kotlin `suspend`). Changes reach native through `ClientListener.on_change(scope)`, coalesced to one call per 16 ms; native hops to the main thread and pulls a snapshot. Chat rows come as deltas (`rows_since(revision)` → inserted, updated, removed keys) so the list reconfigures only the streaming tail. Why: Zeron's coalesced listener (`client_ffi/mod.rs:33`) is the pattern that removed its per-token re-render.

**A5 (Must). Lifecycle.** `resume()` on foreground reopens SSE from the last seq within 1 s with no spinner flash; `suspend()` on background closes it (no socket while suspended). A send in flight finishes: iOS `beginBackgroundTask`, Android a short foreground service (Zeron `core/DeliveryService.kt`, 98).

**A6 (Must). Cache.** Cold start paints the cached inbox and last open chat, marked "updating", then the live list replaces it. Cached approvals and questions are display-only until this connection confirms them pending. Pending sends persist and retry with the same `command_id` after a kill. iOS Caches dir, Android `noBackupFilesDir`. Why JSON and not SQLite: read whole at start, no queries.

#### Send recovery (A6)

The server is the record of every command it has acknowledged and now owns the recovery steps; the phone keeps only what the server has not, and never makes a recovery decision on its own.

1. **Server truth.** A row for an acknowledged command takes its state only from server blocks and events, or from the receipt's status in the acknowledgement while the row has not arrived (a replayed `dispatch_unknown` or failed command shows its actions at once). The phone keeps no local marks about it.
2. **Outbox.** Holds only unacknowledged commands: command, origin, `pairing_id`, state (`Deliver`: auto-retried with the same id; `Held`: attempts ended or the user stopped it, never sent automatically), an attempt token and the attachment names for the pending row. Every record carries its `pairing_id`; there is no record without one. No cap-based eviction: past 200 records a new send is refused with an error. A saved-sends file that cannot be read shows a visible reason, blocks sending in the composer and is kept.
3. **Discard is Abandon.** Discarding a `Held` record calls `POST /v1/conversations/{id}/commands/{cid}/abandon`. The server, in the same write that orders it against a submit, either answers `exists` with the command's status (the record becomes server-tracked and its row comes from the server) or tombstones the id and answers `abandoned` (any later submit of that id gets `command_id_conflict` and creates nothing). The record then goes by compare-and-delete on its attempt token; only a delete that matched removes the row, otherwise the record is re-read and its row kept with an error. A request that fails keeps the record and says "Could not check. Try again."
4. **Send again and Retry are server calls.** "Send again" (after `dispatch_unknown`) and "Retry" (after a failed run) call `POST /v1/commands/{cid}/send-again`. In one transaction the server cancels an unknown original, carries its files, resumes the chat's queue pause only if it is the one that original's run end wrote and no run has ended since (the newest `run.ended` of the chat is the original's); a pause that belongs to anything else stays and submits the new command under an id derived from the original (`markhor-send-again` or `markhor-retry-failed`); repeats, concurrent calls and other clients get the same new id. The web's Retry of a failed or interrupted turn submits under the same derived id (`markhor-retry-failed`, hashed by a small pure SHA-256 because plain-HTTP pages have no WebCrypto, and pinned by a shared known-answer test), then resumes the chat's queue so the replacement is not left behind the run-failed pause; a send-again for an id the server already holds also resumes a run-failed or run-interrupted pause, so whichever of web and phone lands first wins and the other gets a replay or `command_id_conflict`; a failed turn with files goes through this endpoint instead of being refused. A steer is never sent again (the server says "send a new message instead"), and a Cancel after a Send again is refused, not reported done. The phone shows the returned command as a server-tracked row and submits nothing itself.
5. **Actions.** Unacknowledged: "Sending…" with Stop; `Held`: "Not confirmed" with Retry (same id) and Discard. Server `dispatch_unknown` ("May have run"): Mark done, Cancel, or Send again. Failed run ("Run failed") or interrupted run ("Run interrupted"): Retry. `cancelled`: plain "Cancelled". Errors return to the caller and are shown; nothing is resolved in the background.
6. **One delivery worker per pairing.** It walks `Deliver` records serially. Before every attempt, under the outbox lock, it checks the record is still `Deliver`, its token, and that origin, `pairing_id` and pairing generation match the session's current values, read before the outbox lock and revalidated against the same generation after it (no code takes the session lock while holding the outbox lock). Stop and Discard take the same lock. A reconnect wakes the worker; one that arrives while it is mid-attempts earns the record one more round before it is held (the wake check and the move to `Held` share one lock, so a wake lands before both or after both).
7. **Pairing identity.** Each claim creates a random `pairing_id` kept in the vault record. Every claim, including one over a live pairing to the same origin, first closes send admission (the pairing generation moves before anything is wiped, so a send now is refused) and then wipes the previous pairing's data (drafts, caches, temp files, in-memory chat state) under the pairing lock; a claim to another origin also wipes the outbox; a claim to the same origin keeps its unsent text, moved to `Held` for the user to decide (never sent on its own), and keeps the pairing's `pairing_id` so the records need no rewrite. The new pairing record overwrites the old one in a single vault write and the vault is never cleared first, so a crash at any point leaves the old pairing with its outbox or the new pairing with its outbox. A failed wipe fails the claim ("Could not clear the previous pairing's data on this phone.") and the old pairing stays. A record whose `pairing_id` is not the current one is never delivered or shown. Send admission is decided under the outbox lock: the outbox is open for one `pairing_id` at a time, closed from the start of a claim until the new pairing is current, and a send reads its `pairing_id` and admission generation as one value, so a send lands under the pairing that is current when it is admitted or is refused (a chat opened during a claim included).
8. **Unpair and 401.** Under the pairing lock: an explicit unpair writes and fsyncs `wipe-owed.json` before the pairing drops, and if that fails it keeps the pairing and returns the error; a 401 still drops the token and, when the marker cannot be written, remembers the owed wipe in memory (a later claim wipes first regardless). The vault record is cleared first, before any cache wipe, and overwritten with an empty record when clearing fails; loading a saved pairing refuses (and pays the wipe) while a wipe is owed, so a restart never adopts a token whose pairing ended. The wipe runs in line, the marker goes only after every step worked, and failure is surfaced. If the marker, the vault clear and the overwrite all fail, nothing durable can be written: this process drops the token and refuses to reload it, but after a kill the old record can load again; the server has revoked it, so its first request gets a 401 and the same wipe runs again.
9. **Identity snapshots.** Server calls and results (tool detail, attachments, resolve, send again, discard, downloads) capture transport, token, origin and generation as one value and drop the result if it changed. A download stops at its next chunk when the pairing ends and its part file is deleted.

10. **One rule for pairing state (mobile-core).** (A) One lock order everywhere: pairing lock, then session lock, then outbox lock; nothing takes the session lock while holding the outbox lock, so the delivery worker reads a `View` of the pairing before it scans the outbox and checks `view_is_current` after. (B) Two identities: `pairing_id` is stable across a same-origin re-pair and names held sends; the in-memory credential generation (the session `epoch`, bumped by every claim, unpair, wipe and attach) names the credential, and every client, stream, background task and response handler carries the one it started with. (C) Every pairing change (claim, unpair, 401 wipe, resume's load and attach, the vault preflight) runs inside the pairing lock, reads the generation first and checks it again before it writes anything or opens admission; a stale one does nothing and logs the fixed class `stale_generation`. A new-chat reclaim also carries the outbox admission generation, and a create answered for a pairing that has ended is treated as stale: it never deletes the intent. Web Retry sends `retry_of` (the failed command) with the derived id and the server resumes in the same accept; the web never calls resume itself.

**A7 (Must). What stays native.** Keychain/Keystore, every screen, lists, scrolling, text measuring and painting (TextKit 2, Compose text), images, keyboard, haptics, notifications, photo picker, deep links, fonts, lifecycle.

**A8 (Must). No analytic layout in v1.** Rows carry rich spans; UIKit and Compose self-size them. Why: Zeron's engine is `crates/text` (4,221) + `crates/markdown` (5,062) + `crates/mobile/src/layout` (6,666) with files up to 1,435 lines; rewriting it to 200-line files is weeks. A self-sizing list that reconfigures only the tail row holds 600 turns. If the real-device hitch gate (S15) fails, port Zeron's layout as phase 5, not before.

**A9 (Must). Platforms.** iOS 17+, UIKit shell and lists, SwiftUI only for sheets (pair, pickers, usage, settings); why: Zeron moved off SwiftUI cells for scroll speed, sheets don't scroll-stream. Android minSdk 26, targetSdk 36, Jetpack Compose, Material 3 components only for sheets, fields and ripples, all colours from R4.

**A10 (Must). Layout and names.** `apps/ios/Markhor.xcodeproj` (Xcode 16+ synchronized folders, no XcodeGen: new files need no pbxproj edit), feature folders `Markhor/Pair`, `Deck`, `Chat`, `Composer`, `Ask`, `Usage`, `Design`, `App`. `apps/android` (Gradle Kotlin DSL), package `local.markhor.mobile` with sub-packages `pair`, `deck`, `chat`, `composer`, `ask`, `usage`, `design`, `app`. **Naming:** Rust and scripts kebab-case; Swift and Kotlin use their platform convention, UpperCamelCase file per main type with the domain first (`DeckCardCell.swift`, `ChatRowList.kt`). 200 lines max in every language. UniFFI bindings are generated each build into git-ignored `apps/ios/Markhor/Generated/` and `apps/android/app/build/generated/`, never committed or edited.

**A11 (Must). Build scripts.** `scripts/ios/build-core.sh` and `scripts/android/build-core.sh`, rewritten from Zeron's: cargo in a clean env (Xcode's SDK vars break host build scripts), profile by configuration, skip flag (`MARKHOR_SKIP_CORE=1`, `-PmarkhorSkipCore`), ABIs `arm64-v8a x86_64`. No C++ in the core, so no `libc++_shared.so`. rustls + webpki roots means the Android OpenSSL and NDK `ar`/`ranlib` workaround in `docs/android.md` goes away.

## Zeron map

**borrow** = take the structure, rewrite it in Markhor's files and words, keep the notice (LC1); **idea** = learn from it, write fresh; **skip** = not needed. Paths: Rust from the repo root, iOS under `apps/ios/Zeron/`, Android under `apps/android/app/src/main/java/sh/zeron/android/`. Lines are Zeron's.

| Zeron | Lines | Verdict | Why |
|---|---|---|---|
| `crates/mobile/Cargo.toml`, `uniffi.toml`, `src/lib.rs`, `src/bin/uniffi-bindgen.rs`; `scripts/ios/build-core.sh`, `scripts/android/build-core.sh` | 23+3, 70, 60 | borrow | Proven UniFFI crate shape, Kotlin renames, version handshake, clean-env cargo, skip flags |
| `crates/mobile/src/client_ffi/mod.rs` | 692 | borrow | Client object, foreign listener, runtime hop |
| `client_ffi/session.rs`, `types.rs`, `providers.rs` | 648, 1,103, 296 | idea | Per-chat handle and usage-window shapes; records and rules are Markhor's own |
| `crates/mobile/src/layout/*` (mod, rows, tools, markdown, display, style, file_icons, tests) | 6,666 | idea | One row per top-level block, tool group or user message, stable keys; no display lists (A8) |
| `crates/markdown` (`parser.rs`, `mend.rs`) | 5,062 | idea | Incremental reparse; mend follows Markhor's web for parity |
| `crates/client`, `crates/text`, `crates/syntax` | 16,351, 4,221, 1,483 | skip | Loro/edge sync (Markhor is HTTP+SSE); native text measures; tree-sitter costs size |
| `client_ffi/cloud.rs`, `voice.rs`, `companions.rs`; `src/terminal/*`, `src/visual/*`, `orb.rs`, `caption.rs`, `wallpaper.rs` | 504, 552, 100, 1,292, 4,337, 192, 94, 283 | skip | Cloud billing, voice, companions, terminal, Luau visuals and Zeron's look are not v1 |
| `scripts/android/svg2vd.py`, `gen-icons.sh` | small | idea | One-time vector conversion of marks and icons |
| iOS `App/AppDelegate.swift`, `SceneDelegate.swift`, `AppModel.swift` | 30, 198, 927 | borrow | Scene, deep links, lifecycle; client owner that hops the listener to main (split into ~5 files) |
| iOS `Threads/SessionListController.swift`, `SessionCell.swift` | 713, 307 | borrow | Diffable list and cell reuse → inbox; visuals are R4 |
| iOS `Session/SessionViewController.swift`, `Composer/ComposerBar.swift` | 1,079, 677 | borrow | Chat screen and send/queue/steer/stop with keyboard tracking (split; no glass capsule) |
| iOS `Composer/QuestionPanel.swift`, `AttachmentPicker.swift`, `Transcript/ToolViews.swift`, `FrameRelay.swift`, `ImageViewer.swift`, `Design/Toast.swift`, `Debug/Signposts.swift` | 370, 123, 341, 27, 75, 122, 27 | borrow | Questions, PHPicker staging, tool disclosure, display-link coalescing, image zoom, toasts, signposts |
| iOS `App/PushNotifications.swift`, `Shell/SplitRootController.swift` | 194, 483 | borrow (phase 3–4) | Push permission, token, quiet while open, open on tap; iPad split |
| iOS `Transcript/TranscriptListView.swift`, `Debug/TranscriptLabViewController.swift`, `ZeronUITests/SessionFlowTests.swift` | 834, 297, 850 | idea | Tail follow, anchor on prepend, prefetch; a 600-turn lab; flows against a local server with `crates/adapter-fake` |
| iOS `Session/ModelPickerViewController.swift`, `NewSessionViewController.swift`, `CoreSessionSource.swift`, `Shell/MoreViewController.swift`, `SignInViewController.swift`, `Design/Palette.swift`, `BrandMarks.swift` | 847, 636, 424, 320, 171, 121, 403 | idea | Pickers, new chat, settings and pair written fresh; role-keyed colours; marks from Markhor's own paths |
| iOS `ZeronLiveActivity/*`, `ZeronShared/VoiceActivity.swift` | 269, 69 | idea (phase 4) | Attributes and App Intents shape; ours shows running agents |
| iOS `Transcript/RowModel.swift`, `RowView.swift`, `VisualView.swift`, `Design/StatusGlyph.swift`, `Glass.swift`, `Wallpaper.swift`, `EdgeFade.swift`, `Shell/MainTabController.swift`, `Core/Fonts.swift`, `Composer/Mentions.swift`, `Session/DraftHandoff.swift`, `Threads/NewProjectViewController.swift` | 282, 575, 525, 257, 52, 355, 119, 230, 148, 105, 213, 175 | skip | Display-list painter we don't make; Zeron's glyphs, glass and tab bar; Plex via `UIAppFonts` |
| iOS `Companions/*`, `Voice/*`, `Cloud/*` | ~2,400, 1,768, 3,701 | skip | Not v1; Markhor is self-hosted |
| Android `MainActivity.kt`, `ZeronApplication.kt`, `apps/android/app/build.gradle.kts`, `core/AppModel.kt` | small, 138, 743 | borrow | Activity, `buildCore` task, client owner republishing as `StateFlow` (split) |
| Android `ui/SessionsScreen.kt`, `SessionScreen.kt`, `Composer.kt`, `ComposerParts.kt`, `ComposerSurface.kt`, `ComposerModel.kt` | 709, 513, 525, 336, 198, 128 | borrow | Inbox, chat and composer structure |
| Android `ui/QuestionPanel.kt`, `ImageViewer.kt`, `core/DeliveryService.kt`, `core/Drafts.kt` | 220, 148, 98, 20 | borrow | Questions, image zoom, send survives leaving the app, per-chat drafts |
| Android `transcript/Transcript.kt`, `TranscriptState.kt`, `Widgets.kt`, `design/Theme.kt`, `Palette.kt`, `ui/ModelPicker.kt`, `ZeronRoot.kt`, `SettingsScreen.kt`, `TabletShell.kt` | 393, 239, 403, 201, 89, 452, 560, 357, 241 | idea | Anchoring and follow tail over `LazyColumn`; theme without Expressive or dynamic colour; tablet via `ListDetailPaneScaffold` |
| Android `core/CredentialStore.kt` | 107 | skip | Markhor's reviewed `SecretVault.kt` instead (T2) |
| Android `transcript/RowModel.kt`, `Visual.kt`, `ui/Expressive.kt`, onboarding, cloud, billing, providers, accounts, GitHub, terminal, subagent, companions, `voice/*`, `core/Fonts.kt`, `Wallpaper.kt` | ~6,500 | skip | Display-list painter, Zeron's look, cloud, or Later |

## Screens (v1)

**S1 (Must). Pair.** Paste the link, open `markhor://pair?link=…`, or scan its QR: iOS uses VisionKit's `DataScannerViewController`; Android uses Google's code scanner without camera permission, with paste as fallback. Shows the server origin and asks "Pair this phone with mac.tail.ts.net?" before claiming; a scan or deep link never claims alone. One server per install in v1; the hub's peers (Mac and VPS) are reached through `/v1/peers/{id}/v1/…` (phase 3). User agent `Markhor/<version> (iPhone; iOS 18)` or `(Android; Mobile)` so `crates/server/src/access/device-kind.rs` names it.

**S2 (Must). Inbox (the phone's Deck).** One list, ordered for triage: Needs you (oldest wait first), Failed, Working, Done unread, then the rest; Shelf behind a header pill. Why not desktop slots: slots are per-device order for ⌘1–⌘6; a phone triages. Card = desktop D1's three lines: project mark and name with time; title; status ring with its word, steps bar, agent mark. Needs you cards show the ask's summary line and **Review** (never Allow on the card). Failed shows the reason (`last_run_outcome.reason`), Done shows `+added −removed` when known. Swipe: Shelve, Mark seen. Long-press = peek (context-menu preview / bottom sheet): last exchange and the ask. Pull to refresh refetches the list. Header: usage island pill, connection dot (connected / reconnecting / offline), settings.

**S3 (Must). Approval sheet.** Tool name, the full summary in Plex Mono, scrollable, wrapped, never truncated; chat and project above. Allow is enabled only when (a) the whole summary is on screen once (scrolled to end or fits), (b) the approval is pending in this live connection, and (c) the summary is under 4,093 bytes — the server cuts at 4,096 (`PREVIEW_LIMIT`, `crates/server/src/run/run-tools.rs:15`), so a summary at the cap may be cut and the sheet says "Too long to check on the phone; open it on the Mac" with Deny only. Deny is always available. Contract ask: `summary_truncated` and a detail blob id on approvals, so (c) can go.

**S4 (Must). Question sheet.** Each `AgentQuestion` with its options, multi-select where allowed, an Other field; Answer and Skip map to `QuestionAction`. Borrowed from Zeron `QuestionPanel`, styled R4.

**S5 (Must). Chat.** Header: back, `project › title`, status ring, context ring %, agent mark; Stop when running. Transcript: virtualized (UICollectionView list / `LazyColumn`), newest at the bottom, follows the tail unless you scrolled up ("↓ new" pill), keeps position when older pages load (`before=`). Rows: user (bubble, attachments, queued/sent state), assistant (rich text), reasoning (collapsed, one line), tool group (one line per tool with its summary; tap opens input and output, output from `/v1/blobs/{id}` on demand), approval and question (inline card that opens S3/S4), run end, notice, compaction, fork seam, agent switch. Streaming: tail row updates at most once per frame; mended markdown so styling does not flicker. Links open in the system browser sheet; `markhor://chat/<id>` routes in-app. Long-press a message: Copy.

**S6 (Must). Composer.** Multiline field, attach (photos and files; upload first, send carries ids), send. While a run is going: Queue (default), Steer when the agent supports it (`steer-gate.ts` rules), Stop (`interrupt` with `expected_run_id`). Queued messages show above the field with Remove and Send now. Quick chips: `Yes, …` (prefills "Yes, "), Continue. Draft per chat survives leaving and relaunch. Every send has a fresh UUID v7 `command_id` reused on retry.

**S7 (Must). Agent, model, mode.** Footer chips open sheets: model (`/v1/models?harness=`), effort, permission mode, plan; applied with `POST …/settings`. Agent is shown, not switched, in v1.

**S8 (Must). Usage.** Island pill in the inbox header (agent mark, 5-hour %, reset time); tap opens a sheet: 5-hour, Claude week, Codex week, this chat's context. Flat black pill in every theme.

**S9 (Must). Settings.** Theme (System → Night/Paper, Dusk), roundness, haptics on/off, server and device name, Unpair (deletes the vault record and cache), licences (LC2), app and core version.

**S10 (Should, phase 3). iPad and tablet.** Two columns: inbox and chat (iPad `UISplitViewController`, Android `ListDetailPaneScaffold`) at ≥700 pt/dp. Cheap because both screens already exist. **Built:** iOS `RootViewController` is a `UISplitViewController` (double column) whose width class is forced to regular from 700 pt; the primary column is the inbox, the secondary the open chat or a quiet "Pick a chat"; compact shows the existing stack, and a layout switch rebuilds the open chat in the other container. Android shows a 380 dp inbox beside the chat from 700 dp (a plain `Row`: `ListDetailPaneScaffold` needs the adaptive library, which is not in the project, so no dependency was added). The open chat's card gets an accent border; the chat's back button is hidden while two columns show. Deep links and New chat go through the same open-chat path in both layouts.

**S11 (Should, phase 3). Coming back.** After 30+ minutes away, an "Away 2h 14m · 6 changed" row tops the inbox with Catch up (walks changed chats, most urgent first); same rules as desktop A1. **Built:** the core remembers when and what the chats looked like at `suspend()` (also in a small cache file, so a killed app still knows); `resume()` after 30+ minutes opens an away window and `InboxSnapshot.away` (`AwaySummary`: label like "2h 14m", needs-you and failed counts, `stops` most urgent first: asked, failed, finished, reported, back from shelf, newest first within a reason) is computed from the web rules (`away-changes.ts`, `away-reason.ts`). Apps render the row and walk `stops`: Catch up opens the first chat under a bar (position, reason tag, Next, Done); the last Next or Done calls `dismissAway()`. No row when nothing changed. `demoAway(minutes)` exists for screenshots only. **S12 (Should, phase 3). New chat.** Project, agent, first message. Projects come from `/v1/projects`. **Built:** inbox header plus button opens a sheet with the project picker (most recent activity first, "No project" for the server's scratch folder), agent chips (shown from two agents up; the server's first agent is the default, a project's own default agent is preselected on pick) and the first message. Core `projects()`, `agents()`, `createChat(project, agent, text, attachmentIds)`: the web creates a conversation (idempotent by a client id) and sends from the chat, so the core creates it with retries and then saves the first message to the outbox under one command id; a failure after the create leaves the normal "Not confirmed" row with Retry and Discard in the new chat, and the same request typed again reuses both ids. Not built: attach in the sheet (the server's upload route needs an existing conversation) and ACP agents (they need an agent name).

**S13 (Should, phase 3). Background check without push.** iOS `BGAppRefreshTask`, Android WorkManager (15 min): fetch the list, post a local notification for a new needs-you or failed chat (no chat title, no message text). iOS decides when it runs, often 15–60 min, so this is a stopgap until push. **Built:** core `backgroundCheck()` does one conversation-list request (no stream, no cache write) and returns `AttentionAlert` (id, failed, key, pairing id) for needs-you or failed chats not told before. A key is the ask's own id (else the output seq), never a timestamp, so a rename does not re-notify. Told keys are saved per durable pairing id, only after the platform accepts the notice (`confirmTold`); a missing baseline is seeded silently from a loaded list, and the app seeds it on leaving only from a server-loaded list. Every client over one cache folder shares one pairing lock and vault gate, and a 401 wipes only the pairing it came from, so a late check cannot touch a newer pairing. iOS: `BGAppRefreshTask` `local.markhor.mobile.refresh` (Info.plist, `fetch` background mode), requested for 15 minutes only when paired and entering background, cancelled on foreground, not re-requested after an unpaired run. Android: WorkManager periodic 15 minutes with a 15 minute initial delay (androidx.work 2.12.0, network required), queued on stop only when paired, cancelled on start, unpair and pairing change. The notice is the fixed title Markhor and a generic body (A chat needs you, A chat failed); the chat title is derived from the first message so it never appears. Tap opens `markhor://chat/<id>?p=<pairing id>` and is ignored for any other pairing; pending and delivered notices and the catch-up walk are dropped when the pairing changes. Permission is asked on the first return after leaving with a chat running, shelved running chats included (a prompt cannot show while backgrounded). Not verified: a real BGTaskScheduler or WorkManager run (iOS decides timing; not run on a device).


**S14 (Later, phase 4+).** Push with actions (APNs/FCM through a relay, M3 of the earlier spec; actions are Open and Deny only, never Allow, since a payload carries no command text), running-agent Live Activity and Android ongoing notification, share extension and SEND intent, widgets, voice, terminal.

**S15 (Must). Speed gates**, run on a real phone: cold start to cached inbox ≤1.0 s, to live ≤1.5 s; warm resume to live ≤300 ms; a 600-turn chat scrolls with no frame over 32 ms, idle and while streaming (Instruments hitches, Android JankStats); first token to paint ≤50 ms after its SSE record. iOS download ≤25 MB.

## Look and feel

**L1 (Must). Tokens are generated, not copied.** `scripts/mobile/gen-tokens.ts` (run with `node --experimental-strip-types`) reads `apps/web/src/theme/theme-named.ts` and `theme-builtins.ts` and writes `apps/ios/Markhor/Design/R4Tokens.swift` and `apps/android/app/src/main/java/local/markhor/mobile/design/R4Tokens.kt` (roles: ground, panel, card, raised, line, strong line, text, muted, faint, accent, working, needs you, done, failed, project colours; radius sets for Sharp/Soft/Round). `pnpm check` fails when they drift. Why: one source, three apps.

**L2 (Must). Type.** IBM Plex Sans 400/500/600 and Plex Mono 400/500 bundled (OFL). Body 16/24 on phone (desktop 14 is too small for touch), cards 15, meta 13. Mono for counts, times, branches, code, commands. Scales with Dynamic Type (`UIFontMetrics`) and Android `sp`.

**L3 (Must). Status rings.** Native ports of `apps/web/src/status/status-ring.tsx`: 16 px viewBox at 16 pt on cards, CAShapeLayer / Compose `Canvas`. Queued grey ring; Working blue ring with the steps pie (dash = fraction × 15.71); no-plan dashed ring turning (off under Reduce Motion); Needs you amber ring with dot; Done green check, Failed red ×, Stopped grey dash; Shelved dotted. Pills are quiet: ring plus word, no fill.

**L4 (Must). Agent marks.** The four marks from `apps/web/src/harness/harness-mark.tsx` exported once as vector assets (Xcode SVG with preserved vector data, Android VectorDrawable). Never text names on cards.

**L5 (Must). Icons.** A ~20-icon lucide subset (ISC) as vector assets, matching desktop. Not SF Symbols or Material Symbols, so Markhor looks like Markhor on both.

**L6 (Must). Surfaces.** Flat panels with 1 px lines, no blur, glass, wallpaper, gradients or glows (desktop T4). Accent marks the open chat, progress, links and the current step; buttons are never accent; primary = text colour on ground. One navigation stack (Inbox → Chat), no tab bar. Sheets for everything else. Status bar and Android nav bar take the ground colour.

**L7 (Must). Haptics.** Send: light impact. Allow: success. Deny: rigid. A new needs-you while the app is open: warning, once per ask. Picker and swipe: selection tick. Stop: medium. Android `performHapticFeedback` (CONFIRM, REJECT, CLOCK_TICK). Honour the system setting and S9.

**L8 (Must). Motion.** 150 ms cross-fades for status changes, no springs, no shape morphing; Reduce Motion stops the ring turn and fades.

**L9. What makes it not Zeron.** Zeron is Liquid Glass capsules, wallpaper heroes, Geist, a violet accent, cell-grid spinners, a tab bar and Material 3 Expressive with dynamic colour. Markhor is flat R4 panels, Plex, Night/Dusk/Paper, Linear-style rings, quiet pills, the Deck triage order, a single stack, and lucide icons. Different structure under the same "Rust decides, native paints" rule.

## Tauri mobile shells

**T1 (Must). Freeze, then drop.** No new work in `apps/desktop/src-tauri/src/mobile/`. When phase 2 passes S15 on both phones, delete the mobile code (`src/mobile/*`, 2,103 lines), `plugins/markhor-android`, `Info.ios.plist`, `tauri.ios.conf.json`, `tauri.android.conf.json`, the mobile target dependencies, and `docs/android.md`'s shell sections. Why: two phone apps double every fix; the shells exist only until native is better.

**T2 (Must). Reuse the pairing code.** Port `pair-link.rs`, `mobile-policy.rs`, `pair-claim.rs`, `pair-record.rs` into `crates/mobile-core/src/pair/` (swap `tauri::Url` for `url`). Move `SecretVault.kt`, `VaultFailure.kt` and `VaultFailureTest.kt` (Keystore AES-GCM, permanent vs transient failures) into `apps/android/…/pair/` unchanged in behaviour. Port `pair-keychain.rs` to Swift Keychain Services. Both sit behind the core's `CredentialVault` trait (load, save, clear). Why native and not Rust on iOS: Android Keystore is Java-only; one shape on both.

**T3 (Must). Upgrade keeps the pairing.** Same app ids (`local.markhor.mobile`), same Keychain service and account (`local.markhor.mobile` / `pairing-v2`) and record format, same Android vault prefs and key alias. Installing the native app over the shell keeps the phone paired. The WebView-only "website data cleaned" flag is dropped.

## Security

**X1 (Must). Token at rest.** iOS Keychain `kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly` (no backup migration; after-first-unlock for background checks). Android Keystore AES-GCM, ciphertext only in prefs, excluded from backup and device transfer (existing rules). In memory only inside the core; never in native view state, URLs, logs or the cache.

**X2 (Must). HTTPS only.** Release refuses `http`; debug allows `127.0.0.1` and `localhost` only (ported policy). iOS ATS with no exceptions in release; Android `cleartextTrafficPermitted=false` in release. rustls with webpki roots; no custom CAs, no pinning (Tailscale certs rotate). A server on `http://100.x` must move behind `tailscale serve`.

**X3 (Must). Pairing confirm.** Show the origin and wait for a tap before `POST /v1/pair`. Check the vault can write before claiming the one-use code. Clipboard is read only on an explicit Paste tap.

**X4 (Must). No approval without detail.** S3's three conditions. No Allow on cards, in peek, by swipe, in notifications or from cache. Deny is always one tap.

**X5 (Must). Revocation.** Any 401 clears the vault and cache and returns to Pair with "This phone was unpaired."

**X6 (Must). Logging.** `os.Logger` / `android.util.Log` with route templates, status, error code and ids only. Never the token, pair code, message text, tool input or output, or blob contents. Core errors carry redacted context (port of `apps/web/src/errors/error-secrets.ts`).

**X7 (Must). Untrusted content.** Markdown renders as text: no HTML, no remote images in v1 (attachments only, fetched through the core with the token), link schemes limited to `https`, `http` (opens externally) and `markhor`. **X8 (Should). App switcher.** Cover the screen with the ground colour when backgrounded if a chat or sheet is open.

## Tests

Core: unit tests over `crates/contract/fixtures/*.json`; the web fold and mend test cases ported case for case; an integration test against a real local `markhor` server with `crates/adapter-fake` (pair, list, stream, resume after drop, send, approve, 401). iOS: XCUITest smoke (pair, approve, send, stop) against that server. Android: Compose UI test, same flow. Perf: a 600-turn fixture chat behind a `-lab` launch argument for S15.

## Phases

Estimates are builder-agent time (Sonnet lanes, Terra reviews in parallel, not blocking). Day = one lane's working day. Lanes: core, iOS, Android, run side by side after the FFI surface of each phase is frozen on its first morning.

| Phase | Ships | Work | Lane-days | Wall-clock |
|---|---|---|---|---|
| 0. Skeleton | Both apps launch in Simulator and emulator showing `core_version()` | Crate, UniFFI, build scripts, Xcode and Gradle projects, `cargo-ndk`, tokens generator | 1.5 | 0.5 day |
| 1. Glance and approve | Pair, live inbox with rings, approval and question sheets, stop, usage pill. Replaces the shell for triage | `pair/`, `wire/`, `stream/`, `inbox/`, `cache/`; S1–S4, S8, S9 | 5 | 2 days |
| 2. Talk | Chat transcript, composer with steer/queue/attachments, model/mode, drafts. Daily driver; S15 on device; Tauri shells dropped (T1) | `chat/`, `rich/`, outbox; S5–S7 | 7 | 3 days |
| 3. Feel | iPad/tablet split, away row, new chat, background check, hub peers, haptic and motion pass | S10–S13 | 3 | 1 day |
| 4. Reach (needs accounts) | Push with actions, Live Activity, share-in, TestFlight and Play internal | Relay, APNs/FCM, extensions | 6 | 2–3 days after accounts |

Phases 0–3: about 16 lane-days, **6–7 days wall-clock**. Add a day of slack for the first UniFFI/Xcode fight.

## Risks

- **UniFFI build tooling:** Xcode's env breaks cargo host builds (Zeron's clean-env fix is borrowed); async FFI and Kotlin renames need the 0.32 behaviour. Freeze the FFI per phase so lanes don't chase it.
- **Toolchain on this Mac:** Xcode 26.4.1, iOS and Android Rust targets and NDK 27.2 are installed; `cargo-ndk` is not. 26 GB free disk: DerivedData plus Gradle caches take ~10 GB, so clean builds per memory rule.
- **`markhor-contract` on mobile:** it inherits the workspace tokio features (`process`, `signal`); phase 0 proves it builds for `aarch64-apple-ios` and `aarch64-linux-android` or asks the integrator for a slimmer feature set.
- **No Apple developer account:** no push, no TestFlight, App Groups (share extension, widgets) unlikely; a free Apple ID installs on Zain's iPhone for 7 days at a time. Android sideloads freely.
- **Real-device testing:** S15 and keyboard behaviour only count on a phone; Simulator numbers are not evidence.
- **Self-sizing lists at 600 turns:** if S15 fails, A8's fallback (port Zeron's layout) costs ~5 lane-days.
- **Approval truncation:** until the contract ask lands, long commands can only be denied on the phone (S3).

## What Zain provides

1. OK to drop the Tauri mobile shells after phase 2 (T1) and to keep the `local.markhor.mobile` ids (T3).
2. His iPhone and an Android phone, Developer Mode on, a free Apple ID signed into Xcode (now).
3. An HTTPS name for the Mac (`tailscale serve`), like the VPS's `markhor.tailde7922.ts.net:443`.
4. Contract ask to the integrator: `summary_truncated` and a detail blob id on approvals.
5. Phase 4 only: Apple Developer Program, APNs key, Firebase project and Play Console, and where the push relay runs.

## Licence

**LC1 (Must). Borrowed files carry the notice.** Every Markhor file whose structure or code comes from a Zeron file marked **borrow** starts with `/* Derived from Zeron (MIT, © 2026 Wing) */` (7 words, inside the comment rule) and is listed with its Zeron source path in `THIRD_PARTY_NOTICES.md` at the repo root, which holds the full MIT text. **idea** and **skip** rows need no notice; ideas are not copied text.

**LC2 (Must). Shipped notices.** Settings → Licences shows `THIRD_PARTY_NOTICES.md`: Zeron (MIT), IBM Plex (OFL 1.1), lucide (ISC), UniFFI (MPL-2.0), and the Rust crates from `cargo about` or an equivalent listing. **LC3 (Must). Supersedes.** The earlier spec's "do not copy Zeron code" line is replaced by LC1 for these apps. T3 Code stays reference only.

## Not in v1

Voice, terminal, sub-agent and side-chat views, file browser and editor, PRs and git actions beyond what chat commands do, syntax highlighting, math, diagrams, remote images, multiple paired servers per install, widgets, Apple Watch, Wear OS.
