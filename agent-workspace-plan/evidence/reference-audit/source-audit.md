# Markhor reference-source audit

Date: 23 October 2026 (UTC).

Completed the expanded audit: **all six design-reference codebases plus four native integration repositories are accounted for.** Identities match Markhor’s ledger and source pins. DeepSeek Harness is explicitly `deepseek-ai/deepseek-harness`; its identity needs no clarification.

Inspection used pinned source files and test definitions. **No reference code, tests, benchmarks or provider calls were executed. No Markhor files were modified.**

| Verified repository | Commit inspected | Root license |
|---|---|---|
| `pingdotgg/t3code` | [`66ee628e0875b2b735b199f42e6151e347833637`](https://github.com/pingdotgg/t3code/tree/66ee628e0875b2b735b199f42e6151e347833637) | MIT |
| `zeronsh/zeron` | [`dd0c36fa3ec1e269a630562179e655b1ed26f0a0`](https://github.com/zeronsh/zeron/tree/dd0c36fa3ec1e269a630562179e655b1ed26f0a0) | MIT |
| `generalaction/emdash` | [`029ef2cc1f718120086c1dcf7690fb4d5227694d`](https://github.com/generalaction/emdash/tree/029ef2cc1f718120086c1dcf7690fb4d5227694d) | Apache-2.0 |
| `stablyai/orca` | [`4ed7fb08af74b48813b1ef99facb3cdbdd297b2a`](https://github.com/stablyai/orca/tree/4ed7fb08af74b48813b1ef99facb3cdbdd297b2a) | MIT |
| `deepseek-ai/deepseek-harness` | [`687f282e8625c6b8d11ff58211a90524be2e4317`](https://github.com/deepseek-ai/deepseek-harness/tree/687f282e8625c6b8d11ff58211a90524be2e4317) | MIT |
| `earendil-works/pi` | [`36be9c612e64082a4f0d4d0a94706c38ecbc20a1`](https://github.com/earendil-works/pi/tree/36be9c612e64082a4f0d4d0a94706c38ecbc20a1) | MIT; research only |
| `openai/codex` | [`6aaac694803004a63c6f393d153c96d22521a6b9`](https://github.com/openai/codex/tree/6aaac694803004a63c6f393d153c96d22521a6b9) | Apache-2.0 |
| `anomalyco/opencode` | [`843a6c514e606b436a7fe713422ace0a93ad3d61`](https://github.com/anomalyco/opencode/tree/843a6c514e606b436a7fe713422ace0a93ad3d61) | MIT |
| `anthropics/claude-code` | [`65823ec0034ed0aa0266bc43903fefd3ff94a327`](https://github.com/anthropics/claude-code/tree/65823ec0034ed0aa0266bc43903fefd3ff94a327) | All rights reserved; Commercial Terms |
| `anthropics/claude-agent-sdk-typescript` | [`82e441ed7669834e2f33e436e4e1c3a4f660a4ca`](https://github.com/anthropics/claude-agent-sdk-typescript/tree/82e441ed7669834e2f33e436e4e1c3a4f660a4ca) | All rights reserved; Commercial Terms |

Codex and OpenCode maps use the ledger’s selected installed-release commits, rather than its discovery HEADs.

**T3 — command orchestration and chat UI**

`packages/client-runtime/src/operations/commands.ts:startThreadTurn` creates a command identity → `Orchestrator.dispatchWithReceipt` serializes per thread → [`EventSink.commitCommandEffect`](https://github.com/pingdotgg/t3code/blob/66ee628e0875b2b735b199f42e6151e347833637/apps/server/src/orchestration-v2/EventSink.ts#L640) transactionally commits events, projections, receipts and outbox effects → workers invoke providers → provider events return through ingestion.

`ThreadTimeline.tsx` isolates live subscriptions; `MessagesTimeline.tsx` uses stable virtualized rows; `state/threads.ts:loadEarlier` rejects stale cursor completions.

Useful lessons: commit/publication ordering, server-driven queues and stale-response protection. Avoid copying `CommandPolicy.ts`’s automatic steer/interrupt choices. The inspected package also depends on `provider-pi`, so whole-product adoption conflicts with Markhor. History paging permits oversized turns and reads full-thread metadata before selecting payloads.

Tests inspected: `threadHistoryPaging.test.ts`, `ThreadTransportPerformance.test.ts`, `threads-sync.test.ts`, `MessagesTimeline.browser.test.tsx`. These define paging, replay and rendering checks; no measured performance established. Provider internals, ownership containment and complete retry safety remain uninspected.

**Zeron — detached engine and transcript preparation**

`managed.rs` detaches and locks the engine; `EngineCore` assembles document storage, journals and sessions; `SessionsEngine` launches per-session Tokio tasks. UI subscriptions prepare transcript rows off-thread. `SessionDoc::read_opening_tail` bounds initial materialization by parts; client tracking reuses unchanged decoded entries.

These are useful engine/UI and huge-message lessons, but full history subsequently loads and several update paths scan the entire transcript. Session tasks remain inside one engine, unlike Markhor’s proposed independent services.

A significant policy mismatch: [`recover_stale`](https://github.com/zeronsh/zeron/blob/dd0c36fa3ec1e269a630562179e655b1ed26f0a0/crates/engine/src/sessions.rs#L1331) automatically redispatches recent crashed prompts. Transcript deduplication does not prevent repeated external effects. Journal publication also permits broadcast after append failure.

Tests inspected include `background_engine.rs`, `restart_resume.rs`, process-tree tests, transcript preparation tests and iOS scroll-performance definitions. None ran; some live tests are ignored/usage-bearing. Full adapters, ARM64 operation and profiler results remain uninspected.

**Emdash — workspace lifecycle, attachments and virtualization**

`workspace-registry/node/runtime.ts` schedules creation; `create-worktree.ts` performs inspect → resolve → add → configure → verify. `copy-artifacts.ts` preserves configured ignored paths using staging and copy-on-write fallback. `local-attachment-store.ts` publishes staged uploads through rename. ACP session materialization distinguishes saved pointers from successfully restored native sessions.

The Fenwick-tree virtualizer and revision-aware transcript state are useful. However, session-manager history paging filters/sorts the full in-memory transcript first.

Do not inherit [`delete-worktree.ts`](https://github.com/generalaction/emdash/blob/029ef2cc1f718120086c1dcf7690fb4d5227694d/packages/core/src/runtimes/workspace-registry/node/delete-worktree.ts#L24): it intentionally force-removes dirty/unpushed worktrees after client confirmation.

Tests inspected cover worktree creation/deletion contracts, pointer persistence, attachment crash recovery and virtualizer resizing/prepend. Performance stories are harnesses, not results. Remote transport, preview isolation, provider containment and ARM64 operation remain uninspected.

**Orca — mobile reconnect and uncertain delivery**

`mobile/src/transport/stable-logical-rpc-client.ts` separates logical subscriptions from replaceable connections, generation-fences old callbacks and preserves mutation delivery ambiguity. `use-mobile-native-chat-controller.ts` gates writes by connection/session ownership. `journal-restart-reconciliation.ts` uses native history to narrow unknown outcomes without dispatching.

The strongest lesson is distinguishing subscription replay from mutation replay. The inspected [transport test](https://github.com/stablyai/orca/blob/4ed7fb08af74b48813b1ef99facb3cdbdd297b2a/mobile/src/transport/stable-logical-rpc-client.test.ts#L169) expressly prevents resending an ambiguous mutation after replacement.

Other inspected tests cover journal reconciliation and daemon endpoint ownership. Endpoint exclusivity does not prove provider-descendant containment. Relay infrastructure, full headless lifecycle and rendering benchmarks remain uninspected.

**DeepSeek Harness — persistence and projection checkpoints**

`session-persistence/src/handle.ts` exposes read/append/flush/close boundaries. JSONL storage serializes contiguous writes, repairs torn tails and separates append acceptance from durability. `lease.ts` uses kernel ownership without expiry takeover. Projection checkpoints carry version/watermark state; cache publication follows authoritative-log flushing.

Useful lessons: explicit durability barriers, disposable projections and lifecycle identity. Important limitation: [`cache.spec.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/687f282e8625c6b8d11ff58211a90524be2e4317/packages/session/session-projection-cache/tests/cache.spec.ts#L741) explicitly tests traversing the complete supplied log while skipping already-folded events. JSONL reads also load before slicing. This accelerates folding; it does not establish bounded loading.

Tests inspected cover checkpoint failure recovery, malformed-record salvage and two-process lock/SIGKILL takeover. A log-writer lock does not exclude surviving tool effects. Agent loop, frontend, deployment and performance results remain uninspected. DeepSeek’s separate KV-cache documentation is a provider reference, not this persistence implementation.

**Pi — history/context separation, research only**

[`packages/coding-agent/src/core/session-manager.ts`](https://github.com/earendil-works/pi/blob/36be9c612e64082a4f0d4d0a94706c38ecbc20a1/packages/coding-agent/src/core/session-manager.ts) stores append-only `id/parentId` entries and an active leaf. Branch-path projection builds compaction-aware model context while retaining original history. `_persist()` writes the first conversation before waiting for assistant output.

Useful conceptual separation: retained history, selected branch and model context. Its inspected synchronous append path does not establish transactional command receipts, explicit fsync or cross-process execution ownership; entries accumulate in memory.

Tests inspected: session-manager `tree-traversal.test.ts`, `file-operations.test.ts`, `build-context.test.ts`. Agent loop, tools and concurrent-process guarantees remain uninspected. **No Pi runtime adoption is proposed.**

**Codex — native app-server boundary**

`codex-rs/app-server/src/request_processors/turn_processor.rs` loads native threads and forwards start/steer/interrupt operations. [`turn_steer_inner`](https://github.com/openai/codex/blob/6aaac694803004a63c6f393d153c96d22521a6b9/codex-rs/app-server/src/request_processors/turn_processor.rs#L1045) requires an expected turn ID and returns mismatch/non-steerable errors. `thread_lifecycle.rs` tracks native events before translation and recognizes terminal completion/abortion.

`tests/suite/v2/turn_steer.rs` defines active-turn, input-limit and continuation checks. Preserve these native identities/errors in M0 probes. This source does not establish Markhor receipts, ownership containment or permitted hosted authentication. Desktop Codex visual implementation was not inspected.

**OpenCode — selected v2 native service**

`packages/server/src/handlers/session.ts` forwards explicit prompt identity/delivery to core admission. `core/src/session/session.ts` reconciles existing identity before admission; `run-coordinator.ts` coalesces work into one process-local execution.

[`server/src/event-feed.ts`](https://github.com/anomalyco/opencode/blob/843a6c514e606b436a7fe713422ace0a93ad3d61/packages/server/src/event-feed.ts) bounds subscriber queues and fails overflow; subscription code streams live events without a persisted replay cursor. Reconnect therefore needs reconciliation. Prompt delivery defaults to steer in the inspected service; Markhor must send its intended semantics explicitly.

Tests inspected: `event-feed.test.ts` and `session-run-coordinator.test.ts`, including overflow isolation and concurrent resume joining. Cross-process ownership, live resume, auth and ARM64 behavior remain unverified.

**Claude Code and Claude SDK — explicit source-availability limits**

The pinned Claude Code public tree provides release metadata, plugins and examples, not the native runtime implementation needed to inspect execution ownership or resume internals. That coverage remains unavailable from this repository.

The SDK public tree includes actual session-store examples. `examples/session-stores/redis/src/RedisSessionStore.ts` transactionally appends entries/index metadata; `shared/conformance.ts` defines ordering, isolation and deletion checks. Its `load()` reads the entire list, unsuitable as proof of bounded UI history access. SDK loop, cancellation, approvals and authentication implementation were not inspected; example-store tests do not prove them.

Both repositories’ `LICENSE.md` files specify reserved rights and Commercial Terms. No open-source implementation-copy permission is assumed.

MIT reuse requires retained copyright/permission notices; Apache reuse requires its applicable license, notice and modification obligations. Dependency and asset terms were not exhaustively audited; T3 and Zeron have additional third-party notices/configuration.

For M0/M1, the concrete lessons support stronger fixtures for uncertain delivery, stale generations, publication ordering, feed overflow, huge individual messages and full-history loading. **They do not justify changing Markhor’s architecture or accepting any runtime gate.**

Some oversized recursive-tree reads failed with `Transport closed`; scoped tree/file reads recovered. No action was denied and no mutation outcome is uncertain. The remaining substantive coverage gap is unavailable Claude runtime/SDK implementation source, plus deliberately unperformed live, CI, ARM64 and benchmark verification.
