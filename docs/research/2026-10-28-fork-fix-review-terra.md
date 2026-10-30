NEEDS FIX

Reviewed `origin/main` at `97c4381f` against PR head `b4ed83ce`. File and line references below are to the **PR head**.

**Provider disposition**

- **Claude — STILL OPEN.** A newly created ordinary fork pins a message UUID and passes it through `--resume-session-at`, so a later source turn is excluded if the resolved UUID is correct. A handoff followed by a rewind can make the resolver pin a later hidden turn instead. Pre-PR unsent forks also remain unbounded. A new unsent fork journals its pin; rebuild restores that value, including an incorrect one. The source is held during fork creation; concurrent execution after creation depends on Claude honoring the pinned UUID. See findings 1 and 4.
- **Codex — STILL OPEN for pre-PR pending forks.** New forks use the recorded turn ID as `lastTurnId`; the [Codex protocol](https://raw.githubusercontent.com/openai/codex/rust-v0.164.0/codex-rs/app-server-protocol/src/protocol/v2/thread.rs) defines that boundary as inclusive. The pin is journaled before a fork runs and restored on rebuild. Concurrent later source turns cannot cross that explicit boundary under the protocol contract. Old boundaryless forks still copy the current thread; rebuilding restores that old cut. See finding 4.
- **OpenCode — STILL OPEN.** An ordered, sequential A → fork → source B → fork send can select B’s first message as the exclusive boundary. That fails for non-monotonic IDs and for a source send racing the first native fork. A stale handoff session can also pin a hidden later turn. An unsent fork journals its pin, but rebuild restores the same flawed boundary and does not remove the 200-message limit. See findings 1–3 and 6–8.
- **pi — CLOSED by refusal.** `fork: false` is checked before creation, and the default `resolve_tail` returns unsupported. No pi fork is accepted, so there is no accepted unsent fork or journal cut to replay. `crates/adapter-pi/src/adapter.rs:87`, `crates/server/src/rewind/rewind-fork-cut.rs:95`, `crates/contract/src/adapter.rs:155`.

**Findings**

1. **P1 — Hidden later turns can become the pinned tail after a handoff and rewind.**  
   `crates/server/src/rewind/rewind-fork-cut.rs:49`, `crates/server/src/handoff/handoff-rewind-fork.rs:23`, `crates/adapter-claude/src/tail.rs:74`, `crates/adapter-opencode/src/fork-boundary.rs:75`.

   Run A on Claude, B on Codex, then C after switching back to Claude. Rewind C and fork visible A. The rewind marks Claude’s session stale, but `read_source` still selects it. The later-run query excludes hidden C, so it asks for A’s “tail.” Claude selects C’s last descendant; OpenCode selects the session’s newest message. The fork therefore includes hidden C. Fix by resolving the selected run’s actual endpoint, including when later turns are hidden, or refusing when that endpoint cannot be established.

2. **P1 — OpenCode can copy a concurrent source send after checking the tail.**  
   `crates/adapter-opencode/src/setup.rs:144`, `crates/adapter-opencode/src/fork-boundary.rs:45`, `crates/server/src/dispatch/dispatch-scheduler.rs:85`.

   Fork after A. On the fork’s first send, OpenCode reports the source idle and the message list still ends at A, so `fork_before` returns no boundary. Before the subsequent native fork request, send B in the source. The native fork then uses an empty body and includes B. Folder admission does not hold a lock across the running source and fork operations. Serialize the check and native fork with source sends, or use a provider operation that atomically forks through the pinned message.

3. **P1 — OpenCode compares IDs instead of following message order.**  
   `crates/adapter-opencode/src/fork-boundary.rs:24`, `crates/adapter-opencode/src/prompt-id.rs:5`.

   OpenCode v2.1.4 orders history by [message sequence](https://raw.githubusercontent.com/anomalyco/opencode/v2.1.4/packages/core/src/session/store.ts), not by ID. Markhor’s prompt ID uses a separate timestamp counter. For example, in the same millisecond A’s tail can end in counter `002`, B’s prompt in `001`, and B’s answer in `003`. `successor` chooses B’s **answer**, so the exclusive fork still includes B’s prompt. A small in-memory model produced that result; it did not execute the Rust code. Find the pinned ID in the ordered history and use its actual successor, failing closed if the pin is absent.

4. **P1 — Existing boundaryless forks still leak later turns, including after rebuild.**  
   `crates/server/src/queue/queue-claim.rs:179`, `crates/adapter-claude/src/fork-args.rs:14`, `crates/adapter-codex/src/wire.rs:119`, `crates/server/src/rewind/rewind-replay.rs:42`.

   Before this PR, fork A and leave the fork unsent; then send B in the source and upgrade. The stored cut has neither a dropped run nor a tail. Claude omits `--resume-session-at`, and Codex omits `lastTurnId`, so the first fork send includes B. Rebuild replays the same old cut. OpenCode now refuses this case. Add a dispatch-time guard or safely recover the original boundary; apply the protection to journal rebuilds too.

5. **P2 — A fork from another account can read the wrong native history.**  
   `crates/server/src/rewind/rewind-fork-cut.rs:49`, `crates/server/src/rewind/rewind-fork-cut.rs:142`, `crates/server/src/rewind/rewind-plan.rs:60`.

   Run the first Claude turn on account Work, switch to account Personal, then fork the Work turn. The foreign-agent branch replaces the harness and session but leaves `facts.config_dir` from the current account. Claude searches Personal’s history for Work’s session and rejects a valid fork. Resolve the config directory from the selected turn’s account. Codex’s fallback lookup has the same exposure when no turn ID was stored.

6. **P2 — OpenCode accepts a tail belonging to a different turn.**  
   `crates/adapter-opencode/src/fork-boundary.rs:55`, `crates/adapter-opencode/src/turn.rs:49`, `crates/server/src/rewind/rewind-turns.rs:63`.

   Complete A, then let B fail or be interrupted before its prompt reaches OpenCode. B is eligible as a finished fork target, but `session_tail` ignores `query.run_id` and returns A’s newest message. Markhor creates a fork showing B while the agent receives only A’s native history. Verify that the selected run is represented before accepting its tail; otherwise refuse.

7. **P2 — A valid unsent OpenCode fork stops working after 200 later messages.**  
   `crates/adapter-opencode/src/history_read.rs:6`, `crates/adapter-opencode/src/fork-boundary.rs:28`.

   Create a fork after A, leave it unused, and let the source add 200 messages. The pin falls outside the single fetched page and the first fork send fails. This limit is disclosed in the PR’s debt note, but it leaves the accepted fork unusable. Page back to the pin, or use another native mechanism that retains the boundary.

8. **P2 — OpenCode’s native fork inherits newer session instructions despite the message cut.**  
   `crates/adapter-opencode/src/setup.rs:146`. OpenCode v2.1.4’s [fork implementation](https://raw.githubusercontent.com/anomalyco/opencode/v2.1.4/packages/core/src/session.ts) seeds the fork with the parent’s **current** instruction state and entries, even when `before` identifies an older message. For example, a source-side integration can update a session instruction after the Markhor fork is created; the later first send inherits that update. The message pin alone does not freeze this native state. Ensure the provider can preserve the historical state, or refuse when it cannot.

9. **P2 — Claude can accept an incomplete transcript as a valid earlier tail.**  
   `crates/adapter-claude/src/tail.rs:46`, `crates/adapter-claude/src/tail.rs:74`.

   If an assistant record after A’s prompt is truncated or malformed, `find_tail` skips it and can return A’s user UUID as a successful tail. If Claude accepts that prefix, the fork omits the assistant response shown in Markhor. An unreadable potentially relevant tail should produce an error rather than silently selecting an earlier message.

**Test review**

The edits to `crates/server/tests/rewind-fork-session.rs:45` and `crates/server/tests/handoff-rewind.rs:162` are legitimate behavior changes: they replace the former `keep_until == None` expectation with the selected run’s fake tail while retaining the session, agent, and dropped-run assertions. They are not weakened.

The new server test checks the fake cut value, not the contents of a native fork. The new OpenCode tests use monotonically ordered fixture IDs; they do not cover the race, stale sessions, account selection, or a rebuilt latest-tail fork. `crates/server/tests/rewind-fork-tail.rs:17`, `crates/adapter-opencode/src/fork-boundary-tests.rs:11`.

The PR’s fork path does not itself paste chat history into the agent. Separately, the existing handoff path does paste reconstructed user and assistant text when switching agents, so the owner’s rule is not true repository-wide today. This predates the PR. `crates/server/src/handoff/handoff-turns.rs:90`, `crates/server/src/handoff/handoff-dispatch.rs:19`.

Confidence: **95% that this PR needs fixes**, based on the pinned source, provider protocol source, and the in-memory boundary models.

Not checked: builds, tests, CI, and live provider execution. The checkout remained unchanged.

🟡 Merge blocked on the findings above.

