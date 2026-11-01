# iPhone Many Servers Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** One iPhone pairs with several Markhor servers at once and shows all their chats in one Deck.

**Architecture:** `Session` and `MarkhorClient` stay one-server objects. A new exported `MarkhorFleet` holds one `MarkhorClient` per slot, where a slot is a cache folder plus a Keychain entry, and merges what the app shows. The first slot uses today's folder and Keychain account, so the current pairing carries over untouched.

**Tech Stack:** Rust, UniFFI, tokio, Swift, UIKit, SwiftUI.

**Spec:** `docs/specs/2026-11-01-mobile-many-servers.md`

## Global Constraints

- Files stay under 200 lines, and functions stay small and pure where they can be.
- Comments only when needed: `/* lowercase, 8 words or fewer */`.
- Rust files follow `fleet/fleet-<thing>.rs` with `#[path]` modules, like every other mobile-core folder.
- The 37 exported `MarkhorClient` calls do not change.
- With one server the app looks and behaves as it does today. `server_name` stays `None`.
- Tokens never appear in logs, errors or `server.json`. Shipped code never names a credential file.
- Live agent prompts need Zain's OK each time. Use demo mode or a test rig until Task 11.
- Do not read the token files in `~/.markhor`. Do not push or deploy.
- `git add` exact paths only. No attribution lines in commits.
- Rust check after every Rust task: `cargo test -p markhor-mobile` and `cargo clippy -p markhor-mobile --all-targets -- -D warnings`.
- Swift check after every Swift task: `scripts/ios/build-core.sh` when the core changed, then `xcodebuild -project apps/ios/Markhor.xcodeproj -scheme Markhor -configuration Debug -sdk iphonesimulator -destination 'generic/platform=iOS Simulator' -derivedDataPath apps/ios/build CODE_SIGNING_ALLOWED=NO build`.
- Screens are rated from real screenshots: nothing under 9, 9.5 wanted, no left lines, Apple breaks ties.

## Review Focus

1. Two servers named the same: both show as `Mac (mac.tail.ts.net)` and `Mac (other.tail.ts.net)`, never two identical labels. Test in Task 2.
2. A chat is open when its server is removed or sends a 401: the chat closes back to the Deck and nothing crashes. Test in Task 7.
3. A notification is tapped after its server was removed: nothing opens. Test in Task 10.
4. A damaged `server.json`: the server still opens and shows its host, and no pairing is lost. Test in Task 2.
5. A pair link arrives while another add is running: it gets "A pairing is already in progress." and neither code is lost. Test in Task 3.

---

### Task 1: Split the claim so the slot can be chosen after it

**Files:**
- Modify: `crates/mobile-core/src/session/session-claim.rs`
- Modify: `crates/mobile-core/src/session/session-claim-keep.rs:8-17`
- Modify: `crates/mobile-core/src/session/session-state.rs`, `crates/mobile-core/src/session/session-live.rs:94-104`
- Test: `crates/mobile-core/src/session/session-claim-tests.rs`

**Interfaces:**
- Produces:
  - `pub(crate) struct ClaimFence { seen: u64, found: Option<String> }`
  - `Session::prepare_claim(self: &Arc<Self>) -> Result<ClaimFence, CoreError>` (async): settles an owed wipe, prepares the vault, reads the fence.
  - `Session::finish_claim(self: &Arc<Self>, origin: String, token: String, fence: ClaimFence, same_server: bool) -> Result<(), CoreError>` (async): adopts, sets Connecting, starts the stream.
  - `Session::server_identity(&self) -> (Option<String>, Option<String>)`: environment id and machine name.

- [ ] **Step 1: Write the failing tests**

```rust
#[tokio::test]
async fn a_same_server_at_a_new_address_keeps_unsent_messages() {
    /* outbox holds one send under origin A */
    /* finish_claim with origin B and same_server = true */
    assert_eq!(rig.session.outbox_len(), 1);
}

#[tokio::test]
async fn a_different_server_at_a_new_address_still_wipes() {
    /* same_server = false, origin B */
    assert_eq!(rig.session.outbox_len(), 0);
}

#[tokio::test]
async fn machine_name_is_kept_from_the_environment_reply() {
    assert_eq!(rig.session.server_identity().1.as_deref(), Some("VPS"));
}
```

