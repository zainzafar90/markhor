**NO-GO — `0733801` does not fully fix all eight findings.** Reviewed against first parent `7f93fff`. No source files changed.

1. **P1 — Claude Default still overrides valid native configuration.**  
   [configured-model.rs:33](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/configured-model.rs:33), [configured-model.rs:51](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/configured-model.rs:51), [model-arg.rs:13](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/model-arg.rs:13).

   The resolver handles inherited `ANTHROPIC_MODEL` and the four listed files’ top-level `model` keys, but this remains an approximation of native configuration.

   - **Settings environment:** with inherited `ANTHROPIC_MODEL` unset and user settings containing `"model":"opus"` plus `"env":{"ANTHROPIC_MODEL":"haiku"}`, fresh Default uses Haiku. Resume instead passes `--model opus`, overriding Haiku. Claude applies settings `env` values before selecting its model. [Native environment precedence](https://code.claude.com/docs/en/env-vars#precedence).
   - **Worktrees/subdirectories:** the resolver searches only `cwd/.claude/settings.local.json`. Native Claude also resolves the repository-root local file, using the main checkout’s root for worktrees. A main-checkout local setting selecting Haiku can therefore be missed, allowing a lower-priority user model such as Opus to become the explicit resume override. [Native local-settings locations](https://code.claude.com/docs/en/settings#where-claude-code-keeps-the-local-file-in-a-git-repository).
   - **Managed configuration:** `managed-settings.d`, MDM and server-managed settings remain unread. For example, a drop-in selecting Haiku loses to user-settings Opus once Zenro supplies `--model opus`. [Native managed sources](https://code.claude.com/docs/en/managed-settings#where-each-mechanism-stores-the-policy).

   **Fix:** resolve the effective model using native configuration semantics, including settings environment precedence, native local-file locations and applicable managed sources. Add isolated regression fixtures for these cases. The “closed” entry at [problems-log.md:41](/Users/zainzafar/projects/fun/zenro/docs/problems-log.md:41) should remain open until these gaps are resolved.

   These are source-derived failures, checked against installed Claude 2.1.310’s implementation and current official documentation; no live Claude turn was run.

2. **P3 — An older timer can shorten the saver’s 30-second grace period.**  
   [model-saver-owner.ts:11](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-saver-owner.ts:11), [model-saver-owner.ts:47](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-saver-owner.ts:47).

   Creation schedules an eviction timer. Subscribing does not cancel it, and unsubscribing schedules another timer without replacing the first.

   **Reproduced:** create and subscribe at 0 seconds; unsubscribe at 29 seconds. At 30.001 seconds, the creation timer deletes the entry after only **1.001 seconds unwatched**. A remount receives a different saver within the intended grace period. Busy and unresolved savers remain protected, so this probe did not demonstrate lost writes.

   **Fix:** keep one cancellable eviction timer per owner, cancelling it on subscription and restarting it when the saver becomes settled and unwatched. Add a resubscription/grace-reset test.

3. **P3 — A new comment still violates ENGINEERING’s eight-word limit.**  
   [fake-codex.sh:81](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/tests/fixtures/fake-codex.sh:81).

   The added comment, “like Codex: a model override drops persisted provider and effort,” contains ten words. Consequently, the standards finding remains partially unresolved under [ENGINEERING.md:45](/Users/zainzafar/projects/fun/zenro/ENGINEERING.md:45).

   **Fix:** shorten it to `# resume overrides drop persisted provider and effort`.

**Disposition of all eight original findings**

| # | Finding | Result |
|---|---|---|
| 1 | Claude configured-model resolution | **Partial.** Basic file precedence is implemented; native configuration gaps remain above. Missing files return normally. Warning paths log paths/error kinds, never file contents or parser excerpts. |
| 2 | Timeout replay and pause semantics | **Fixed in web tests and source.** The attempt retains model/base revision; unchanged GETs replay that same pair. A second timeout or failed reread preserves uncertainty and pauses successors. Server dedupe is supported by revision comparison inside the serialized writer transaction. |
| 3 | Codex resume override | **Fixed in source.** Ordinary explicit resumes omit the resume model; Default resolution supplies it. Explicit selections still reach `turn/start`. The new provider/effort regression test is present but Rust execution was blocked. |
| 4 | Palette retry after remount | **Fixed in web tests.** Invalidation survives the disabled → enabled transition; the new test exercises it. |
| 5 | Revision-query index | **Fixed in source and SQL probe.** Fresh initialization and migration install the v12 partial index. Exact list SQL uses it, and undo/reapply preserves revisions. Rust migration tests remain unrun. |
| 6 | Permanent saver retention | **Original leak addressed.** Settled, unwatched entries are released; busy/unresolved entries survive. The grace-period regression above remains. |
| 7 | OpenCode Default label | **Fixed in source.** Catalogue entries all have `is_default: false`, producing plain `Default`. Execution still resolves Default with the chat directory. |
| 8 | ENGINEERING violations | **Partial.** The originally cited comments and exported `rig(): Promise<Rig>` were corrected; the new shell comment violates the same limit. |

The existing remount, late-reply, stale-read and conflict tests still pass. All 44 changed files remain within 200 lines, and `crates/contract` is untouched.

**Verification**

- **Passed:** all **607 web tests**, web typecheck, lint, formatting, production build, `cargo fmt --all --check`, and merge-diff whitespace checks.
- **Passed:** in-memory SQLite checks using repository DDL and exact list SQL: index selection, unchanged revisions across 100 chats, and v12 → undo → reapply.
- **Confirmed regression:** deterministic timer probe reproduced premature eviction.
- **Blocked:** Rust tests could not open `target/debug/.cargo-build-lock` (`Operation not permitted`).
- **Unrun:** Clippy, Rust builds, real-browser interactions and live native-provider turns. The web build passed with dependency directive warnings.

**Confidence: 94% in the NO-GO assessment.** Direct web/SQL/timer evidence supports the conclusions; Rust integration and browser/provider checks limit regression assurance.

🟢 Review complete; merge remains NO-GO.

