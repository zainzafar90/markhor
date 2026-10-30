NO-GO

- **P1 — Update admission races with dispatch.** [dispatch-scheduler.rs:64](crates/server/src/dispatch/dispatch-scheduler.rs:64), [agent-cli-update-start.rs:42](crates/server/src/agent-cli/agent-cli-update-start.rs:42). A scheduler pass can clear the hold check, pause, then claim a chat after the updater’s busy check succeeds. Chat and updater then run together, violating B7 and ENGINEERING’s concurrency rule. **Fix:** serialize update admission and command claims through one shared gate; add a regression using `BeforeClaim`.

- **P1 — Updater ownership disappears across shutdown/restart.** [agent-cli-update-run.rs:56](crates/server/src/agent-cli/agent-cli-update-run.rs:56), [agent-cli-update-state.rs:89](crates/server/src/agent-cli/agent-cli-update-state.rs:89). Update tasks are detached, excluded from shutdown cleanup, and recorded only in memory. Updater children can survive server death while the restarted server admits chats or another update. This also violates ENGINEERING’s durable-effect rule and the required boot-time Unknown state. **Fix:** own and drain update process groups, provide parent-death cleanup, and persist/reconcile pending updates before admitting conflicting work.

- **P1 — Tail processing can expose complete credentials.** [agent-cli-update-tail.rs:13](crates/server/src/agent-cli/agent-cli-update-tail.rs:13), [agent-cli-update-tail.rs:41](crates/server/src/agent-cli/agent-cli-update-tail.rs:41). Raw truncation can discard `password=` while retaining its value. ANSI handling replaces ESC but leaves `[32m`, allowing a colored `sk-…` key to evade prefix detection. Synthetic checks reproduced both leaks. **Fix:** remove complete escape sequences and redact buffered output before truncation or publication.

- **P2 — Failed warm-process cleanup still permits updating.** [warm-release.rs:70](crates/server/src/warm/warm-release.rs:70), [agent-cli-update-start.rs:48](crates/server/src/agent-cli/agent-cli-update-start.rs:48). `settle_stop` logs cleanup failure, but `release_harness` returns success implicitly and the updater starts while the old process may remain alive. **Fix:** propagate stop results and refuse updating until every release is confirmed.

- **P2 — Login uses a different launch context from probing.** [agent-cli-probe.rs:59](crates/server/src/agent-cli/agent-cli-probe.rs:59), [use-agent-terminal.ts:39](apps/web/src/agents/use-agent-terminal.ts:39). With `MARKHOR_CODEX_BIN=/opt/pinned/codex`, probing/updating uses that executable, but Sign in types bare `codex`. It also requires an existing chat and opens in its folder, contrary to B8. **Fix:** provide a home-folder login terminal using the resolved executable, independent of a chat, while retaining device authorization.

- **P2 — Authentication failures do not trigger the required refresh.** [dispatch-run.rs:155](crates/server/src/dispatch/dispatch-run.rs:155). Signed-out completion only deletes the server cache entry. It neither probes immediately nor invalidates an already-open Agents query, so another device can keep showing Ready until refresh/reopen. **Fix:** re-probe on the failure transition and notify Agents readers, as B5 requires.

- **P2 — Environment-authenticated OpenCode is reported Signed out.** [agent-cli-parse.rs:125](crates/server/src/agent-cli/agent-cli-parse.rs:125). The parser discards the Environment block. An empty credentials block plus a valid environment-configured provider therefore becomes Signed out despite being usable. **Fix:** recognize provider availability from that block without retaining credential values.

Paired-device access is broad as B11 permits: authenticated devices can probe/update through the hub; login remains terminal-gated.

Confidence: **93%**, based on source tracing, synthetic checks, and **21 passing focused tests**. Rust integration/build, browser, and live CLI checks were not run. No files edited.

