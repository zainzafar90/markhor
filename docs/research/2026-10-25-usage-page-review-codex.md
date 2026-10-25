**NO-GO — two usage correctness issues and two smaller regressions.** Reviewed `ca991c3` and `a430417`, using `b45486d..a430417` to exclude the model picker. Main advanced with unrelated Pi changes during review; the reviewed web files remained unchanged.

1. **P2 — Usage with unknown child consumption is presented as exact.**  
   [usage-summary-model.ts:32](/Users/zainzafar/projects/fun/zenro/apps/web/src/usage/usage-summary-model.ts:32), [usage-summary-fold.rs:26](/Users/zainzafar/projects/fun/zenro/crates/server/src/usage/usage-summary-fold.rs:26)  
   A Codex run can report parent tokens with `completeness: children_unknown`. The existing summary fold discards completeness, leaving `unknown_runs: 0`. The new page consequently displays `100`, with tooltip “100 tokens,” without a lower-bound marker. The generic footer does not identify affected rows.  
   **Fix:** Carry incompleteness through agent/model summaries, retain known counts, and label them as lower bounds. Coordinate the contract change with its integrator; test a run with known parent tokens and unknown children.

2. **P2 — Switching servers temporarily attributes one server’s usage to another.**  
   [usage-queries.ts:45](/Users/zainzafar/projects/fun/zenro/apps/web/src/usage/usage-queries.ts:45), [main-content.tsx:52](/Users/zainzafar/projects/fun/zenro/apps/web/src/shell/main-content.tsx:52)  
   `UsageView` survives an environment change, and unconditional `keepPreviousData` retains the previous environment’s summary. Open server A’s usage, then server B’s uncached usage: B’s header appears above A’s totals—or A’s “No runs yet” state. A real `QueryObserver` probe reproduced this.  
   **Fix:** Key the view by environment, or allow placeholder data only when the previous query belongs to the same environment. Add a server-switch test.

3. **P3 — An offline period change displays a fabricated update timestamp.**  
   [usage-query-status.tsx:41](/Users/zainzafar/projects/fun/zenro/apps/web/src/usage/usage-query-status.tsx:41), [usage-query-status.tsx:56](/Users/zainzafar/projects/fun/zenro/apps/web/src/usage/usage-query-status.tsx:56)  
   Load seven days, go offline, then select 24 hours. Placeholder data has `dataUpdatedAt: 0`; the paused query is neither fetching nor failed. The page retains the weekly data and says “Updated Jan 1, 1970.” Reproduced against the installed query library.  
   **Fix:** Handle paused and placeholder states explicitly. Identify the displayed period, explain that loading awaits connection, and preserve the previous successful timestamp.

4. **P3 — Legacy theme migration introduces another first-paint failure.**  
   [index.html:14](/Users/zainzafar/projects/fun/zenro/apps/web/index.html:14)  
   With a valid old `"light"` or `"dark"` preference and malformed `zenro.theme-vars`, the boot script now parses the irrelevant cache before applying the preference. Parsing throws, leaving the system theme until application JavaScript runs. The previous script applied Light/Dark without reading that cache. Executing both scripts reproduced the regression.  
   **Fix:** Parse the legacy variable cache only for named choices. Add cases where valid Light/Dark preferences coexist with malformed cached variables.

The ten earlier findings were checked individually:

