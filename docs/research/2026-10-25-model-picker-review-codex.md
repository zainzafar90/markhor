**NO-GO — the picker can send with a different model than it displays.** Findings are pinned to `c6e9823..b45486d`; the shared branch advanced during review.

1. **P1 — Late responses overwrite newer model state.**  
   [use-chat-model.ts:38](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/use-chat-model.ts:38), [model-change.ts:16](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-change.ts:16).  
   Client A saves Opus, but its response is delayed. Client B saves Sonnet; A receives the event and refreshes to Sonnet. A’s older response then writes Opus into the cache and clears `saving`. The next send carries `model: null`, so the server uses Sonnet while A displays Opus. An older in-flight conversation GET can similarly overwrite a successful pick. Both interleavings reproduced with the actual hook and QueryClient.  
   **Fix:** cancel obsolete list requests, reconcile after successful mutations, and snapshot the displayed model into outgoing sends.

2. **P1 — Selecting Default does not reset a resumed OpenCode session.**  
   [model-choices.ts:33](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-choices.ts:33), [queue-claim.rs:111](/Users/zainzafar/projects/fun/zenro/crates/server/src/queue/queue-claim.rs:111), [setup.rs:37](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/setup.rs:37).  
   After an explicit model has been applied, selecting Default stores `"default"`, which becomes `None` at dispatch. The resumed OpenCode path then skips `set_model`; its prompt uses the existing session model. The picker reports Default, but the previous explicit model remains active. This adapter behavior predates the merge; the new Default choice exposes it.  
   **Fix:** explicitly apply the agent’s configured default to resumed sessions. Add an explicit-model → Default → next-turn adapter test. The mock currently masks this by mapping Default directly to `mock-sonnet`.

3. **P2 — Per-command model overrides bypass server validation — inherited gap.**  
   [command-target.rs:12](/Users/zainzafar/projects/fun/zenro/crates/server/src/command/command-target.rs:12), [command-submit.rs:130](/Users/zainzafar/projects/fun/zenro/crates/server/src/command/command-submit.rs:130).  
   The settings endpoint correctly enforces 1–128 ASCII allowlisted characters and rejects leading dashes. The command endpoint never applies that validator to `settings.model`, which this merge now uses for sends during saving. Oversized IDs and control characters can therefore enter accepted receipts and reach adapters. Claude/Pi lack equivalent length/control checks; a NUL-containing argument fails at process creation after acceptance.  
   **Fix:** validate every non-null command override with the shared model validator before persistence. Test both endpoints against length boundaries, control characters and leading dashes. I found no shell-command injection: CLI values are passed as separate arguments, and Claude/Pi reject leading dashes.

4. **P2 — Loading the list can remove the keyboard-focused menu item.**  
   [menu.tsx:151](/Users/zainzafar/projects/fun/zenro/apps/web/src/ui/menu.tsx:151), [model-choices.ts:18](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-choices.ts:18).  
   Open the Codex picker before its probe finishes. The menu focuses “Default”. When results arrive, that becomes “Default (model name)”. Because React keys rows by label, the focused button is replaced; the one-time focus effect provides no restoration. Different providers can also supply identical labels and collide.  
   **Fix:** give menu items stable IDs, use model IDs as keys, and preserve focus through asynchronous updates. Verify with a delayed probe and keyboard navigation.

5. **P2 — A second selection is silently discarded while saving.**  
   [use-chat-model.ts:59](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/use-chat-model.ts:59), [model-picker.tsx:40](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-picker.tsx:40).  
   Pick Opus over a slow connection, reopen the menu, then pick Sonnet. The controls remain actionable, but `choose` returns immediately and the menu closes. The next send still uses Opus. Reproduced in the hook probe.  
   **Fix:** disable model-changing controls while saving, with an accessible pending state, or serialize the latest selection.

6. **P2 — Reopening never refreshes an already-requested model list.**  
   [use-model-list.ts:33](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/use-model-list.ts:33), [model-picker.tsx:32](/Users/zainzafar/projects/fun/zenro/apps/web/src/models/model-picker.tsx:32).  
   `wanted` becomes permanently true. Reopening does not change query enablement or request a refetch. With retries and window-focus refetch disabled, an initial failure remains until another lifecycle event; successful data also remains unchanged after the ten-minute freshness period. QueryObserver probes confirmed both cases.  
   **Fix:** refetch on opening when failed or stale, retaining the existing environment/harness cache key.

7. **P2 — The picker does not reserve a stable layout footprint.**  
   [model-picker.css:5](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/model-picker.css:5), [model-picker.css:53](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/model-picker.css:53), [composer-context.css:56](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/composer-context.css:56).  
   The trigger has only a maximum width. Longer selections—or the asynchronously expanded Default label—can force the wrapping context row onto another line. The inline custom editor adds a 200px input and action buttons inside a non-shrinking agent group; the composer clips overflow. These are source-derived findings, without browser measurements.  
   **Fix:** reserve a consistent responsive trigger slot and place the custom editor in a viewport-constrained overlay, or give the inline group an explicit shrinking/wrapping budget.

8. **P3 — Mock validation accepts wire values the real server rejects.**  
   [mock-models.ts:54](/Users/zainzafar/projects/fun/zenro/apps/web/src/mock/mock-models.ts:54).  
   `modelIdProblem` validates trimmed text, but the mock persists the original value. Consequently `" opus "` succeeds in the mock and is stored with spaces, while the real endpoint rejects it.  
   **Fix:** validate raw API values consistently with Rust; keep trimming at the input boundary. Add settings/model tests for the new mock module.

Verification: **188 focused tests loaded from `b45486d` passed**, including contract fixtures. In-memory probes confirmed pending-send selection, rejection rollback, both cache races, ignored second selections, and failed/stale-list behavior. Typecheck and formatting passed in the shared checkout; lint reported one menu-effect warning. All 36 changed files meet the 200-line limit. No new `any` or coercion casts were found; tests add four `as const` assertions. Several new comments exceed the eight-word limit.

No defect found in the added conversation-list column mapping or Pi’s known-but-disabled route handling.

Confidence: **95% overall**; adapter, focus and layout conclusions remain source-only. No files changed.

Browser automation was blocked because it required approval while this session’s policy is `never`. Cargo tests were blocked by the read-only build lock. Production builds and Rust clippy were not run.

🟡 NO-GO: resolve model correctness findings and verify native/browser behavior.
