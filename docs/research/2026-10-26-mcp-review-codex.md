NO-GO

- **P1 — Codex token reaches command environments.** [spawn-extras.rs:46](crates/adapter-codex/src/spawn-extras.rs:46) sets `MARKHOR_MCP_TOKEN` without a shell-environment exclusion. A repository script can inherit it, print it into recorded output, or impersonate the parent through MCP where command networking is allowed. **Fix:** exclude this variable from spawned commands while retaining it for MCP authentication; verify with a dummy child process. Current defaults do not automatically filter token-named variables. [OpenAI configuration reference](https://learn.chatgpt.com/docs/config-file/config-reference).

- **P1 — Existing children bypass the permission ceiling.** [mcp-tool-message.rs:66](crates/server/src/mcp/mcp-tool-message.rs:66) checks ownership only. After lowering a parent to Ask, it can still send work to an existing FullAccess child. **Fix:** enforce the current ceiling and shared-folder restrictions transactionally before accepting another message.

- **P1 — Creation discards the rechecked permission settings.** [mcp-tool-create.rs:137](crates/server/src/mcp/mcp-tool-create.rs:137) recalculates `Fresh`, then builds the child using the earlier `fresh`. Lowering the parent during worktree preparation can therefore still launch a FullAccess OpenCode child. **Fix:** use the transaction’s returned settings and reject incompatible preparation.

- **P1 — Switch-off can race with token issuance.** [mcp-attach.rs:49](crates/server/src/mcp/mcp-attach.rs:49) reads enablement before minting; [mcp-project-setting.rs:43](crates/server/src/mcp/mcp-project-setting.rs:43) independently revokes existing tokens. A stale read can mint a valid token after switch-off finishes, and admission never rechecks enablement. **Fix:** synchronize issuance/revocation and enforce a revocation generation at admission and effect commit.

- **P2 — Messaging bypasses live-child caps.** [mcp-tool-message.rs:68](crates/server/src/mcp/mcp-tool-message.rs:68) can reactivate five previously completed children without checking the four-child or sixteen-server limits. **Fix:** reserve capacity transactionally whenever an idle child becomes live, including message acceptance and dispatch.

- **P2 — Error journaling includes argument contents.** [mcp-tool-args.rs:16](crates/server/src/mcp/mcp-tool-args.rs:16) echoes unknown variants/fields; [mcp-call.rs:40](crates/server/src/mcp/mcp-call.rs:40) journals that text. Invalid timezone errors also echo their supplied value. Sensitive arguments can consequently enter the journal despite the stated constraint. **Fix:** journal fixed reason codes and sanitized field names, with secret-bearing error-path tests.

- **P2 — Unknown tools bypass rate limiting.** [mcp-call.rs:86](crates/server/src/mcp/mcp-call.rs:86) rejects unknown names before consuming the call budget, then journals every rejection. An authenticated flood gets unlimited durable writes. **Fix:** apply admission before rejection branches and database work.

- **P2 — Pending waits survive revocation.** [mcp-tool-wait.rs:46](crates/server/src/mcp/mcp-tool-wait.rs:46) retains copied scope, checks neither project enablement nor caller archival, and returns finished output before checking caller liveness. Switch-off/archive can therefore leave an existing wait delivering child text. **Fix:** cancel waits on revocation and reauthorize before returning output.

- **P2 — Codex’s timeout contradicts the advertised wait duration.** [spawn-extras.rs:13](crates/adapter-codex/src/spawn-extras.rs:13) supplies no `tool_timeout_sec`. With the documented 60-second default, a legitimate ten-minute wait fails at the client first. **Fix:** configure a timeout exceeding the server’s thirty-minute maximum. [OpenAI configuration reference](https://learn.chatgpt.com/docs/config-file/config-reference).

- **P2 — Waiting scales with unrelated journal traffic.** [mcp-tool-wait.rs:39](crates/server/src/mcp/mcp-tool-wait.rs:39) subscribes to the global journal head and repeats database queries on every update. Other streaming chats wake every waiter; calls-per-minute also leaves concurrent waits unbounded. **Fix:** watch relevant child state, cap outstanding waits, and measure while unrelated chats stream.

- **P2 — `same_folder` uses the project root.** [mcp-create-parts.rs:44](crates/server/src/mcp/mcp-create-parts.rs:44) passes project placement without the caller’s working directory. From a worktree parent, the child consequently runs against the root checkout. **Fix:** bind and validate the caller’s actual folder.

- **P2 — Required integrations remain absent.** [mcp-attach.rs:13](crates/server/src/mcp/mcp-attach.rs:13) excludes OpenCode and pi entirely. B4 remains incomplete despite project enablement; recording debt does not satisfy its Must requirement. **Fix:** implement isolated caller identity and injection, or explicitly revise the pilot’s supported-provider contract.

- **P3 — Feature-off behavior is not byte-identical.** [mcp-attach.rs:43](crates/server/src/mcp/mcp-attach.rs:43) always adds `MARKHOR_ORIGIN`; [server-start.rs:141](crates/server/src/server-start.rs:141) always starts the listener. **Fix:** reconcile the preview marker with S46 explicitly, gate listener lifetime, and compare actual off spawns against the first parent.

- **P3 — Replay validation omits creation parameters.** [mcp-create-check.rs:124](crates/server/src/mcp/mcp-create-check.rs:124) compares parent, agent and prompt, ignoring model, effort and folder. Changed requests can silently replay an incompatible child. **Fix:** persist and compare the complete validated creation fingerprint.

Reviewed first-parent range `a4170e6..b902f835`. `git diff --check` passed; no files changed. **Confidence: 95%**, based on traced source paths. Build, tests and live CLI behavior were not run in this read-only environment.

