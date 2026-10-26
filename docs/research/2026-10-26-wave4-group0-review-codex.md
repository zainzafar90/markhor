NO-GO

1. **P2 — Image cap trusts metadata.** [file-image-contract.ts:36](/Users/zainzafar/projects/fun/zenro/apps/web/src/contract/file-image-contract.ts:36)  
   **Scenario:** `size: 1` with valid base64 containing 8,388,609 bytes passes the reader’s checks. The payload exceeds the promised 8 MiB cap.  
   **Fix:** Bound encoded length before scanning, calculate decoded length from padding, and require it to equal `size` and stay within the cap.

2. **P2 — Conversation shape cannot report all truncation.** [pull-request-conversation.rs:53](/Users/zainzafar/projects/fun/zenro/crates/contract/src/pull-request-conversation.rs:53), [pull-request-conversation-contract.ts:49](/Users/zainzafar/projects/fun/zenro/apps/web/src/contract/pull-request-conversation-contract.ts:49)  
   **Scenario:** Capping a 2,000-comment thread loses its true reply count; capping reviews cannot disclose omitted reviews. Neither collection has cut metadata. This prevents the workspace spec’s explicit truncation behavior.  
   **Fix:** Add per-thread comment cuts and `reviews_cut` in Rust, TypeScript and fixtures.

3. **P2 — Contradictory editable-file states pass validation.** [folder-files-contract.ts:135](/Users/zainzafar/projects/fun/zenro/apps/web/src/contract/folder-files-contract.ts:135)  
   **Scenario:** With non-null `exact`, the reader accepts `editable` alongside `truncated: true`, mixed endings, a reference root, or size above 1 MiB. Those states must be read-only under file-editor B5/B6.  
   **Fix:** Reject these combinations and add negative contract tests before consumers rely on `edit`.

4. **P3 — Five files newly exceed the hard 200-line limit.** [ENGINEERING.md:28](/Users/zainzafar/projects/fun/zenro/ENGINEERING.md:28)  
   **Scenario:** This diff increases previously compliant files to: [event-contract.ts](/Users/zainzafar/projects/fun/zenro/apps/web/src/contract/event-contract.ts:181) 211 lines, [mock-git-actions.test.ts](/Users/zainzafar/projects/fun/zenro/apps/web/src/mock/workspace/mock-git-actions.test.ts:202) 223, [event.rs](/Users/zainzafar/projects/fun/zenro/crates/contract/src/event.rs:191) 203, [rebuild-event.rs](/Users/zainzafar/projects/fun/zenro/crates/server/src/rebuild/rebuild-event.rs:65) 204, and [git-actions-merge-methods.rs](/Users/zainzafar/projects/fun/zenro/crates/server/tests/git-actions-merge-methods.rs:184) 201.  
   **Fix:** Split by responsibility or test scenario.

**Both P1 fixes check out at the root by source inspection:** Merge preserves the displayed number/head through confirmation, rejects mismatches, and passes that head to `--match-head-commit`; the shared editor URL builder refuses literal colons. Both viewer P2 fixes also trace correctly. No new credential access or shell interpolation found.

**Confidence: 90%.** Reviewed exactly `33bd903^1 → 33bd903`; `git diff --check` passed and the checkout remains clean. Runtime tests, builds, browser checks and native launches were unrun; the nested execution sandbox was denied.

