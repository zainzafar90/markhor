NO-GO — merge `2c68bb35`, first-parent diff.

1. **P1 — Native mode can exceed the chat’s permission ceiling.** [acp-session.rs:83](/Users/zainzafar/projects/fun/zenro/crates/adapter-acp/src/acp-session.rs:83), [acp-turn.rs:131](/Users/zainzafar/projects/fun/zenro/crates/adapter-acp/src/acp-turn.rs:131). Session modes are discarded; the permission setting only controls replies to permission requests. An agent starting or loading in an auto-approve mode can therefore execute while Zenro displays Ask. **Fix:** establish and verify a compatible native mode before prompting; refuse restrictive modes that cannot be enforced. [ACP mode semantics](https://agentclientprotocol.com/protocol/v1/session-modes).

2. **P1 — An exited leader leaves its children running.** [acp-process.rs:36](/Users/zainzafar/projects/fun/zenro/crates/adapter-acp/src/acp-process.rs:36). `alive()` reaps the leader and clears `owned`; subsequent group cleanup skips `killpg`. A surviving tool process can continue modifying files after the turn settles. **Fix:** inspect exit without reaping, kill the owned group, then reap.

3. **P2 — Stop is ignored during setup and can precede a new prompt.** [acp-turn.rs:91](/Users/zainzafar/projects/fun/zenro/crates/adapter-acp/src/acp-turn.rs:91), [acp-turn.rs:122](/Users/zainzafar/projects/fun/zenro/crates/adapter-acp/src/acp-turn.rs:122). Initialize/load waits do not observe interruption or shutdown. Stop during `apply_model()` can still be followed by `session/prompt`, because the interrupt check already happened. **Fix:** make setup cancellable and recheck immediately before sending the prompt.

4. **P2 — Cancellation timeout manufactures a confirmed outcome.** [acp-turn.rs:149](/Users/zainzafar/projects/fun/zenro/crates/adapter-acp/src/acp-turn.rs:149). An agent that never answers cancellation is killed and recorded as Interrupted, despite returning no `stopReason`. Its work may already have completed. **Fix:** record Unknown with an explanation when cancellation remains unconfirmed, as required by B6 and ENGINEERING’s timeout rule.

5. **P2 — The receive buffer permits gigabytes per chat.** [acp-io.rs:10](/Users/zainzafar/projects/fun/zenro/crates/adapter-acp/src/acp-io.rs:10), [acp-io.rs:39](/Users/zainzafar/projects/fun/zenro/crates/adapter-acp/src/acp-io.rs:39). The queue holds 256 parsed frames of up to 16 MiB: approximately 4 GiB before backpressure. Large tool-output bursts can exhaust the server. **Fix:** bound buffered bytes, and bound retained tool/unknown-message state.

6. **P2 — Valid incremental tool updates lose their output.** [acp-update.rs:70](/Users/zainzafar/projects/fun/zenro/crates/adapter-acp/src/acp-update.rs:70). Only the phase is retained. Content received during `in_progress` disappears when completion contains only `status`; later input/title updates are also ignored. **Fix:** merge each tool’s optional fields and emit the accumulated result. ACP explicitly permits status-only updates. [Tool-update contract](https://agentclientprotocol.com/protocol/v1/tool-calls).

7. **P2 — Large output is truncated before blob storage.** [acp-tool.rs:156](/Users/zainzafar/projects/fun/zenro/crates/adapter-acp/src/acp-tool.rs:156). A valid 2 MiB result becomes a 1 MiB prefix before reaching the server, so opening its blob cannot recover the full output. This breaks B4’s preview-and-blob behavior. **Fix:** preserve the accepted result for blob storage and apply preview limits separately.

8. **P2 — A failed stdin write can leave the turn running forever.** [acp-io.rs:125](/Users/zainzafar/projects/fun/zenro/crates/adapter-acp/src/acp-io.rs:125). The writer logs and exits without notifying the receive loop. If the agent closes stdin but keeps stdout open, the prompt waits indefinitely and eventually shows only a stalled notice. **Fix:** propagate writer failure into the turn state promptly.

9. **P2 — Updates from another session are accepted.** [acp-prompt-incoming.rs:71](/Users/zainzafar/projects/fun/zenro/crates/adapter-acp/src/acp-prompt-incoming.rs:71). Permission requests validate `sessionId`, but notifications do not. Another session’s text, tools or usage can enter the current chat’s durable history. **Fix:** validate the session before mapping every session-scoped notification.

10. **P2 — Removing an agent breaks create-request replay.** [conversation-create.rs:64](/Users/zainzafar/projects/fun/zenro/crates/server/src/conversation/conversation-create.rs:64). Configuration validation runs before idempotency replay. If creation committed, its response was lost, and the agent was subsequently removed, retrying the same request returns Invalid instead of the existing chat. **Fix:** replay an existing matching request before checking current agent availability.

11. **P2 — B8 capabilities and models remain hard-coded.** [acp-directory.rs:64](/Users/zainzafar/projects/fun/zenro/crates/adapter-acp/src/acp-directory.rs:64), [acp-directory.rs:88](/Users/zainzafar/projects/fun/zenro/crates/adapter-acp/src/acp-directory.rs:88). Advertised models never reach the picker, and fork/model capabilities remain false. Later-turn rewind is rejected instead of providing B8’s fresh-session fallback. **Fix:** route discovery through the configured agent and implement the specified fallback.

12. **P2 — Terminal authentication is advertised but not implemented.** [acp-init.rs:13](/Users/zainzafar/projects/fun/zenro/crates/adapter-acp/src/acp-init.rs:13), [acp-auth.rs:26](/Users/zainzafar/projects/fun/zenro/crates/adapter-acp/src/acp-auth.rs:26). A terminal auth method produces instructions to run manually; no terminal tab opens. **Fix:** implement B7’s terminal flow and advertise terminal authentication only when available.

13. **P2 — Malformed JSON is accepted as JSON-RPC success.** [acp-wire.rs:38](/Users/zainzafar/projects/fun/zenro/crates/adapter-acp/src/acp-wire.rs:38). A matching-ID result with missing or incorrect `jsonrpc` can complete a turn; request IDs and error envelopes are also insufficiently validated. **Fix:** validate JSON-RPC 2.0 envelopes and strict UTF-8 before routing.

14. **P3 — Command discovery drops requests instead of refusing them.** [acp-commands.rs:121](/Users/zainzafar/projects/fun/zenro/crates/adapter-acp/src/acp-commands.rs:121). During the post-session discovery window, `fs/*`, `terminal/*` and other requests receive no response. **Fix:** use the normal refusal handler in this phase too.

15. **P3 — Stderr cleanup detaches a surviving reader.** [acp-turn.rs:65](/Users/zainzafar/projects/fun/zenro/crates/adapter-acp/src/acp-turn.rs:65). Timing out an owned `JoinHandle` detaches its task. A descendant holding stderr open therefore leaves a reader task and descriptor behind after each turn. **Fix:** retain the handle, abort it on timeout, and await termination.

Verification: **571 focused web tests passed**, the in-memory v38 SQL probe passed, and `git diff --check` passed. No files changed. Rust tests/build, S53 and live Hermes/Gemini runs were not run.

**Confidence: 90% in NO-GO**—the findings follow concrete code paths; Rust runtime reproduction remains unverified.

