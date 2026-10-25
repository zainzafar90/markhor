**NO-GO — `5141e54` does not fully resolve all eight findings.** Reviewed against first parent `11504ca`, including the five named commits.

1. **P1 — Default still retains the previous model in resumed Claude and Codex sessions.**  
   [queue-claim.rs:111](/Users/zainzafar/projects/fun/zenro/crates/server/src/queue/queue-claim.rs:111), [Codex wire.rs:113](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/wire.rs:113), [wire.rs:128](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/wire.rs:128), [Claude launch.rs:116](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/launch.rs:116).  
   Explicit model → Default → next turn converts `"default"` to `None`. Codex receives neither a resume-model override nor a turn-model override. Its pinned implementation [restores persisted model settings when overrides are absent](https://github.com/openai/codex/blob/6aaac694803004a63c6f393d153c96d22521a6b9/codex-rs/app-server/src/request_processors/thread_processor.rs#L243). Claude likewise receives `--resume` without `--model`; its [documented resume behavior](https://code.claude.com/docs/en/model-config#setting-your-model), also confirmed in the installed 2.1.310 code, can restore the transcript’s model. Startup model configuration can override that restoration.  
   **Fix:** implement an explicit native Default reset for both adapters, preserving the effective native configuration. Add explicit → Default → resumed-turn tests. These are remaining adapter gaps, not newly introduced resume behavior.

2. **P1 — OpenCode’s new Default reset uses the wrong project’s configuration.**  
   [setup.rs:42](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/setup.rs:42), [model-list.rs:13](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/model-list.rs:13), [server.rs:96](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/server.rs:96).  
   The shared OpenCode server starts in project A. Project B creates a Default session using B’s directory, but its next turn fetches `/api/model/default` without a directory and forcibly applies that result. OpenCode [falls back to the server process’s working directory](https://github.com/anomalyco/opencode/blob/843a6c514e606b436a7fe713422ace0a93ad3d61/packages/server/src/location.ts), so B can switch to A’s default. This is a regression in ordinary Default resumes across projects.  
   **Fix:** pass `request.cwd` through the default lookup using the directory header or location query. Test two directories with different defaults.

3. **P2 — An unmounted saver can overwrite a newer selection after navigation.**  
   [use-chat-model.ts:22](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/use-chat-model.ts:22), [model-saver.ts:73](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-saver.ts:73), [model-saver.ts:92](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-saver.ts:92).  
   Each hook mount creates its own queue; unsubscribe removes only the listener. Pick Opus, queue Fable, leave and reopen the chat, then pick Sonnet. The old saver can subsequently drain Fable over Sonnet. An in-memory probe using the actual saver reproduced request order **Opus → Sonnet → Fable**, ending with Fable persisted and cached.  
   **Fix:** give each environment/conversation one saver whose lifetime survives composer remounts. Add the navigation/remount interleaving test.

4. **P2 — A late save response still overwrites newer observed state when reconciliation fails.**  
   [model-saver.ts:61](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-saver.ts:61), [model-saver.ts:82](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-saver.ts:82).  
   Client A’s delayed Opus response arrives after A has already refreshed client B’s newer Sonnet selection. The response unconditionally writes Opus into the cache, starts reconciliation without awaiting its result, and marks saving idle. If that GET fails, Opus remains indefinitely. Reproduced with QueryClient: server **Sonnet**, cache **Opus**, saver **idle**, query **error**. Sends now carry Opus consistently with the display, but the newer known state is still lost.  
   **Fix:** prevent unversioned responses from overwriting newer observations; reconcile explicitly and preserve failure/unknown state if reconciliation fails.

5. **P2 — Queueing continues past an unknown write outcome.**  
   [model-saver.ts:56](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-saver.ts:56), [model-saver.ts:77](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-saver.ts:77), [model-saver.ts:83](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-saver.ts:83).  
   If Opus times out while Sonnet is queued, the saver immediately posts Sonnet. Sonnet’s success then clears the earlier uncertainty. If the original Opus request subsequently commits, “latest pick wins” fails. The in-memory probe confirms that the successor starts before the first outcome is known. This conflicts with the unknown-outcome requirement in [ENGINEERING.md:68](/Users/zainzafar/projects/fun/zenro/ENGINEERING.md:68).  
   **Fix:** retain unknown outcomes and pause automatic draining until resolved; use server ordering/revision protection where writes can overtake one another.

6. **P2 — Reopening still does not retry ordinary model-probe failures.**  
   [model-list-query.ts:21](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-list-query.ts:21), [use-model-list.ts:44](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/use-model-list.ts:44), [model-catalog.rs:115](/Users/zainzafar/projects/fun/zenro/crates/server/src/models/model-catalog.rs:115).  
   Probe failures normally arrive as HTTP 200 with `models: null` and `problem`, or a cached list plus `problem`. Query therefore records success, and reopening treats that failed result as fresh for ten minutes. For example, opening OpenCode before its server starts remains stuck after the server becomes available. QueryObserver reproduced **one request after reopening**, with the failure still displayed. The added test instead simulates a rejected query.  
   **Fix:** retry on open when the returned agent has a problem or unknown models, preserving any usable cached list. Test the actual successful HTTP failure payload.

7. **P2 — Dismissing the custom editor steals focus from the clicked control.**  
   [model-custom-input.tsx:77](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-custom-input.tsx:77), [model-picker.tsx:57](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-picker.tsx:57).  
   An outside click closes the automatic popover, calls `onCancel`, then schedules focus back to the model trigger. Clicking Message to resume typing consequently loses focus again. This is source-derived; browser reproduction was blocked.  
   **Fix:** distinguish outside dismissal from explicit Cancel/Escape. Preserve the outside click’s destination; refocus the trigger for explicit cancellation.

**Disposition of the original eight findings**

| Earlier finding | Result |
|---|---|
| 1. Cache races and shown/send mismatch | **Partial.** Loaded-chat sends now snapshot the shown model; reconciliation failure still loses newer state. |
| 2. OpenCode Default reset | **Partial.** Reset exists, but uses the wrong directory across projects. Claude/Codex also need reset handling. |
| 3. Shared endpoint validation | **Fixed in source.** Both call `valid_model_name` before new persistence; receipt replay semantics remain intact. |
| 4. Stable menu IDs and focus | **Addressed in source.** Rows use stable IDs and restore lost focus. Browser verification remains outstanding. |
| 5. Dropped second selection | **Partial.** Normal queueing works; remount and unknown-outcome ordering remain unsafe. |
| 6. Refetch on reopen | **Partial.** Query errors and stale data refresh; agent-level failures do not. |
| 7. Stable footprint/custom editor | **Layout addressed in source:** 168px/120px trigger and constrained top-layer editor. New dismissal-focus regression above. |
| 8. Raw mock validation parity | **Fixed.** Raw spaces/control characters are rejected; input trimming stays at the editor boundary. |

**Rules and verification:** all 30 changed files remain within 200 lines; added block comments meet the eight-word limit. No contract files or dependencies changed. The remaining state, uncertainty and focus issues conflict with ENGINEERING’s ownership and interaction requirements.

Passed: full web suite, 19 focused model tests, typecheck, lint, web formatting, `cargo fmt --all --check`, and diff whitespace checks. Additional in-memory probes reproduced findings 3–6; 768 validation candidates matched the server’s allowlist rule.

Rust validation tests were blocked by the read-only Cargo build lock. Rust adapter tests, Clippy, production builds and live native turns were not run. No files changed. **Confidence: 95% overall; native, focus and layout conclusions are source-level.**

Browser tab inspection was automatically rejected because the tool requires approval and this session’s approval policy is `never`.