- [ ] **Step 2: Run them to verify they fail**

Run: `cargo test -p markhor-mobile session_claim`
Expected: FAIL, `finish_claim` not defined.

- [ ] **Step 3: Implement**

`claim_live` becomes prepare, `claim()`, finish with `same_server = false`, and keeps its `claiming` lock and secret scrubbing. `adopt_from` gains `same_server: bool`, and `keeps_sends_for(next, same_server)` returns true on `same_server || origin matches`, still false when a wipe is owed. `State` gains `machine_name: Option<String>`, set in `cold_begin` and left alone by the generation reset.

- [ ] **Step 4: Run the Rust check**

Expected: PASS, with the existing claim, fence and race tests unchanged.

- [ ] **Step 5: Commit**

```bash
git add crates/mobile-core/src/session/session-claim.rs crates/mobile-core/src/session/session-claim-keep.rs crates/mobile-core/src/session/session-claim-tests.rs crates/mobile-core/src/session/session-state.rs crates/mobile-core/src/session/session-live.rs
git commit -m "refactor(mobile): split claiming so a fleet can pick the slot"
```

### Task 2: Slots and the fleet

**Files:**
- Create: `crates/mobile-core/src/fleet/fleet-module.rs`, `fleet-slot.rs`, `fleet-slot-tests.rs`, `fleet-names.rs`, `fleet-core.rs`, `fleet-core-tests.rs`, `fleet-kit.rs` (test rig)
- Create: `crates/mobile-core/src/ffi/ffi-fleet.rs`
- Modify: `crates/mobile-core/src/lib.rs`, `crates/mobile-core/src/ffi/ffi-module.rs`, `crates/mobile-core/src/ffi/ffi-traits.rs`, `crates/mobile-core/src/ffi/ffi-records.rs`

**Interfaces:**
- Produces in `fleet-slot.rs`:
  - `pub const PRIMARY: &str = "primary";`
  - `pub struct SlotRecord { pub environment_id: Option<String>, pub name: Option<String>, pub origin: Option<String> }` with serde, default empty.
  - `slot_dir(core_dir: &str, slot: &str) -> String`: `primary` is `core_dir`, others are `core_dir/servers/<slot>`.
  - `list_slots(core_dir: &str) -> Vec<String>`: primary first, then uuid-named folders sorted. Other names are skipped.
  - `read_record(dir: &str) -> SlotRecord`: missing or corrupt gives the default, and corrupt logs a class only.
  - `write_record(dir: &str, record: &SlotRecord) -> Result<(), CoreError>`: uses `cache_file::write_json` to `server.json`.
- Produces in `fleet-names.rs`: `display_names(servers: &[(String, Option<String>, String)]) -> Vec<(String, String)>`, taking `(slot, machine_name, host)` and returning `(slot, name)`.
- Produces in `ffi-traits.rs`: `#[uniffi::export(with_foreign)] pub trait VaultFactory: Send + Sync { fn vault(&self, slot: String) -> Arc<dyn CredentialVault>; }`
- Produces in `ffi-records.rs`: `pub struct ServerSummary { pub id: String, pub name: String, pub host: String, pub connection: ConnectionState }`
- Produces in `ffi-fleet.rs`, `MarkhorFleet`:
  - `new(config: ClientConfig, vaults: Arc<dyn VaultFactory>, listener: Arc<dyn ClientListener>) -> Result<Arc<Self>, CoreError>`
  - `demo(listener: Arc<dyn ClientListener>, servers: u32) -> Result<Arc<Self>, CoreError>`
  - `servers(&self) -> Vec<ServerSummary>`: paired slots only.
  - `client(&self, server_id: String) -> Option<Arc<MarkhorClient>>`
  - `resume`, `suspend`, `network_changed`, `note_input`: call each client.
  - `refresh(&self) -> Result<(), CoreError>` (async): joins all, errs only if every server failed.
