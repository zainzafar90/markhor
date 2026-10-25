**NO-GO — four correctness issues and one layout risk in `db56db9..11504ca`.**

1. **P2 — The new replies break existing clients.**  
   [usage-summary.rs:42](/Users/zainzafar/projects/fun/zenro/crates/contract/src/usage-summary.rs:42), [usage-limits.rs:44](/Users/zainzafar/projects/fun/zenro/crates/contract/src/usage-limits.rs:44)  
   An older browser tab, or UI served by an older paired host, rejects the enriched `/v1` replies. Running the actual `db56db9` validators against the new fixtures produced `unknown field "partial_runs"` and `unknown field "source"`. Limits fail to load; summaries fail once they contain rows.  
   **Fix:** Version or explicitly negotiate the enriched replies while preserving the existing shape for older clients. Test compatibility in both directions.

2. **P2 — Old-server fallback still presents unknown completeness as exact.**  
   [usage-summary-model.ts:32](/Users/zainzafar/projects/fun/zenro/apps/web/src/usage/usage-summary-model.ts:32), [usage-summary-model.test.ts:81](/Users/zainzafar/projects/fun/zenro/apps/web/src/usage/usage-summary-model.test.ts:81)  
   The parser correctly converts missing `partial_runs` to `null`, but `isLowerBound()` immediately converts that uncertainty to zero. With `unknown_runs: 0`, a reproduced older-server response displayed `400`, tooltip `400 tokens`, and no lower-bound marker. The generic footer does not qualify those individual cells. The new test explicitly preserves this behavior.  
   **Fix:** Preserve unknown completeness through rendering, qualify affected rows and tooltips, and replace the assertion requiring `isLowerBound(older) === false`. This violates ENGINEERING.md’s distinction between unknown and zero.

3. **P2 — Unknown-outcome runs never refresh an already-open Tokens row.**  
   [env-invalidation.ts:29](/Users/zainzafar/projects/fun/zenro/apps/web/src/environments/env-invalidation.ts:29)  
   Load an idle chat’s usage, then run a turn that emits `run.started` followed by `run.dispatch_unknown`. The server records this outcome without `run.ended` ([run-record.rs:158](/Users/zainzafar/projects/fun/zenro/crates/server/src/run/run-record.rs:158)), so neither event invalidates chat usage. There is no polling or window-focus refresh. A QueryObserver reproduction retained `No runs yet` with only the original request, although the endpoint would now count the started run as unknown.  
   **Fix:** Invalidate on `run.started` and `run.dispatch_unknown`, alongside `run.ended`. Add a test covering a run that never emits `run.ended`.

4. **P2 — Failed refreshes silently preserve an apparently successful Tokens value.**  
   [chat-usage-row.tsx:11](/Users/zainzafar/projects/fun/zenro/apps/web/src/usage/chat-usage-row.tsx:11)  
   Cached data wins before the error and paused-state checks. If the refresh after a completed turn times out, React Query retains the previous data; the row hides the failure and offers no retry or stale indication. Reproduced: `isError: true`, error `request timed out`, displayed value `No runs yet`. This bypasses the explicit refresh-state handling added to the usage page.  
   **Fix:** Retain the cached value with visible stale/error/offline status and a retry action. Test an initial successful read followed by a failed invalidation refresh. This violates ENGINEERING.md’s error-state requirements.

5. **P3 — Keeping the Tokens element mounted does not prevent layout shift.**  
   [chat-usage-row.tsx:34](/Users/zainzafar/projects/fun/zenro/apps/web/src/usage/chat-usage-row.tsx:34), [session-details.css:7](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/session-details.css:7), [session-details.tsx:54](/Users/zainzafar/projects/fun/zenro/apps/web/src/git/session-details.tsx:54)  
   The row has no reserved height. In the default 320px panel, a value such as `≥41.2K input · ≥1.86M output · 1 run` can wrap beyond the single-line `Counting…`, moving subsequent content. The entire row also appears only after `workspace.summary` arrives. This finding is based on source inspection; no browser measurement was run.  
   **Fix:** Mount the row using the selected conversation ID and reserve consistent space for its loaded presentation. Verify delayed responses at desktop and phone widths.

The server fold keeps unknown and partial counters disjoint. An in-memory probe using the committed DDL and SQL confirmed indexed lookups and one latest usage snapshot per started run, including multiple turns, interrupted runs and recovered runs with a recorded start. Source tracing supports the intended 400/404 mapping and adapter limits-source selection. Server-switch and paused-placeholder tests passed.

**Verification:** 198 focused/contract web tests passed, plus TypeScript, formatting, Rust formatting and diff checks. Lint completed with one warning outside this diff. Rust integration tests/clippy, production build and browser layout checks remain unrun. HEAD advanced during review; the reviewed usage files still match `11504ca`.

**Confidence: 95% in the reproduced logic findings; 85% in the source-based layout finding.** No files changed.

🟢 Review complete; findings are pinned to the requested merge.
