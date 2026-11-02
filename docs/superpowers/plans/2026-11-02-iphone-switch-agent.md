# iPhone agent switch, early models and real model names Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Let an iPhone chat move to another agent from Chat settings, load models before a menu opens, and show real model names.

**Architecture:** The server keeps its routes and contract; only two adapters improve their model lists. The core adds a chat-level switch over the existing `/agent` and `/handoff` routes and a one-request model fetch after connect. iOS adds an Agent panel to Chat settings.

**Tech Stack:** Rust (axum server, UniFFI core), SwiftUI.

**Spec:** `docs/specs/2026-11-02-iphone-switch-agent.md`

## Global Constraints

- Files stay at or under 200 lines; comments are `/* lowercase, 8 words or fewer */`, only when needed.
- No contract or route changes; old phones and the web keep working.
- No prompt reaches any agent in a probe. Never read agent credential files.
- `account` is logged or shown nowhere from the handshake; parse `models` only.
- Commit locally on `main`, exact paths, no attribution lines. Deploys need Zain's yes each time.
- Commands: `cargo test -p markhor-adapter-claude`, `cargo test -p markhor-adapter-opencode`, `cargo test -p markhor-mobile`, `cargo clippy -p <crate> --all-targets -- -D warnings`, `scripts/ios/build-core.sh`, then the simulator `xcodebuild` and `-demo -selftest`.

## Review Focus

- Claude changes its handshake shape: the fixed list still serves, with no empty menu.
- A chat switches while its list of blocks is not loaded: `last_ordinal` must come from loaded blocks or the server's `switch_stale` must be shown, never a crash.
- The sheet is open when another device switches the chat: Done shows the server's message and refreshes.
- A re-paired server: an early fetch from the old pairing must not save under the new one.
- An agent picked in the sheet has no models yet: Done still works and leaves `model` out.

---

### Task 1: Claude models from the handshake (server)

**Files:**
- Modify: `crates/adapter-claude/src/command-probe.rs`, `command-list.rs`, `model-list.rs`, `adapter.rs`
- Create: `crates/adapter-claude/src/model-handshake.rs`
- Test: `crates/adapter-claude/src/model-handshake-tests.rs`

**Interfaces:**
- Produces: `parse_models(line: &str) -> Option<Result<Vec<ModelInfo>, String>>`; `probe_models(binary, cwd, config_root) -> ProbeReply<ProbedModels>`.

- [ ] **Step 1: Write failing tests** `the_default_row_names_its_real_model` (`"Default (Sonnet 5.5)"`, from the text before ` · ` in `description`, else `resolvedModel`), `a_row_uses_the_display_name_and_its_efforts` (`opus` is "Opus 5.5"), `the_1m_and_plan_rows_stay`, `a_refused_handshake_is_an_error`, `an_account_field_is_ignored`, `a_changed_shape_is_an_error`.
- [ ] **Step 2: Run** `cargo test -p markhor-adapter-claude model_handshake`. Expected: FAIL, not defined.
- [ ] **Step 3: Implement.** Make `ask` in `command-probe.rs` generic over `parse: fn(&str) -> Option<Result<T, String>>`, so commands and models share one process path. `Adapter::probe_models` uses the handshake, except when `ANTHROPIC_MODEL` or any `ANTHROPIC_DEFAULT_*` pin is set, and falls back to `claude_models` on any error, with source `Static`.
- [ ] **Step 4: Run** the crate's tests and clippy. Expected: PASS.
- [ ] **Step 5: Commit** `feat(claude): list models from the handshake`.

### Task 2: OpenCode retry (server)

**Files:** Modify `crates/adapter-opencode/src/model-list-cli.rs`; test in its existing test module, using `tests/fixtures/fake-opencode-models.sh`.

- [ ] **Step 1: Write failing tests** `a_failed_list_is_tried_once_more` (fails then prints) and `a_timeout_is_not_tried_again`.
- [ ] **Step 2: Run** and expect FAIL.
- [ ] **Step 3: Implement** in `list_models_cli`: on an error other than a timeout, sleep 1 s and run again if at least 1 s of `limit` remains. Split the file if it passes 200 lines.
- [ ] **Step 4: Run** tests and clippy. Expected: PASS.
- [ ] **Step 5: Commit** `fix(opencode): retry a failed model list once`.

### Task 3: Real default name and early models (core)

**Files:**
- Modify: `crates/mobile-core/src/chat/chat-live-settings.rs`, `cache/cache-models.rs`, `newchat/newchat-choices.rs`, `session/session-live.rs`, `wire/wire-api-chat.rs`
- Create: `crates/mobile-core/src/newchat/newchat-early-models.rs`
- Test: `crates/mobile-core/src/newchat/newchat-early-models-tests.rs`, `chat/chat-live-settings-tests.rs`

**Interfaces:**
- Produces: `wire::all_models(transport) -> ApiResult<ModelsReply>`; `Session::fetch_models_early(self: &Arc<Self>, epoch: u64)`; `cache_models::is_fresh(dir, ttl) -> bool`.