- Each slot's `MarkhorClient` comes from the unchanged `MarkhorClient::new`, given `cache_dir = slot_dir(...)` and a private `SlotListener`. On `ChangeScope::Connection` the listener updates `server.json` when identity changed, clears it when the slot became unpaired, then forwards the scope.
- A slot with no pairing stays as an empty, idle client, reused by the next add. Slots are never deleted. Keep a `ponytail:` comment: two idle threads per empty slot, drop them if servers churn.

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn primary_uses_the_core_folder_so_todays_pairing_carries_over() {
    assert_eq!(slot_dir("/core", PRIMARY), "/core");
}

#[test]
fn other_slots_live_under_servers_and_stray_folders_are_skipped() {
    /* servers/<uuid>/ and servers/junk/ on disk */
    assert_eq!(list_slots(dir), vec![PRIMARY.to_owned(), uuid]);
}

#[test]
fn a_damaged_record_opens_empty_and_is_not_fatal() {
    std::fs::write(dir.join("server.json"), "{").unwrap();
    assert_eq!(read_record(dir), SlotRecord::default());
}

#[test]
fn matching_names_gain_their_host() {
    assert_eq!(names, vec![("a", "Mac (a.ts.net)"), ("b", "Mac (b.ts.net)")]);
}

#[test]
fn a_missing_machine_name_falls_back_to_the_host() {
    assert_eq!(names, vec![("a", "a.ts.net")]);
}

#[tokio::test]
async fn a_saved_single_pairing_appears_as_one_server_with_nothing_migrated() {
    /* MemVault for primary holds a pairing; files stay where they were */
    assert_eq!(fleet.servers().len(), 1);
    assert_eq!(fleet.servers()[0].id, PRIMARY);
}

#[tokio::test]
async fn no_pairing_means_no_servers_and_a_primary_client_still_exists() {
    assert!(fleet.servers().is_empty());
    assert!(fleet.client(PRIMARY.to_owned()).is_some());
}
```

- [ ] **Step 2: Run them to verify they fail**

Run: `cargo test -p markhor-mobile fleet`
Expected: FAIL, module not found.

- [ ] **Step 3: Implement the slot store, names, `VaultFactory`, `Fleet` and exported `MarkhorFleet`**

- [ ] **Step 4: Run the Rust check**

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/mobile-core/src/fleet crates/mobile-core/src/ffi/ffi-fleet.rs crates/mobile-core/src/lib.rs crates/mobile-core/src/ffi/ffi-module.rs crates/mobile-core/src/ffi/ffi-traits.rs crates/mobile-core/src/ffi/ffi-records.rs
git commit -m "feat(mobile): a fleet holds one client per server"
```

### Task 3: Add and remove servers

**Files:**
- Create: `crates/mobile-core/src/fleet/fleet-pair.rs`, `fleet-pair-tests.rs`
- Modify: `crates/mobile-core/src/ffi/ffi-fleet.rs`

**Interfaces:**
- Consumes: `prepare_claim`, `finish_claim` (Task 1), `SlotRecord`, `slot_dir` (Task 2), `pair_claim::claim`, `reads::environment`.
- Produces:
  - `enum Choice { Existing { slot: String, same_server: bool }, Empty { slot: String }, New }`
  - `choose_slot(slots: &[(String, SlotRecord, bool)], environment_id: Option<&str>, origin: &str) -> Choice`: takes `(slot, record, paired)`. Same id gives `Existing` with `same_server: true`. Else same origin gives `Existing` with `same_server: false`. Else an unpaired slot, primary first. Else `New`.
  - `MarkhorFleet::pair_preview(&self, link: String) -> Result<PairPreview, CoreError>`
  - `MarkhorFleet::pair_claim(&self, link: String) -> Result<String, CoreError>` (async): returns the server id.
  - `MarkhorFleet::remove(&self, server_id: String) -> Result<(), CoreError>`

Order in `pair_claim`: take `adding.try_lock()`, parse, `claim`, read the environment with an in-memory `HttpTransport`, choose, create the folder and client for `New`, `prepare_claim`, `finish_claim`, write `server.json`. An environment read failure gives `environment_id: None`, so the choice falls to origin or a new slot. Scrub the code and token from every error, as `claim_live` does.

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn the_same_id_at_a_new_address_replaces_that_server() {
    assert_eq!(choose_slot(&saved, Some("env-a"), "https://new"),
        Choice::Existing { slot: "a".into(), same_server: true });
}

