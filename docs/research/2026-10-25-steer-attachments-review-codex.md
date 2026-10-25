**NO-GO for deployment.** Reviewed `git diff a5e0ff6^1 a5e0ff6` against both wave-2 specs and the local T3 `e9d61252` and Zeron `4443e6b` sources. This was a read-only source review; native timing scenarios below were not reproduced against live agents.

1. **P1 — Unknown steer delivery is converted into a retryable turn.** [run-record.rs:139](/Users/zainzafar/projects/fun/zenro/crates/server/src/run/run-record.rs:139), [run-recovery.rs:50](/Users/zainzafar/projects/fun/zenro/crates/server/src/run/run-recovery.rs:50).

    **Failure:** The agent takes a steer, then Zenro crashes before recording `SteerDelivered`. Boot recovery unconditionally requeues it, including when the original run’s outcome is unknown. Resuming the queue executes the steer again. Claude’s native UUID mapping is also memory-only.

    **Fix:** Persist each steer’s native dispatch identity before writing it. Reconcile uncertain deliveries individually; requeue only steers proven undelivered, and expose unresolved outcomes explicitly.

2. **P1 — Concurrent final-chunk retries can replace a completed file with incomplete bytes.** [attachment-upload.rs:58](/Users/zainzafar/projects/fun/zenro/crates/server/src/attachment/attachment-upload.rs:58), [attachment-files.rs:31](/Users/zainzafar/projects/fun/zenro/crates/server/src/attachment/attachment-files.rs:31).

    **Failure:** Two retries can both pass the same offset check before either advances SQLite. After one renames `.part`, the delayed writer can recreate `.part` at the final offset, producing a sparse file. A second finalization can rename that incomplete file over the completed upload. The failed `advance()` comparison does not undo or fence the file write.

    **Fix:** Serialize each upload’s read, write, offset commit, finalization and deletion. Check conditional-update results and verify the completed file’s length before publishing it.

3. **P1 — “Send now” creates two executable copies across a request gap.** [steer-queued.ts:23](/Users/zainzafar/projects/fun/zenro/apps/web/src/steer/steer-queued.ts:23).

    **Failure:** Promotion first creates a new steer, then separately cancels the original queued command. A disconnect, browser crash, second device, or queue dispatch between those requests leaves both executable. The warning cannot prevent execution that already started.

    **Fix:** Add one idempotent server operation that validates the queued command and active run, stores the steer, and removes the queued execution atomically. T3 does this through its server-side [promotion operation](/Users/zainzafar/explore/t3code/apps/server/src/orchestration-v2/Orchestrator.ts:8184).

4. **P1 — Requeued steers cannot use normal queue or recovery controls.** [run-steer.rs:29](/Users/zainzafar/projects/fun/zenro/crates/server/src/run/run-steer.rs:29), [command-resolve.rs:110](/Users/zainzafar/projects/fun/zenro/crates/server/src/command/command-resolve.rs:110), [queue-edit.rs:26](/Users/zainzafar/projects/fun/zenro/crates/server/src/queue/queue-edit.rs:26).

    **Failure:** Requeue changes status but preserves receipt kind `steer`. Cancel, edit, move and unknown-run resolution require `queue_next`. With two missed steers, the first can start while the second remains queued; promoting the second succeeds, but cancelling its old copy always returns 404, so it subsequently runs again.

    **Fix:** Make these operations recognize requeued steer executions by their current state and ownership. Preserve immutable receipts while allowing the same recovery controls as ordinary queued commands.

5. **P1 — An unconfirmed composer steer loses its identity before the next attempt.** [use-composer-steer.ts:60](/Users/zainzafar/projects/fun/zenro/apps/web/src/steer/use-composer-steer.ts:60), [steer-submit.ts:94](/Users/zainzafar/projects/fun/zenro/apps/web/src/steer/steer-submit.ts:94).

    **Failure:** After four unknown replies, the command ID disappears and the text remains. Another click creates a new ID, even if the first steer was accepted. Reload has the same problem. This violates the spec’s same-ID recovery requirement.

    **Fix:** Persist an already-submitted steer attempt until its outcome is definitive. Retry or reconcile that exact ID across clicks and reloads, while retaining the rule that unsent offline drafts are never silently submitted.

