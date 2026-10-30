NEEDS FIX

Reviewed `origin/fix/wave6-server-p1s` at `a4bb27f9` against merge-base `80c9ac0`. Line references below are from the **branch head**, read with `git show`; they may differ from the checked-out `main` files. Five of the 13 claims are closed by source inspection; eight remain open.

**Claimed fixes**

1. **Move P1 1 — STILL OPEN: a patch can execute on the target.** `crates/server/src/transfer/transfer-target-worktree.rs:82` invokes `git apply` with the target’s Git configuration intact (`crates/server/src/git/git-command.rs:64`). For example, the target has a configured smudge filter pointing at `./scripts/normalize.sh`. A sender patch changes that script first and then changes a file using the filter. Git writes the changed script and invokes it while writing the second file. The removed setup launch does not stop this path. Apply in an isolated environment with hooks and filters disabled. [Git’s apply implementation](https://github.com/git/git/blob/v2.50.1/apply.c#L4123-L4151)

2. **Move P1 2 — STILL OPEN: expanded output is not bounded.** `crates/server/src/transfer/transfer-patch-check.rs:63` counts binary `literal` sizes, but a copy-only patch has no literal. Three copies of an existing 100 MiB target file pass the patch-size and file-count checks while producing 300 MiB of output. I confirmed that Git’s `--numstat` accepts this copy-only patch. Bound the actual materialized output, including copies.

3. **Move lock — STILL OPEN.** `crates/server/src/rewind/rewind-undo.rs:59` routes file-backed undo to `crates/server/src/checkpoint/checkpoint-restore-steps.rs:54`, which never checks the move lock; `crates/server/src/rewind/rewind-settlement.rs:80` then unhides the old turns. An undo after the move snapshot can therefore change the leaving chat and files. Separately, `crates/server/src/transfer/transfer-moves.rs:92` allows a `dispatch_unknown` run to be locked while `crates/server/src/run/run-reconcile-apply.rs:52` can still append its recovered output. Fence undo and reconciliation against the same move state.

4. **Accounts P1 1 — CLOSED for the reported pairing.** A message queued under Claude and dispatched under a Codex account now recovers using `d.harness` and `d.account_id` together at `crates/server/src/run/run-reconcile-pending.rs:81`. The receipt harness is the fallback for an older dispatch.

5. **Accounts P1 2 — STILL OPEN.** `crates/server/src/run/run-reconcile-pending.rs:116` checks only that the account root exists. If a fresh Claude session ran and the root remains but its `projects` directory or session file disappears, `crates/adapter-claude/src/transcript.rs:43` still returns `NotStarted`, even when `run.started` was recorded. Reconciliation then marks the run failed and can encourage a duplicate send. Missing history after start evidence must remain unknown.

6. **Warm fingerprint `acp_agent` — CLOSED.** `crates/server/src/warm/warm-policy.rs:54` includes the ACP agent ID in the fingerprint, and `:110` compares it for both ordinary and model-in-place reuse. A parked Hermes entry therefore does not match a Gemini request.

7. **ACP P1 1 — STILL OPEN: the permission ceiling is inferred from names.** `crates/adapter-acp/src/acp-mode.rs:60` keeps an agent with no reported modes even under Ask, and `:10` assumes IDs such as `default` mean “asks.” ACP permits agents to omit modes and does not define those IDs’ permission semantics. It also permits mode changes during a session, while `crates/adapter-acp/src/acp-update.rs:30` ignores `current_mode_update`. A valid agent can therefore act automatically while Markhor displays Ask. Use verified per-agent mode semantics and handle mode drift; refuse restrictive settings that cannot be enforced. [ACP session modes](https://agentclientprotocol.com/protocol/v1/session-modes)

8. **ACP P1 2 — CLOSED by source trace.** For a leader that exits while its child remains, `crates/adapter-acp/src/acp-process.rs:31` now peeks without reaping; `:69` kills the owned process group before `:71` waits for the leader. The new regression test exists but was not run.

9. **Continue P1 1 — STILL OPEN: a later pick can raise permissions.** `crates/server/src/handoff/handoff-state.rs:102` guesses whether the current setting was chosen by comparing it with the automatic carry. Start Claude at Auto, switch to OpenCode, which carries Auto-accept edits, explicitly choose Ask and then Auto-accept edits, then switch to Codex. Because the final choice equals the automatic carry, the heuristic restores the original Auto. Persist the user’s explicit ceiling rather than inferring it.

10. **Continue P1 2 — CLOSED for fresh Claude sessions.** `crates/server/src/warm/warm-policy.rs:37` includes session identity in reuse decisions, and `crates/adapter-claude/src/adapter.rs:52` also requires both matching identity and `resume`. A fresh request no longer takes the old parked session.

11. **Continue P1 3 — CLOSED for the reported wrong-agent recovery.** `crates/server/src/queue/queue-claim.rs:115` records the dispatched harness, and `crates/server/src/run/run-reconcile-pending.rs:81` selects it for reconciliation. Claude-queued work actually dispatched on Codex is asked of Codex.

12. **Continue P1 4 — STILL OPEN: delivery settlement can spend another switch.** The original `SessionStarted` path no longer clears the pending switch, but `crates/server/src/handoff/handoff-start.rs:47` clears whichever switch is current when any delivered run settles. An older run’s reconciliation can therefore erase a newer switch before its brief is delivered. The race and fix are detailed below.

13. **Share P1 1 — STILL OPEN: a recognized URL credential can survive.** In chat text being exported, `https://service.example/?token=*visible123` becomes `token=[redacted]*visible123`: `crates/server/src/share/share-redact-embedded.rs:25` treats `*` as the end of the value and retains the entire original credential as the tail at `:90`. Percent-encoded names such as `%74oken` also bypass `:67`. Parse and redact the complete URL parameter value. This finding concerns exported chat text, not secrets merely present in the user’s repository.

**New bugs**

- **P1 — The checked patch can be replaced before Git reads it.** `crates/server/src/transfer/transfer-target-stage.rs:64` permits writes while the inbox is `Staged`; it remains staged until after apply at `:132`. Meanwhile `crates/server/src/transfer/transfer-patch-check.rs:97` reads the path for validation, then Git reads that path again for `--numstat` and again for apply. A peer can replace a same-length safe patch after the checks with a symlink or oversized binary patch. Seal the staged bytes and serialize writes with validation and apply.

- **P1 — The new redactor can stall the server’s single writer.** `crates/server/src/share/share-redact-embedded.rs:49` scans the entire remaining suffix at every character even when no secret prefix starts there. A 200,000-character unbroken line causes about 20 billion character examinations. Handoff preparation calls this redactor before applying its brief budget, inside the single-writer transaction at `crates/server/src/handoff/handoff-admit.rs:29` and `crates/server/src/store/store-handle.rs:78`. The operation’s timeout does not stop its blocking task. Make the scan linear and add a long-line regression check.

- **P1 — Late reconciliation clears a newer handoff.** After restart, reconciliation runs in the background (`crates/server/src/server-start.rs:152`), and agent switching permits a `dispatch_unknown` run (`crates/server/src/handoff/handoff-switch.rs:27`). If the user switches to Codex while the old Claude run is being reconciled, a completed Claude result reaches `crates/server/src/handoff/handoff-start.rs:57`, advances the *current* session and clears Codex’s pending switch. Codex’s next message can arrive without the required brief. Bind settlement to the dispatched agent, session and specific pending switch. An in-memory SQL probe confirmed the unconditional clear.

- **P2 — A mode-less rename bypasses the symlink check.** `crates/server/src/transfer/transfer-patch-check.rs:39` inspects only explicit mode headers. A rename-only patch for an existing `d/link -> /outside` has no mode header, passes the scanner, and Git derives the symlink mode from the existing path when creating `root-link`. I confirmed Git’s parser accepts the rename-only form; source inspection shows the inferred mode. Validate source and destination types, including renames. I did **not** establish a direct outside-checkout write from this case. [Git’s mode handling](https://github.com/git/git/blob/v2.50.1/apply.c#L3560-L3582)

The target’s `git worktree add` also invokes its `post-checkout` hook before the transferred patch is applied (`crates/server/src/transfer/transfer-target-worktree.rs:61`). I did not establish a patch-controlled hook execution path; the filter path above is sufficient to keep move P1 1 open. [Git hook documentation](https://git-scm.com/docs/githooks#_post_checkout)

**Removable code:** once the explicit permission ceiling is persisted, remove `handoff-state.rs`’s `capped` inference. I found no other whole-module deletion that is independently safe.

**Confidence: 90% in NEEDS FIX.** The Git parser and small in-memory models were exercised; branch builds, Rust tests, live agents, and macOS case-folding or outside-write reproduction were not run, as requested.