#[test]
fn a_new_id_at_a_saved_address_replaces_that_row() {
    assert_eq!(choose_slot(&saved, Some("env-new"), "https://a"),
        Choice::Existing { slot: "a".into(), same_server: false });
}

#[test]
fn an_empty_slot_is_reused_before_a_new_one() {
    assert_eq!(choose_slot(&with_empty, Some("env-new"), "https://new"),
        Choice::Empty { slot: PRIMARY.into() });
}

#[tokio::test]
async fn a_second_server_leaves_the_first_untouched() {}

#[tokio::test]
async fn an_unreadable_id_still_saves_the_pairing() {}

#[tokio::test]
async fn a_crash_after_the_claim_leaves_saved_servers_untouched() {
    /* drop the fleet before finish_claim; reopen */
    assert_eq!(reopened.servers(), before);
}

#[tokio::test]
async fn a_second_add_during_an_add_is_refused_and_spends_no_code() {
    assert_eq!(rig.claims_sent(), 1);
}

#[tokio::test]
async fn removing_one_server_wipes_only_its_folder_and_vault_entry() {}

#[tokio::test]
async fn a_401_on_one_server_drops_only_that_server() {}

#[tokio::test]
async fn an_owed_wipe_after_a_crash_is_paid_for_that_slot_only() {}
```

Write the bodies from the rig in `fleet-kit.rs`, with a `wire_stub` per origin.

- [ ] **Step 2: Run them to verify they fail**

Run: `cargo test -p markhor-mobile fleet_pair`
Expected: FAIL, `choose_slot` not defined.

- [ ] **Step 3: Implement `fleet-pair.rs`**

- [ ] **Step 4: Run the Rust check**

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/mobile-core/src/fleet/fleet-pair.rs crates/mobile-core/src/fleet/fleet-pair-tests.rs crates/mobile-core/src/fleet/fleet-module.rs crates/mobile-core/src/ffi/ffi-fleet.rs
git commit -m "feat(mobile): add and remove servers one at a time"
```

### Task 4: Merge the Deck, Catch up and usage

**Files:**
- Create: `crates/mobile-core/src/fleet/fleet-merge.rs`, `fleet-merge-tests.rs`, `fleet-merge-usage.rs`
- Modify: `crates/mobile-core/src/ffi/ffi-records-inbox.rs`, `crates/mobile-core/src/inbox/inbox-card.rs`, `crates/mobile-core/src/inbox/inbox-away.rs`, `crates/mobile-core/src/usage/usage-island.rs`, `crates/mobile-core/src/ffi/ffi-fleet.rs`
- Modify: `apps/android/app/src/test/java/local/markhor/mobile/deck/DeckCardFixture.kt`

**Interfaces:**
- Produces:
  - `InboxCard` gains `server_id: String` and `server_name: Option<String>`.
  - `AwayStop` gains `server_id: String`.
  - `InboxSnapshot` gains `offline_servers: Vec<String>`.
  - `merge_connection(states: &[ConnectionState]) -> ConnectionState`: no states gives `Unpaired`, then Connected, then Reconnecting, then Connecting, then Suspended, then Offline. One state returns itself.
  - `merge_inbox(views: &[ServerView], revision: u64) -> InboxSnapshot` with `pub struct ServerView { pub id: String, pub name: Option<String>, pub connection: ConnectionState, pub snapshot: InboxSnapshot }`. `name` is `None` with one server.
  - `merge_away(views: &[ServerView]) -> Option<AwaySummary>`: earliest `since_ms`, summed counts, stops sorted by `reason` and stable.
  - `merge_usage(islands: &[(String, Option<String>, UsageIsland)]) -> Option<UsageIsland>`: flatten, order with `island_view`'s rank (extract it as `rank_limits`), prefix `key` with the server id, and prefix `label` with the name when there is one.
  - `MarkhorFleet::inbox_snapshot`, `usage_island`, `connection_state`, `dismiss_away`.

`offline_servers` lists names of servers that are Offline or Reconnecting while at least one other is Connected. It stays empty when all are down, so today's banner shows.

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn one_server_passes_through_unchanged_with_no_label() {
    assert_eq!(merged.cards, one.snapshot.cards);
    assert!(merged.cards.iter().all(|card| card.server_name.is_none()));
}