6. **P1 — Sending while an approval or question is pending does not decline it.** [steer-gate.ts:73](/Users/zainzafar/projects/fun/zenro/apps/web/src/steer/steer-gate.ts:73), [signals.rs:80](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/drive/signals.rs:80).

    **Failure:** The composer switches Send to Steer, but neither command acceptance nor steering resolves pending approvals/questions. Claude merely writes another user message; denial happens only on Stop. A steer waiting behind a tool that itself awaits approval can remain blocked, and stale approval cards stay pending.

    **Fix:** Coordinate durable steer acceptance with the pending requests’ native denials/skips, in the order required by each adapter. T3 explicitly handles [approval redirection](/Users/zainzafar/explore/t3code/apps/web/src/components/chat/useComposerSend.ts:945).

7. **P1 — OpenCode reconnect recovery loses steered output and can replay an executed steer.** [recover.rs:87](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/recover.rs:87), [reconcile.rs:45](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/reconcile.rs:45).

    **Failure:** After an SSE outage, streamed text is disabled in degraded mode. Snapshot recovery remains anchored to the opening prompt and stops at the next user message—the steer. It therefore misses subsequent output and does not reconstruct missed inbox-delivery acknowledgements. That steer remains eligible for requeue.

    **Fix:** Recover recognized steer IDs and their delivery boundaries from native history, continue through their assistant segments, and stop only at unrelated user input.

8. **P1 — OpenCode can requeue a steer while its original POST still runs.** [steer-inbox.rs:116](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/steer-inbox.rs:116), [steer-drive.rs:162](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/steer-drive.rs:162).

    **Failure:** Taking `posting` drops its `JoinHandle`, detaching the POST. Cancellation can arrive before that POST enqueues anything, or fail/time out, yet finishing continues. The late POST can then start an OpenCode execution while Zenro queues another copy.

    **Fix:** Settle the posting outcome before cancellation, require confirmed retraction, and retain unknown state when retraction cannot be proven. Fence native session reuse until ownership is resolved.

9. **P1 — pi’s completion gap permits a steer to become a separate native run.** [drive-steer.rs:15](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/drive-steer.rs:15), [frames.rs:113](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/frames.rs:113), [turn.rs:123](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/turn.rs:123).

    **Failure:** The adapter remains `Running` between `agent_end` and `agent_settled`. A prompt received while pi has become idle may start another native run, while the old settlement ends Zenro’s run and requeues the steer. Queue clearing is also not acknowledged before parking. This interleaving remains unverified live.

    **Fix:** Track native execution generations and the completion gap. Adopt and await any continuation that actually starts; confirm queue clearing and idle state before parking or requeueing.

10. **P1 — Attachments fail through both remote connection modes.** [http-router.rs:168](/Users/zainzafar/projects/fun/zenro/crates/server/src/http/http-router.rs:168), [peer-route.rs:4](/Users/zainzafar/projects/fun/zenro/crates/server/src/peer/peer-route.rs:4), [cors-policy.rs:11](/Users/zainzafar/projects/fun/zenro/crates/server/src/access/cors-policy.rs:11).

    **Failure:** Hub uploads can create metadata through the conversation route, but PUT is not routed and top-level attachment routes are not forwarded. Direct paired-origin uploads fail PUT preflight because CORS allows only GET/POST. Resume and thumbnail access through the hub also fail.

    **Fix:** Support authenticated PUT through the hub, forward attachment routes, and permit PUT for configured origins. Preserve disposition, `nosniff` and CSP headers through the proxy.

11. **P2 — Mailbox saturation breaks accepted steer order.** [active-runs.rs:64](/Users/zainzafar/projects/fun/zenro/crates/server/src/dispatch/active-runs.rs:64).

    **Failure:** A full mailbox drops an already-durable steer from live delivery. Once capacity returns, a later steer can enter and execute first; the earlier one waits until requeue, possibly indefinitely behind a long-running turn.

    **Fix:** Drain durable pending steers in sequence order with backpressure. Zeron explicitly [reserves mailbox capacity](/Users/zainzafar/explore/comet/crates/engine/src/sessions.rs:1269) instead of treating saturation as failed delivery.

12. **P2 — Bounded channels feed unbounded downstream steer buffers.** [codex-steer.rs:27](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/codex-steer.rs:27), [steer-inbox.rs:32](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/steer-inbox.rs:32), [steer-queue.rs:16](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/steer-queue.rs:16).

    **Failure:** Drivers continuously drain the bounded channels into unrestricted queues, sent ledgers, settled-ID sets and stdin queues. A stalled native consumer or long-lived turn can accumulate arbitrary pending text. OpenCode cleanup then creates one cancellation task per stranded item.

    **Fix:** Bound outstanding count and bytes throughout the pipeline. Leave excess accepted work in SQLite, compact settled identities, and bound cancellation concurrency.

