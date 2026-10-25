**NO-GO — `c5bbb95` does not fully resolve all seven earlier findings.** Reviewed against first parent `abd0c3e`. No files changed.

1. **P1 — Claude Default overrides the user’s configured model.**  
   [model-arg.rs:17](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/model-arg.rs:17), [launch.rs:117](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/launch.rs:117).

   With `settings.json` selecting Haiku and `ANTHROPIC_MODEL` unset, a fresh Default chat honors Haiku. Its next resumed turn receives `--model default`, which selects Claude’s runtime default instead. It overrides the transcript **and** the settings model.

   I confirmed both branches in installed Claude 2.1.310’s startup and restoration code, and exercised its extracted startup resolver with isolated dependencies. This agrees with the [documented precedence and Default semantics](https://code.claude.com/docs/en/model-config#setting-your-model). The gap is already recorded in [problems-log.md:39](/Users/zainzafar/projects/fun/zenro/docs/problems-log.md:39).

   **Fix:** resolve the effective native configured model and pass that explicit override on resume. Use `default` only when no configured model applies. Test settings-based defaults as well as environment-based defaults.

2. **P2 — A successful GET still clears an unresolved write too early.**  
   [model-saver.ts:89](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-saver.ts:89), [model-saver.ts:107](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-saver.ts:107).

   Reproduced using the actual saver and QueryClient:

   - Cache is Haiku, revision 0.
   - Choose Opus, then choose Haiku again.
   - Opus times out while its server operation remains pending.
   - A GET overtakes that operation and returns Haiku, revision 0.
   - The saver clears uncertainty, skips the queued Haiku because it matches the cache, and becomes **idle**.
   - The original request subsequently commits Opus. The latest selection is silently lost.

   Revision checking protects competing mutations; it cannot protect a successor that was skipped. A separate probe also resumed a queued Sonnet POST before the original outcome was known.

   **Fix:** retain the attempted model and base revision. An unchanged GET must leave the operation unresolved. Resume only after a definitive outcome or revision evidence that prevents the original request from changing state.

3. **P2 — Ordinary explicit Codex resumes now discard other persisted model settings.**  
   [wire.rs:119](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/wire.rs:119), [session.rs:117](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/session.rs:117).

   The merge supplies `model` on `thread/resume` for **every explicit-model continuation**, including an unchanged selection. Native Codex interprets that more broadly than replacing the model: its [resume implementation skips restoring persisted model, provider and reasoning effort when a model override exists](https://github.com/openai/codex/blob/6aaac694803004a63c6f393d153c96d22521a6b9/codex-rs/app-server/src/request_processors/thread_processor.rs#L243).

   For example, a thread retaining provider A and high effort can resume under the current configuration’s provider B and medium effort, although the user kept the same explicit model. Previously, Zenro resumed first and supplied the model on `turn/start`.

   **Fix:** scope the resume-model override to Default resets. Preserve ordinary explicit resumes and continue passing their selected model on `turn/start`. Add coverage where persisted provider/effort differ from current configuration. This finding is source-derived; no live Codex turn was run.

4. **P2 — Failed-probe retry still misses palette opens after remount.**  
   [model-list-query.ts:29](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-list-query.ts:29), [model-picker.tsx:76](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-picker.tsx:76), [use-model-list.ts:46](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/use-model-list.ts:46).

   After navigation remounts the picker, `wanted` starts false. The command palette opens it through a programmatic `.click()`, without first hovering or focusing the trigger. `refresh()` therefore runs while the query is disabled; TanStack skips its refetch. Enabling it afterward also skips fetching because the cached HTTP-200 failure is still fresh.

   A QueryObserver probe reproduced **zero new requests**, retaining the unavailable-model result. The added tests keep their observers enabled and miss this transition.

   **Fix:** invalidate the failed cached result before enabling, or refetch through the observer after enabling. Test disabled → palette open → enabled.

5. **P2 — Revision lookup introduces repeated scans across settings history.**  
   [conversation-settings.rs:17](/Users/zainzafar/projects/fun/zenro/crates/server/src/conversation/conversation-settings.rs:17), [conversation-list.rs:86](/Users/zainzafar/projects/fun/zenro/crates/server/src/conversation/conversation-list.rs:86).

   Every listed chat runs a correlated `MAX(seq)` query. The existing journal indexes do not cover conversation plus settings-event sequence. SQLite uses `journal_by_type`, repeatedly searching settings events belonging to other chats.

   An in-memory SQLite probe using the exact revision expression and repository journal indexes took approximately **0.90 seconds for 1,000 chats and 20,000 settings events**. Adding a suitable partial index reduced the same query to approximately **0.0005 seconds**, with identical results. These are isolated SQL timings, not HTTP benchmarks.

   **Fix:** add a migrated partial covering index on `journal(conversation_id, seq)` restricted to `conversation.settings_changed`.

6. **P2 — The saver map grows permanently with visited chats.**  
   [model-saver-owner.ts:5](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-saver-owner.ts:5), [model-saver-owner.ts:19](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-saver-owner.ts:19), [model-saver.ts:153](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-saver.ts:153).

   Every mounted chat registers an entry, even without a selection change. Unsubscribing removes listeners but never releases the saver or its dependencies. There is no eviction or environment cleanup.

   An isolated probe created and unsubscribed **20,000 savers**. All remained reachable after garbage collection; heap growth was about **21 MiB**.

   **Fix:** release idle, unobserved entries, optionally after a short grace period. Preserve in-flight and unresolved savers so cleanup cannot recreate the original remount race.

7. **P3 — OpenCode’s Default label can still name another project’s model. Existing, documented gap.**  
   [model-list.rs:28](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/model-list.rs:28), [model-choices.ts:25](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-choices.ts:25).

   Project B now correctly resets execution using B’s directory, but the catalogue still obtains its default without a directory. The picker can consequently display `Default (Alpha)` from project A while B runs Beta. This remains recorded in [problems-log.md:40](/Users/zainzafar/projects/fun/zenro/docs/problems-log.md:40).

   **Fix:** obtain and cache the Default label per directory, or display plain `Default` until a directory-specific model is known.

8. **P3 — Small explicit ENGINEERING rule violations remain.**  
   New comments exceed the eight-word limit at [model-saver.ts:75](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-saver.ts:75), [model-saver-test-rig.ts:67](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-saver-test-rig.ts:67), [OpenCode model-list.rs:34](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/model-list.rs:34), and [conversation-settings.rs:71](/Users/zainzafar/projects/fun/zenro/crates/server/src/conversation/conversation-settings.rs:71). The exported `rig()` also lacks an explicit return type.

   These fail [ENGINEERING.md:45](/Users/zainzafar/projects/fun/zenro/ENGINEERING.md:45) and [ENGINEERING.md:82](/Users/zainzafar/projects/fun/zenro/ENGINEERING.md:82). **Fix:** shorten those comments and annotate the helper’s return type.

**Disposition of the seven earlier findings**

| Earlier finding | Result |
|---|---|
| 1. Claude/Codex Default retains previous model | **Partial.** Transcript reset addressed; Claude ignores settings-based defaults. Codex also introduces finding 3. |
| 2. OpenCode reset uses wrong directory | **Addressed in source.** `request.cwd` reaches the native directory header. Rust integration test unrun. |
| 3. Unmounted saver overwrites newer selection | **Fixed in focused tests.** One queue survives remounts; its lifetime now needs cleanup. |
| 4. Late POST reply replaces newer observed state | **Fixed in focused tests.** Lower-revision replies cannot replace newer cached settings. |
| 5. Queue continues past unknown outcome | **Partial.** Pauses until a GET, but that GET is insufficient evidence. |
| 6. Reopening does not retry probe failures | **Partial.** Normal enabled-query reopen works; palette/remount case remains. |
| 7. Outside dismissal steals focus | **Addressed in source.** Outside dismissal avoids explicit-cancel refocusing. Browser verification remains outstanding. |

The **server revision mechanism itself looks correct in source**. The writer mutex and `BEGIN IMMEDIATE` serialize revision comparison, mutation and journal append ([store-handle.rs:74](/Users/zainzafar/projects/fun/zenro/crates/server/src/store/store-handle.rs:74)). Two different writes from one revision cannot both change settings. Replaying an older request after another value change conflicts; replaying matching values returns the current revision without appending. Ordinary chat events do not move the settings revision. Rebuild replays settings while preserving journal sequence numbers, so the derived revision remains stable ([rebuild-projections.rs:71](/Users/zainzafar/projects/fun/zenro/crates/server/src/rebuild/rebuild-projections.rs:71)). Real concurrent-write and rebuild tests remain unverified.

Codex’s **Default-specific** config/read → model/list fallback correctly supplies an explicit model on resume and turn start. OpenCode’s directory header matches its [native location resolution](https://github.com/anomalyco/opencode/blob/843a6c514e606b436a7fe713422ace0a93ad3d61/packages/server/src/location.ts#L64).

Passed: full web suite, 17 focused model/mock tests, web typecheck, lint, formatting, `cargo fmt --all --check`, and diff whitespace checks. All 52 changed files remain within 200 lines.

Rust settings tests were blocked by read-only access to `target/debug/.cargo-build-lock`. Rust adapter tests, Clippy, production builds, browser interaction checks and live native turns were not run.

**Confidence: 94%** — direct saver/query/GC probes and native-source checks support the findings; Rust runtime and browser gates limit verification.

🟢 Review complete; merge remains NO-GO.