#[test]
fn two_servers_mix_in_triage_order_and_carry_their_names() {
    assert_eq!(ids(&merged.cards), vec!["vps-needs-you", "mac-working"]);
    assert_eq!(merged.cards[0].server_name.as_deref(), Some("VPS"));
}

#[test]
fn the_same_chat_id_on_two_servers_stays_two_cards() {
    assert_eq!(merged.cards.len(), 2);
}

#[test]
fn one_offline_server_is_named_and_all_offline_names_none() {
    assert_eq!(some_down.offline_servers, vec!["VPS"]);
    assert!(all_down.offline_servers.is_empty());
    assert_eq!(all_down.connection, ConnectionState::Offline);
}

#[test]
fn away_counts_add_up_and_stops_keep_their_server() {
    assert_eq!(away.needs_you, 3);
    assert_eq!(away.stops[0].server_id, "vps");
}

#[test]
fn usage_leads_with_the_fullest_limit_and_names_its_server() {
    assert_eq!(island.primary.label, "VPS Claude weekly");
}

#[test]
fn merging_500_cards_stays_under_budget() {
    /* debug guard only; release figure measured in Task 11 */
}
```

- [ ] **Step 2: Run them to verify they fail**

Run: `cargo test -p markhor-mobile fleet_merge`
Expected: FAIL, `merge_inbox` not defined.

- [ ] **Step 3: Implement, using `triage_order` and the shelf order from `inbox-snapshot.rs`**

- [ ] **Step 4: Run the Rust check**

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/mobile-core/src/fleet crates/mobile-core/src/ffi/ffi-records-inbox.rs crates/mobile-core/src/ffi/ffi-fleet.rs crates/mobile-core/src/inbox/inbox-card.rs crates/mobile-core/src/inbox/inbox-away.rs crates/mobile-core/src/usage/usage-island.rs apps/android/app/src/test/java/local/markhor/mobile/deck/DeckCardFixture.kt
git commit -m "feat(mobile): merge chats, catch up and usage across servers"
```

### Task 5: Projects, background check and a two-server demo

**Files:**
- Create: `crates/mobile-core/src/fleet/fleet-background.rs`, `fleet-projects.rs`, `fleet-background-tests.rs`
- Modify: `crates/mobile-core/src/ffi/ffi-records-newchat.rs`, `crates/mobile-core/src/newchat/newchat-options.rs`, `crates/mobile-core/src/ffi/ffi-fleet.rs`, `crates/mobile-core/src/fleet/fleet-core.rs`

**Interfaces:**
- Produces:
  - `ProjectOption` gains `last_active_at: Option<String>`.
  - `pub struct ServerProjects { pub server_id: String, pub name: String, pub online: bool, pub projects: Vec<ProjectOption> }`
  - `MarkhorFleet::projects(&self) -> Vec<ServerProjects>` (async): one entry per server, joined. A server that fails has `online: false` and no projects. Entries with projects sort by newest activity first.
  - `MarkhorFleet::background_check(&self) -> Result<Vec<AttentionAlert>, CoreError>` (async): joins all with `CHECK_LIMIT = Duration::from_secs(20)` per server, and returns `CoreError::Unpaired` only when no servers remain.
  - `MarkhorFleet::server_for_pairing(&self, pairing_id: String) -> Option<String>`
  - `MarkhorFleet::confirm_told(&self, pairing_id: String, keys: Vec<String>) -> bool`
- `AttentionAlert` already carries `pairing_id`, which is unique per slot, so it gains no field.
- `MarkhorFleet::demo(listener, 2)` builds slots `demo-mac` and `demo-vps`, with names `Mac` and `VPS`, from the same demo fixtures, so the chat ids match on purpose.

- [ ] **Step 1: Write the failing tests**

```rust
#[tokio::test]
async fn a_failing_server_does_not_hide_the_other_servers_alerts() {
    assert_eq!(alerts.len(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_hung_server_is_cut_off_at_twenty_seconds() {}

#[tokio::test]
async fn background_check_is_unpaired_only_with_no_servers_left() {}

#[tokio::test]
async fn told_keys_go_to_the_server_that_raised_them() {}

#[tokio::test]
async fn an_offline_server_comes_back_with_no_projects_and_marked_offline() {
    assert!(!entry.online);
    assert!(entry.projects.is_empty());
}

#[tokio::test]
async fn the_demo_fleet_has_two_named_servers_with_matching_chat_ids() {
    assert_eq!(names(&fleet), vec!["Mac", "VPS"]);
}
```