| # | Result | Evidence |
|---|---|---|
| 1. Theme ID collisions | Fixed; distinct labels receive distinct IDs, and import selects the returned ID. | [theme-custom.ts:101](/Users/zainzafar/projects/fun/zenro/apps/web/src/theme/theme-custom.ts:101), collision tests passed. |
| 2. Unscrollable settings | Source fix present: constrained flex sizing and vertical scrolling. Browser verification remains outstanding. | [sidebar-sections.css:38](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/sidebar-sections.css:38) |
| 3. Filtered/paginated palette projects | Fixed within an explicitly disclosed cap. Independent unfiltered query fetched 101 projects across three pages; results beyond 500 are labelled incomplete. | [use-palette-projects.ts:55](/Users/zainzafar/projects/fun/zenro/apps/web/src/palette/use-palette-projects.ts:55), [palette-note.ts:90](/Users/zainzafar/projects/fun/zenro/apps/web/src/palette/palette-note.ts:90) |
| 4. Failed searches shown as empty | Fixed; failure/invalid states precede empty results. | [palette-note.ts:70](/Users/zainzafar/projects/fun/zenro/apps/web/src/palette/palette-note.ts:70), tests passed. |
| 5. Quadratic worktree lookups | Fixed; maps replace per-chat array scans. | [workspace-worktrees.ts:10](/Users/zainzafar/projects/fun/zenro/apps/web/src/shell/workspace-worktrees.ts:10), 10,000-lookup test passed. |
| 6. Selection reranks everything | Fixed. Selection reuses results; query, menu, source and context changes invalidate them. The query combiner also preserved references across selection-only probes. | [palette-model.ts:110](/Users/zainzafar/projects/fun/zenro/apps/web/src/palette/palette-model.ts:110), [use-palette-sources.ts:62](/Users/zainzafar/projects/fun/zenro/apps/web/src/palette/use-palette-sources.ts:62) |
| 7. IME navigation interception | Fixed; composition exits before navigation handling. | [palette-keys.ts:63](/Users/zainzafar/projects/fun/zenro/apps/web/src/palette/palette-keys.ts:63), tests passed. |
| 8. Missing Back/Close controls | Source fix present: labelled buttons and mobile touch sizing. Live focus/assistive-technology checks remain unrun. | [palette-head.tsx:23](/Users/zainzafar/projects/fun/zenro/apps/web/src/palette/palette-head.tsx:23) |
| 9. Menus following clipped anchors | Original scroll case fixed: visibility includes the scrolling container’s bounds. Geometry tests passed; browser behavior remains unverified. | [menu.tsx:47](/Users/zainzafar/projects/fun/zenro/apps/web/src/ui/menu.tsx:47), [placement.ts:75](/Users/zainzafar/projects/fun/zenro/apps/web/src/ui/placement.ts:75) |
| 10. Partial theme persistence | Original quota failure fixed by one atomic record; normal old/new formats and refused writes pass. Finding 4 covers the migration regression. | [theme-choice.ts:72](/Users/zainzafar/projects/fun/zenro/apps/web/src/theme/theme-choice.ts:72) |

Other requested checks:

- Explicit null counts, costs and fractions remain unknown; missing-run totals receive `≥` labels. The child-completeness exception is finding 1.
- Failed background refreshes retain existing summary and limits data, confirmed with query-observer probes.
- Rolling periods match the server contract. Reset parsing handles UTC offsets correctly; absolute timestamps use browser-local time. Passed resets say “awaiting a new reading.”
- An in-memory production build confirms usage rendering, queries, formatters and CSS are deferred. The small [usage API adapter](/Users/zainzafar/projects/fun/zenro/apps/web/src/api/http-api.ts:15) remains in the startup bundle.

All 54 changed files satisfy the 200-line limit; the largest has 196 lines. Nine added comments exceed ENGINEERING’s eight-word maximum, including [theme-choice.ts:63](/Users/zainzafar/projects/fun/zenro/apps/web/src/theme/theme-choice.ts:63) and [theme-custom.ts:100](/Users/zainzafar/projects/fun/zenro/apps/web/src/theme/theme-custom.ts:100); shorten them.

**Verification:** 538 tests passed; typecheck and formatting passed. Lint passed with one existing effect-dependency warning in `menu.tsx`. Vite production bundling passed with `write: false`. Browser layout/focus/first-paint checks, Rust checks and native-provider checks were not run. I made no edits.

**Confidence: 95%**, based on source traces, the passing suite and targeted reproductions.

🟢 Read-only review complete.