13. **P2 — Deletion can permanently orphan uploaded files.** [attachment-upload.rs:128](/Users/zainzafar/projects/fun/zenro/crates/server/src/attachment/attachment-upload.rs:128).

    **Failure:** SQLite deletion commits before filesystem removal. A crash or removal error leaves files with no row, and sweeps only discover rows. A late admitted writer can also recreate `.part` after deletion.

    **Fix:** Persist a deleting state, fence writers, and retry physical removal before deleting ownership metadata. Add bounded startup reconciliation for sufficiently old orphan files.

14. **P2 — A sweep can delete a resumed upload and has unbounded batch work.** [attachment-sweep.rs:19](/Users/zainzafar/projects/fun/zenro/crates/server/src/attachment/attachment-sweep.rs:19), [attachment-sweep.rs:47](/Users/zainzafar/projects/fun/zenro/crates/server/src/attachment/attachment-sweep.rs:47).

    **Failure:** Expiration is checked when collecting IDs, but not when deleting them. An expired upload can resume and refresh `updated_at`, then still be discarded from the stale list. The entire expired population is also materialized and processed before shutdown is checked.

    **Fix:** Use bounded batches and conditionally reserve deletion against the original expiration predicate under the upload lock. Check shutdown between batches.

15. **P2 — Acknowledged filesystem names are not made crash-durable.** [attachment-files.rs:31](/Users/zainzafar/projects/fun/zenro/crates/server/src/attachment/attachment-files.rs:31), [attachment-files.rs:53](/Users/zainzafar/projects/fun/zenro/crates/server/src/attachment/attachment-files.rs:53).

    **Failure:** `sync_data()` covers file contents, but neither creating `.part` nor renaming it to the final name synchronizes the parent directory. A host/power crash can leave SQLite acknowledging `received` or `ready` while the corresponding filename was not durably published.

    **Fix:** Synchronize the attachment directory after creation and final rename, before committing the corresponding durable database state. Keep that work off Tokio workers.

16. **P2 — Attachment memory is bounded per request, not across requests.** [attachment-routes.rs:60](/Users/zainzafar/projects/fun/zenro/crates/server/src/http/attachment-routes.rs:60), [attachment-serve.rs:25](/Users/zainzafar/projects/fun/zenro/crates/server/src/attachment/attachment-serve.rs:25), [access-auth.rs:54](/Users/zainzafar/projects/fun/zenro/crates/server/src/access/access-auth.rs:54).

    **Failure:** Every upload chunk is buffered and copied into a `Vec`; PUT bypasses the POST-only mutation limiter. Concurrent requests can queue many chunk buffers behind filesystem work. Downloads read entire files into memory, allowing multiple slow consumers to retain large buffers.

    **Fix:** Add aggregate upload admission and PUT limiting, avoid the chunk copy, and stream downloads from bounded file readers. Preserve per-upload serialization.

17. **P2 — Thumbnail validation permits oversized decoded images.** [attachment-input.rs:75](/Users/zainzafar/projects/fun/zenro/crates/server/src/attachment/attachment-input.rs:75).

    **Failure:** A modified client can submit a highly compressed, large-dimension raster below 30 KiB. Signature checks accept it, and every viewing device attempts decoding. The compressed-byte cache budget does not bound decoded pixel memory. Original-image dimensions are also client claims.

    **Fix:** Parse bounded raster headers server-side, enforce the thumbnail’s 320-pixel limit and original-image pixel limit, and reject inconsistent dimensions before serving or dispatch.

18. **P2 — Offline sends lose attachment-group ownership during preparation.** [use-composer-submit.ts:57](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/use-composer-submit.ts:57), [attachment-staging.ts:116](/Users/zainzafar/projects/fun/zenro/apps/web/src/attachments/attachment-staging.ts:116).

    **Failure:** Offline Send permits preparing tiles and immediately clears the shown staging list. Remaining preparation jobs calculate limits from that now-empty list—or from the next draft’s tiles. Oversized groups can bypass client admission, retain excessive prepared blobs, then be rejected wholesale by the server; new-draft files can also incorrectly affect an earlier send.

    **Fix:** Retain a per-send attachment group and its count/byte reservations through preparation and upload. Validate admission independently of the currently visible composer.