- [ ] **Step 2: Run them to verify they fail**

Run: `cargo test -p markhor-mobile fleet_background`
Expected: FAIL, `background_check` not defined on the fleet.

- [ ] **Step 3: Implement**

- [ ] **Step 4: Run the Rust check**

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/mobile-core/src/fleet crates/mobile-core/src/ffi/ffi-records-newchat.rs crates/mobile-core/src/newchat/newchat-options.rs crates/mobile-core/src/ffi/ffi-fleet.rs
git commit -m "feat(mobile): projects and background checks across servers"
```

### Task 6: Move the iPhone app onto the fleet

No visible change. One server must look and behave exactly as before.

**Files:**
- Modify: `apps/ios/Markhor/Vault/KeychainCredentialVault.swift`, `apps/ios/Markhor/App/ClientFactory.swift`, `AppModel.swift`, `RootViewController+Chat.swift`, `RootViewController+CatchUp.swift`, `SceneDelegate.swift`, `ScreenFixtures.swift`, `LaunchOptions.swift`
- Modify: `apps/ios/Markhor/Chat/ChatViewModel.swift`, `apps/ios/Markhor/Ask/ApprovalViewModel.swift`, `QuestionViewModel.swift`, `apps/ios/Markhor/NewChat/NewChatViewModel.swift`
- Modify: `apps/ios/Markhor/Deck/DeckSections.swift`, `DeckViewController.swift`, `DeckViewController+Actions.swift`, `DeckViewController+Stop.swift`, `CatchUpWalk.swift`
- Create: `apps/ios/Markhor/Deck/DeckCardKey.swift`

**Interfaces:**
- Consumes: `MarkhorFleet`, `VaultFactory`, `ServerSummary`.
- Produces:
  - `KeychainCredentialVault(slot: String)`: `primary` uses account `pairing-v2` with legacy migration, and others use `pairing-v2-<slot>` with none.
  - `final class KeychainVaultFactory: VaultFactory`
  - `ClientFactory.make(_ options: LaunchOptions, listener: CoreListener) throws -> MarkhorFleet`
  - `AppModel.fleet: MarkhorFleet`, `AppModel.servers: [ServerSummary]` (published), `AppModel.client(for serverId: String) -> MarkhorClient?`
  - `extension InboxCard { var key: String }`, returning `"\(serverId)/\(id)"`.
  - `RootViewController.openChat(serverId: String, id: String)`
  - `ChatViewController(model:serverId:conversationId:showsBack:)`, and the same `serverId` on the approval and question view models.

`DeckItem.card`, the `cards` dictionary, `shelved`, the peek identifier and `openChatId` all use `card.key`, because the same id can exist on two servers. Every `model.client` call site becomes `model.client(for: card.serverId)`. When that returns nil, show `"That server is no longer paired."` and stop. `LaunchOptions` gains `-servers <n>` for demo mode, default 1.

- [ ] **Step 1: Run the Swift check and fix the build**

Expected: BUILD SUCCEEDED.

- [ ] **Step 2: Compare with today**

Screenshot the Deck, a chat, the approval sheet and Settings in demo mode on the iPhone 17 Pro simulator. Compare against `98692494`.
Expected: no visible difference.

- [ ] **Step 3: Prove the carry-over on the simulator**

Install `98692494`, pair it with a throwaway server, install this build over it.
Expected: same pairing, chats and draft, with no pair screen.

- [ ] **Step 4: Commit**

Add each changed file by exact path.

```bash
git commit -m "refactor(ios): run the app on the fleet"
```

### Task 7: Servers in Settings, adding and losing one

**Files:**
- Create: `apps/ios/Markhor/Settings/SettingsServersSection.swift`, `ServerDetailView.swift`
- Modify: `apps/ios/Markhor/Settings/SettingsSheet.swift`, `apps/ios/Markhor/Pair/PairViewModel.swift`, `apps/ios/Markhor/App/AppModel.swift`, `UnpairNotice.swift`, `RootViewController+Sheets.swift`, `RootViewController+Chat.swift`

**Interfaces:**
- Consumes: `MarkhorFleet.pair_preview`, `pair_claim`, `remove`.
- Produces:
  - `AppModel.addServer()`: presents the pair sheet, unlocked.
  - `AppModel.remove(serverId: String) -> String?`
  - `AppModel.lostServer: String?` (published): the name, set when a server disappears without the user asking.
  - `AppModel.onServerLost: ((String) -> Void)?`, with the server id.

Exact copy: `Add server`, `Unpair from <name>?`, `This removes this server's pairing and cached chats from this phone.`, `<name> unpaired this phone.` M13: Servers sits above About, and the bottom "Unpair this phone" button goes.