- [ ] **Step 1: Write failing tests** `a_named_default_shows_its_model` ("Default (Sonnet 5.5)" gives "Sonnet 5.5"), `a_plain_default_stays_agent_default`, `connecting_saves_every_agents_list`, `a_fresh_list_is_not_fetched_again`, `a_failed_fetch_keeps_the_saved_lists`, `an_old_pairings_reply_is_not_saved`.
- [ ] **Step 2: Run** `cargo test -p markhor-mobile --lib` and expect FAIL.
- [ ] **Step 3: Implement.** `is_fresh` uses the file's modified time and 10 minutes. `cold_begin` spawns `fetch_models_early` after `refresh_all`. It saves only if `generation_is(epoch)` and merges per agent, leaving lists that came back empty alone.
- [ ] **Step 4: Run** tests and clippy. Expected: PASS.
- [ ] **Step 5: Commit** `feat(mobile): load models after connecting`.

### Task 4: Agent switch in the core

**Files:**
- Create: `crates/mobile-core/src/chat/chat-live-switch.rs`, `chat/chat-live-switch-tests.rs`
- Modify: `chat/chat-handle-settings.rs`, `wire/wire-api-chat.rs`, `ffi/ffi-records-settings.rs`, `chat/chat-demo-settings.rs`, `demo/` as needed
- Test uses fixtures `reply-switch-agent.json`, `reply-handoff-preview.json`, `reply-error-switch-stale.json`, `reply-error-switch-running.json`

**Interfaces:**
- Produces on the chat handle: `async switch_agent(agent: AgentKind, model: Option<String>) -> Result<SwitchedAgent, CoreError>`; `async pending_switch() -> Result<Option<AgentKind>, CoreError>`.
- `SwitchedAgent { settings: ChatSettingsView, mode_note: Option<String> }`.

- [ ] **Step 1: Write failing tests** `a_switch_posts_agent_model_and_ordinal`, `the_default_model_is_left_out` ("default" and None), `a_reply_updates_the_chats_settings`, `a_stale_switch_shows_the_server_message_and_reloads`, `a_running_chat_shows_the_server_message`, `no_loaded_blocks_sends_ordinal_zero`, `a_pending_switch_names_the_old_agent`, `an_acp_agent_cannot_be_picked`.
- [ ] **Step 2: Run** and expect FAIL.
- [ ] **Step 3: Implement** `switch_real` beside `apply_real`. `last_ordinal` is the newest non-rewound user block's ordinal, as `newestUserOrdinal` does on the web. Use the same `settle` guard, and map the agent with `harness_of`.
- [ ] **Step 4: Run** tests and clippy. Expected: PASS.
- [ ] **Step 5: Commit** `feat(mobile): switch a chat's agent`.

### Task 5: Agent panel in Chat settings (iOS)

**Files:**
- Create: `apps/ios/Markhor/Chat/ChatSettingsAgents.swift`
- Modify: `ChatSettingsDraft.swift`, `ChatSettingsModels.swift`, `ChatSettingsSheet.swift`, `ChatSettingsOptions.swift`, `ChatViewController+Settings.swift`, `ChatCore.swift`; a self test beside `NewChat/NewChatSelfTest.swift`

**Interfaces:**
- Consumes: Task 4's calls, `agents()`, `saved_new_chat_models`, `new_chat_models`.

- [ ] **Step 1: Write self tests** for draft rules: `pickedAgent` only with two or more agents; `action` is `.switchAgent` when the agent differs, `.change` otherwise, `.none` with no edits; rows disabled with the reason when running or offline; the pending agent's row reads "Undo the switch"; no "Default" badge.
- [ ] **Step 2: Build** and run `-demo -selftest`. Expected: the new test fails.
- [ ] **Step 3: Implement** spec A1 to A8. Picked agent shows its saved list first, then the fetch. Options are read-only while another agent is picked. `mode_note` goes to `AppModel.show(notice:)`.
- [ ] **Step 4: Build, self test, screenshots** in light and dark with `-demo -screen chat-settings-agents`. Rate each screen; nothing under 9.
- [ ] **Step 5: Commit** `feat(ios): switch a chat's agent from settings`.

### Task 6: Prove it against a real server

**Files:** Create `crates/mobile-core/tests/server-switch-agent.rs`; modify `docs/debt.md`, `docs/specs/2026-10-29-mobile-native.md`.

- [ ] **Step 1: Write** `a_switched_chat_runs_its_next_message_on_the_new_agent` and `picking_the_old_agent_undoes_the_switch`, with two fake adapters if the kit allows; if it does not, extend the kit.
- [ ] **Step 2: Run** `cargo test -p markhor-mobile --test server-switch-agent`. Expected: PASS.
- [ ] **Step 3: Add debt rows** for Android and anything left. Record the build in the native spec.
- [ ] **Step 4: Commit** `test(mobile): switch agents against a real server`.
- [ ] **Step 5: Install on the iPhone.** Ask Zain before deploying to the Mac and VPS, and before any live prompt.