19. **P2 — One preparation exception poisons attachment intake for every chat.** [attachment-staging.ts:167](/Users/zainzafar/projects/fun/zenro/apps/web/src/attachments/attachment-staging.ts:167), [attachment-image-client.ts:55](/Users/zainzafar/projects/fun/zenro/apps/web/src/attachments/attachment-image-client.ts:55).

    **Failure:** An exception such as a worker-construction `SecurityError` or unreadable file rejects `preparing`. Subsequent jobs are attached with success-only `.then()`, so they never run and their tiles remain preparing.

    **Fix:** Catch failures per job, settle the tile’s promise, and recover the shared scheduling chain before accepting the next job.

20. **P2 — Staging leaks object URLs and survives session disposal.** [attachment-staging.ts:129](/Users/zainzafar/projects/fun/zenro/apps/web/src/attachments/attachment-staging.ts:129), [app-session.ts:82](/Users/zainzafar/projects/fun/zenro/apps/web/src/app/app-session.ts:82).

    **Failure:** Removing a tile during preparation can revoke nothing, followed by `preparedPatch()` creating an object URL that `update()` discards. Offline `take()` can similarly revoke before a preview exists. Session disposal neither revokes staged previews nor stops preparation, uploads or retry timers.

    **Fix:** Add staging disposal and cancellation, recheck ownership after awaits, and create/revoke previews within the owning entry’s lifecycle. Complete cleanup after any in-flight request settles.

21. **P2 — Codex reads and encodes attachments synchronously on its async driver.** [turn-input.rs:33](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/turn-input.rs:33), [session-open.rs:80](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/session-open.rs:80).

    **Failure:** Opening a turn synchronously reads images, base64-encodes them and serializes the large request from the Tokio driver. A permitted 50 MiB image set introduces blocking disk work and substantial CPU/copy work into that path.

    **Fix:** Prepare the payload in bounded blocking work before entering the driver, or use supported native local-image inputs. T3’s equivalent uses asynchronous filesystem reads.

22. **P2 — Every streamed update rescans the active turn separately for every queued row.** [use-steer-turn.ts:21](/Users/zainzafar/projects/fun/zenro/apps/web/src/steer/use-steer-turn.ts:21).

    **Failure:** `subscribeAny` triggers `newestPrompt()` on text deltas, scanning backward through current-turn blocks. Each queued row installs another copy, alongside active-run lookup. Work grows with both turn length and queued-row count despite unchanged steering eligibility.

    **Fix:** Maintain an indexed active prompt/run in the transcript store, update it on lifecycle changes, and share one derived steer state per conversation.

23. **P2 — Native steer rejection is logged, then silently becomes queue fallback.** [codex-steer.rs:152](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/codex-steer.rs:152), [run-steer.rs:73](/Users/zainzafar/projects/fun/zenro/crates/server/src/run/run-steer.rs:73).

    **Failure:** A native refusal removes the adapter’s pending entry but leaves the durable command `steering`. The composer has already cleared its text, and run completion requeues it as a new turn. Static harness capabilities also cannot represent temporary native compaction restrictions.

    **Fix:** Add a durable refusal outcome and user-visible reason. Distinguish refusal, proven non-delivery and unknown delivery; expose current run availability instead of only static harness capability.

24. **P2 — Codex synthesizes delivery at completion, placing the steer after its answer.** [codex-steer.rs:68](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/codex-steer.rs:68).

    **Failure:** When a steer has a successful response but no matching user-message item, `turn/completed` marks it delivered. The transcript moves its user row after the already-recorded answer. This also substitutes request acceptance for evidence of the actual delivery boundary.

    **Fix:** Require correlated native delivery/history evidence. Preserve an honest unresolved state when that evidence is unavailable, and reconstruct the actual boundary instead of inventing one at completion.

25. **P2 — Missed steers do not automatically run after Stop, failure or restart.** [run-record.rs:139](/Users/zainzafar/projects/fun/zenro/crates/server/src/run/run-record.rs:139), [run-record.rs:171](/Users/zainzafar/projects/fun/zenro/crates/server/src/run/run-record.rs:171).

    **Failure:** Missed steers enter the ordinary queue, which is immediately paused on these outcomes. They remain there until manual intervention, contrary to steer B8. The restart test checks `Queued`, not eventual execution.

    **Fix:** Implement B8 for steers proven undelivered after the original execution is fenced/reconciled. Keep uncertain cases explicit as described in finding 1.

