# Codex app-server quirks

Quirks of the Codex app-server that Markhor does not yet handle or test. Checked against the code on 2026-11-08.

- Launch flag `--disable multi_agent_v2` may be refused by a CLI that lacks the feature. Markhor passes it on every spawn (`codex-launch.rs`). Unverified.
- `optOutNotificationMethods` can silence diff and output-delta traffic. Markhor opts out of nothing (`codex-wire.rs`) and has no retry if `initialize` refuses the list. Unhandled.
- The app-server can die before `initialize` on a cold machine. Markhor fails the turn at once with no relaunch (`codex-drive.rs`, `codex-ending.rs`). Unhandled.
- JSON-RPC errors carry a `code` and `data`. Markhor keeps only the message (`codex-wire.rs`), so matching is by text. Unhandled.
- A broken MCP server can flood server requests. Pending approvals are uncapped (`approval-pending.rs`). Unhandled.
- A signed-out account reports `requiresOpenaiAuth`, and an API-key account has no plan limits. The limits probe fails on either instead of answering (`app-server-probe.rs`). Unhandled.
- A parked process keeps the old login and the old binary. The warm fingerprint has no account identity and no binary path or mtime (`crates/server/src/warm/warm-policy.rs`). Unhandled.
- `workspaceWrite` has no network unless `networkAccess` is set. Markhor never sets it (`turn-policy.rs`). Unhandled.
- On Linux without bwrap or user namespaces every sandboxed command fails. Markhor shows no typed hint. Unhandled.
- Two agent messages in a row join with no space. Markhor adds a break between reasoning summary parts but not between `agentMessage` items (`codex-normalize.rs`). Unhandled.
- MCP servers can start slowly, and `thread/start` waits for them inside the 30 s handshake. Markhor passes no `mcp_optional_startup_grace_ms` (`codex-adapter.rs`). Unhandled.
- A command approval for a network host has no command text. Markhor ignores `networkApprovalContext` (`approval-summary.rs`). Unhandled.
- The model refresh is slow on a cold start. The probe has a 5 s budget for spawn, init and all pages (`app-server-probe.rs`). Unhandled.
- With sub-agents on, child items and approvals need routing by child thread id. Children are dropped and a parked process may still run one (`codex-normalize.rs`). Unverified.
- Zsh exec bridges send several approvals for one `itemId`. Markhor marks the whole item denied by item id (`normalize-items.rs`). Unhandled.
- Codex can swap the model mid-thread with `model/rerouted`. Markhor reports the model from the `thread/start` reply only (`codex-session.rs`). Unhandled.
- A model list reply may repeat a cursor or send an empty `nextCursor`. Markhor treats `""` as a cursor and loops to the 20 page cap (`model-list.rs`). Unhandled.
- Without `CODEX_INTERNAL_ORIGINATOR_OVERRIDE`, a pre-initialize refresh can overwrite the shared `models_cache.json`. Markhor does not set it. Unhandled.
- Response ids may be strings or floats. Markhor reads ids with `as_u64` (`codex-wire.rs`), so such a reply never matches and waits for the handshake timeout. Unhandled.