- [ ] **Step 1: Build the section and detail view, using `SettingsRow` and `RowDivider`**
- [ ] **Step 2: Route `syncPair` so a `markhor://pair` link while paired opens the unlocked sheet and adds a server**
- [ ] **Step 3: On a lost server, close any open chat of that server back to the Deck, on both iPhone and iPad split, and drop Catch up stops of that server**
- [ ] **Step 4: Run the Swift check**

Expected: BUILD SUCCEEDED.

- [ ] **Step 5: Attack it in demo mode with `-servers 2`**

Remove a server with its chat open, remove the last server, tap Add server twice, cancel the dialog.
Expected: back on the Deck with no crash, and the pair screen appears only after the last one.

- [ ] **Step 6: Screenshot Settings and the detail, light and dark, and rate them**

Expected: 9 or above.

- [ ] **Step 7: Commit**

```bash
git commit -m "feat(ios): add and remove servers in Settings"
```

### Task 8: Deck labels, banner, usage and Catch up

**Files:**
- Modify: `apps/ios/Markhor/Deck/DeckCardCell.swift`, `DeckCardText.swift`, `DeckBanner.swift`, `DeckViewController.swift`, `CatchUpWalk.swift`, `apps/ios/Markhor/App/RootViewController+CatchUp.swift`

**Interfaces:**
- Consumes: `InboxCard.serverName`, `InboxSnapshot.offlineServers`, `AwayStop.serverId`, `AppModel.lostServer`.
- Produces: `DeckBanner.message(for:connection:lostServer:) -> String?`

Exact copy: `<name> is offline. Its chats may be out of date.`, `<n> servers are offline.`, `<name> unpaired this phone.` `lostServer` wins over offline, and clears after 8 seconds. The card's project line reads `<project> · <server>` when `serverName` is set, and `DeckCardText` adds the server to the spoken text.

- [ ] **Step 1: Implement**
- [ ] **Step 2: Run the Swift check**

Expected: BUILD SUCCEEDED.

- [ ] **Step 3: Screenshot the Deck with `-servers 2`**

Capture light and dark, on the 17 Pro and 17e, with Catch up and with one server offline. Rate them.
Expected: 9 or above, and a long project name plus server name truncates cleanly.

- [ ] **Step 4: Run with `-servers 1`**

Expected: no label, as today.

- [ ] **Step 5: Commit**

```bash
git commit -m "feat(ios): the Deck names each chat's server"
```

### Task 9: New chat across servers

**Files:**
- Modify: `apps/ios/Markhor/NewChat/NewChatViewModel.swift`, `NewChatProjectPicker.swift`, `NewChatFolderPicker.swift`, `NewChatFolderModel.swift`, `NewChatComposer.swift`

**Interfaces:**
- Consumes: `MarkhorFleet.projects()`, `AppModel.client(for:)`.
- Produces: `NewChatViewModel.serverId: String?`. Picking a project sets it, then reloads `agents()` from that server's client. `createChat` and `folders()` use that client.

The picker shows a server header above each group when more than one server is paired. An offline server shows a header reading `<name> · Offline` and no rows. Add folder shows a server step when more than one is online, and skips it when only one is. With no server online the sheet shows today's load failure.

- [ ] **Step 1: Implement**
- [ ] **Step 2: Run the Swift check**

Expected: BUILD SUCCEEDED.

- [ ] **Step 3: Attack it with `-servers 2`**