26. **P2 — Claude silently converts accepted images into paths.** [turn-input.rs:74](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/turn-input.rs:74).

    **Failure:** The upload limit accepts images up to 10 MiB, but Claude converts anything above 5 MiB into a text path without informing the sender. The UI still says images go as images.

    **Fix:** Compress to the native limit before upload, or present the native limit and obtain an explicit saved-path choice before acceptance. Do not silently change delivery form.

27. **P2 — `/compact` can consume an image-bearing command without sending its images.** [session.rs:82](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/session.rs:82), [prompt-api.rs:19](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/prompt-api.rs:19).

    **Failure:** A message containing `/compact` plus native images is claimed normally. Codex, OpenCode and pi then take their compaction branch and omit those images. The transcript retains attachments that the agent never received.

    **Fix:** Recognize maintenance commands only when there are no attachments, or reject the combination before claiming uploads and keep the draft.

28. **P2 — HEIC conversion depends entirely on native browser decoding.** [attachment-image.worker.ts:25](/Users/zainzafar/projects/fun/zenro/apps/web/src/attachments/attachment-image.worker.ts:25).

    **Failure:** The worker calls `createImageBitmap()` without a HEIC decoder. Browsers without native HEIC support reject the photo instead of converting it. T3 supplies a [lazy-loaded decoder](/Users/zainzafar/explore/t3code/apps/web/src/lib/imageCompression.ts:475).

    **Fix:** Add an on-demand worker-compatible decoder while retaining bounded header/pixel admission and sequential processing. Verify actual iPhone HEIC conversion separately from the JPEG proxy benchmark.

29. **P2 — Known model image capabilities are discarded and always shown as unknown.** [model-list.rs:45](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/model-list.rs:45), [images-note.tsx:19](/Users/zainzafar/projects/fun/zenro/apps/web/src/attachments/images-note.tsx:19).

    **Failure:** Codex’s model contract exposes input modalities, but the probe and shared model contract omit them. Selecting a text-only model still sends native images, leaving rejection until dispatch.

    **Fix:** Preserve advertised modalities through the model contract and selected-model state. Block unsupported image submission with the specified remove-or-saved-path choice; reserve “unknown” for genuinely unavailable information.

30. **P3 — Auxiliary cache sets grow for the browser’s entire lifetime.** [thumbnail-cache.ts:64](/Users/zainzafar/projects/fun/zenro/apps/web/src/attachments/thumbnail-cache.ts:64), [steer-stop.ts:4](/Users/zainzafar/projects/fun/zenro/apps/web/src/steer/steer-stop.ts:4).

    **Failure:** Every missing thumbnail and stopped run adds a permanent key. Neither set is bounded or cleared on environment disposal. The thumbnail cache also has an independent budget outside the specified shared cache cap.

    **Fix:** Bound negative-cache entries with expiry, remove settled run IDs, and give attachment caches an explicit owner and allocation within the application cache budget.

31. **P3 — Claimed attachment storage has no reclamation path.** [attachment-row.rs:110](/Users/zainzafar/projects/fun/zenro/crates/server/src/attachment/attachment-row.rs:110), [attachment-sweep.rs:15](/Users/zainzafar/projects/fun/zenro/crates/server/src/attachment/attachment-sweep.rs:15).

    **Failure:** Sweeps exclude claimed files, removal refuses them, and no chat-deletion flow reclaims them. History can therefore accumulate 50 MiB per message indefinitely without an application deletion mechanism. This is the outstanding B19 retention gap.

    **Fix:** Provide explicit chat/attachment deletion with transcript tombstones and durable physical cleanup. Preserve claimed files while live messages still reference them.

The local serving controls are sound at the inspected boundaries: UUID-derived paths, authenticated routes, raster MIME signatures, forced download for other files, sanitized disposition, `nosniff`, and sandbox CSP. I found no separate script-execution, path-traversal, or cross-command attachment-ID substitution path. Pixel validation and file-content races remain the issues above.

Chunk writes and `sync_data()` already run through `spawn_blocking`; there is no whole-file reread on every PUT. The concrete per-chunk waste is the extra copy and unrestricted concurrent buffering. The blocking async image path is Codex payload construction.

**Verification:** No builds, tests, benchmarks, browsers or live agent prompts were run in this read-only workspace. Native image delivery, CLI boundary ordering, WebKit/phone behavior and performance gates remain unverified. No files changed.

**Confidence: 90%**—the findings follow concrete source paths; native timing and measured resource impact still need focused regression checks.

🟢 Review complete; findings and fixes are included above.

