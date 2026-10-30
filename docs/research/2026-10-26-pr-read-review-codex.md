NO-GO

- **P1 — PR patches bypass redaction.** [pull-request-diff.rs:96](crates/server/src/pull-request/pull-request-diff.rs:96). A diff containing a GitHub token or credential-bearing URL is cached and returned to paired devices unchanged. `PatchBudget` only applies size limits. **Fix:** redact patch content before truncation, caching and serialization.

- **P1 — Files and patches can be labelled with the wrong head.** [pull-request-read.rs:152](crates/server/src/pull-request/pull-request-read.rs:152), [pull-request-read.rs:167](crates/server/src/pull-request/pull-request-read.rs:167). Diff entries contain no SHA; the server attaches the header’s SHA afterward. A push between reads, independently expiring caches, or diff eviction can return H2’s patch as H1. The client then caches it indefinitely under H1. **Fix:** bind cached diffs to verified base/head identities and verify every fill.

- **P1 — Untrusted PR Markdown inherits automatic network requests.** [pr-comment-view.tsx:9](apps/web/src/pull-requests/pr-comment-view.tsx:9). A PR body or comment containing a Mermaid image node reaches the existing renderer. Mermaid loads that URL during rendering, before SVG validation; the [frame lacks a network-blocking CSP](apps/web/src/markdown/rich-diagram-frame.ts:102). **Fix:** block external network access inside the frame before rendering. This exposes an existing renderer defect through the new PR surface.

- **P1 — Repository identity is not established from the remote.** [pull-request-view.rs:48](crates/server/src/pull-request/pull-request-view.rs:48), [pull-request-graphql.rs:18](crates/server/src/pull-request/pull-request-graphql.rs:18). Inherited `GH_REPO` overrides checkout selection. Reads can therefore expose another repository’s PRs through this project’s routes to any authenticated paired device. Checking the returned URL’s host does not establish repository identity. **Fix:** resolve and validate the selected remote, pass its identity explicitly to every command, and include it in cache keys.

- **P2 — Truncated checks can falsely report passing and ready.** [pull-request-checks.rs:44](crates/server/src/pull-request/pull-request-checks.rs:44). Only the first 100 contexts determine the summary. If check 101 fails, the header can still say “Ready to merge.” **Fix:** obtain the complete rollup state/counts or paginate before asserting success.

- **P2 — Deadlines do not bound the complete operation.** [pull-request-read.rs:89](crates/server/src/pull-request/pull-request-read.rs:89), [pull-request-gh.rs:73](crates/server/src/pull-request/pull-request-gh.rs:73). Cache waits, rate-limit probes and head-agreement rereads can exceed the required 15 seconds and the browser’s 25-second timeout. The shared runner also [waits for exit outside its timer](crates/server/src/git/git-capped.rs:86). **Fix:** bound the entire lifetime, including exit and follow-up calls, and kill/reap the process group on expiry.

- **P2 — Failed reads are neither shared nor cooled down.** [pull-request-cache.rs:54](crates/server/src/pull-request/pull-request-cache.rs:54). When the first device’s load fails, the waiting device starts another load. Rate-limited requests repeatedly invoke both the original command and `rate_limit`, despite knowing the reset time. **Fix:** share failed in-flight results and honor reset times for automatic reads while preserving explicit Refresh.

- **P2 — Another device’s refresh causes hidden, unrelated reads.** [env-invalidation.ts:94](apps/web/src/environments/env-invalidation.ts:94). Every `pr.updated` invalidates the environment’s entire PR family. Active queries refetch even when the browser is hidden; expired server entries then invoke `gh`. **Fix:** target the event’s repository/number and defer hidden observers. An in-memory probe confirmed both unrelated queries refetched with focus disabled.

- **P2 — Reload does not retry a failed patch.** [pr-queries.ts:97](apps/web/src/pull-requests/pr-queries.ts:97). A timeout is returned as cached query data with infinite freshness. Reload refreshes detail/checks but leaves that failed patch untouched when the head is unchanged. **Fix:** explicitly retry or invalidate failed patch entries. The probe confirmed patch calls remained at one after Reload.

- **P2 — Check polling does not trigger the moved-head banner.** [pr-detail-state.ts:85](apps/web/src/pull-requests/pr-detail-state.ts:85). Polling can discover H2 while `moved` still compares only the unchanged detail header against H1. Overview gives no new-commits notice. **Fix:** include the polled checks’ head in movement detection.

- **P2 — Large-diff rejection loses the whole file list.** [pull-request-diff-read.rs:14](crates/server/src/pull-request/pull-request-diff-read.rs:14). When GitHub refuses the raw diff, there is no paged-files fallback; Files becomes `gh_unreachable` before the 500-file cap can help. **Fix:** add a bounded fallback through `gh api`, retaining head verification and explicit cut counts.

- **P2 — Cache limits do not enforce the memory budget.** [pull-request-state.rs:45](crates/server/src/pull-request/pull-request-state.rs:45), [pull-request-cache.rs:80](crates/server/src/pull-request/pull-request-cache.rs:80). Twenty conversations with 100 × 16 KiB comments retain 31.25 MiB of bodies alone. Additionally, when every slot is in flight, eviction removes nothing and insertion still exceeds capacity. **Fix:** enforce byte budgets and bounded admission, then trim completed entries.

- **P3 — Exported query factories omit return annotations.** [pr-queries.ts:47](apps/web/src/pull-requests/pr-queries.ts:47). This violates ENGINEERING.md’s explicit exported-return-type rule. **Fix:** annotate the query factories.

Verification: 62 focused web tests, typecheck, lint and formatting passed; two in-memory probes confirmed the hidden-refetch and patch-retry defects. Rust/build, live GitHub and browser/S29 gates were not run. No files changed.

Confidence: **90%**, based on traced source paths and focused execution.