Start a chat on each server, switch project across servers, add a folder on the second server, and open with one offline. Confirm in demo logs each create went to the chosen server.
Expected: agents follow the project's server, and the composer keeps focus after the picker closes.

- [ ] **Step 4: Screenshot the picker, light and dark, and rate it**

Expected: 9 or above.

- [ ] **Step 5: Commit**

```bash
git commit -m "feat(ios): new chat picks its server from the project"
```

### Task 10: Background checks and notification taps

**Files:**
- Modify: `apps/ios/Markhor/App/BackgroundRefresh.swift`, `AttentionNotices.swift`, `AttentionNotice.swift`, `AttentionSelfTest.swift`, `SceneDelegate.swift`, `AppModel.swift`

**Interfaces:**
- Consumes: `MarkhorFleet.background_check`, `confirm_told`, `server_for_pairing`.
- Produces:
  - `AttentionNotice.chatTarget(in url: URL, serverFor: (String) -> String?, fallback: String?) -> (serverId: String, chatId: String)?`: a tagged link opens only if its pairing still has a server; an untagged link uses the fallback server.
  - `AttentionNotices.clear(pairingIds: Set<String>)`, removing only notices whose link names those pairings.

`BackgroundRefresh.tell` groups accepted alerts by `pairingId` and calls `confirmTold` once for each group. `notePairing` clears only the pairing that changed, and `clearAll` stays for when no servers remain.

- [ ] **Step 1: Add self-test cases to `AttentionSelfTest.swift`**

```swift
assert(AttentionNotice.chatTarget(in: tagged("gone"), serverFor: { _ in nil }, fallback: "primary") == nil)
assert(AttentionNotice.chatTarget(in: tagged("p2"), serverFor: { _ in "vps" }, fallback: "primary")?.serverId == "vps")
assert(AttentionNotice.chatTarget(in: untagged, serverFor: { _ in nil }, fallback: "primary")?.serverId == "primary")
```

- [ ] **Step 2: Run the Swift check**

Expected: BUILD FAILED, `chatTarget` not defined.

- [ ] **Step 3: Implement**

- [ ] **Step 4: Run the Swift check and the self-test in the simulator**

Expected: BUILD SUCCEEDED, self-test passes.

- [ ] **Step 5: Commit**

```bash
git commit -m "feat(ios): background checks cover every server"
```

### Task 11: Android, debt, budgets and the real phone

**Files:**
- Modify: `docs/debt.md`, `docs/specs/2026-10-29-mobile-native.md`

- [ ] **Step 1: Build Android**

Run: `cd apps/android && ./gradlew :app:assembleDebug :app:testDebugUnitTest`
Expected: BUILD SUCCESSFUL. If the toolchain can't run here, report it as not run and record it in the debt row.

- [ ] **Step 2: Add the debt row and update the old spec**

Add a 2026-11-02 row to `docs/debt.md`: Android keeps one server, with any budget misses from Step 3. In `2026-10-29-mobile-native.md`, change S1 and the non-goals to point at the new spec.

- [ ] **Step 3: Measure the budgets on the iPhone 14 Pro, release build**

Measure merge of 500 cards (under 8 ms), launch with two servers (under 100 ms more than one), and a background check inside the 20 second limit.
Expected: inside budget. Any miss goes to Zain with the number.

- [ ] **Step 4: Run all web-independent checks**

Run the Rust check and the Swift check.
Expected: PASS.

- [ ] **Step 5: Install on the real phone**

Run `scripts/ios/install-device.sh 23F03B5E-E8AF-56F6-A583-43891620EB45`. Confirm the current pairing carried over and Settings shows the new commit.

- [ ] **Step 6: Zain pairs the second server, then ask for the OK to run live prompts**

With the OK, start a Claude chat on each server at the same time and confirm each uses its own account.

- [ ] **Step 7: Run the ship steps**

Verification, pr-review, browser-verify (N/A, no web change), ocd diff, lean, commit, ledger, then a parallel Sol or Terra review per memory. Findings go to `docs/debt.md`.

- [ ] **Step 8: Commit**

```bash
git add docs/debt.md docs/specs/2026-10-29-mobile-native.md
git commit -m "docs: several servers on the iPhone, Android stays on one"
```
