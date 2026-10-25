**NO-GO until the consent and delivery bugs are fixed.** Reviewed main at `e7b5877`, read-only. Findings are ranked most severe first.

1. **P1 — Background resync can turn notifications back on after the user turns them off.**  
   [use-push-device.ts:12](/Users/zainzafar/projects/fun/zenro/apps/web/src/push/use-push-device.ts:12), [push-toggle.tsx:45](/Users/zainzafar/projects/fun/zenro/apps/web/src/push/push-toggle.tsx:45)

   **Scenario:** Resync starts, then pauses during registration or key fetching. The user disables notifications successfully. Resync subsequently creates another browser subscription, saves it on the server, and restores the local record. I reproduced this interleaving using the actual source modules.

   **Fix:** Give enable, disable, and resync one operation owner. Record desired consent separately, invalidate outstanding work on opt-out, and unsubscribe anything created by an obsolete operation.

2. **P1 — A lost subscription response leaves notifications active while the UI reports off.**  
   [push-device.ts:91](/Users/zainzafar/projects/fun/zenro/apps/web/src/push/push-device.ts:91), [push-device.ts:146](/Users/zainzafar/projects/fun/zenro/apps/web/src/push/push-device.ts:146), [push-toggle.tsx:49](/Users/zainzafar/projects/fun/zenro/apps/web/src/push/push-toggle.tsx:49)

   **Scenario:** The subscription POST commits, but its response is lost. Enable returns `failed`, and the toggle clears the local subscription ID. Both browser and server subscriptions remain active. Later, `forgetPushDevice()` skips cleanup because that local ID is missing, allowing lock-screen pushes after authentication cleanup. Reproduced with the actual functions.

   **Fix:** Preserve an explicit unknown registration state or roll back the browser subscription after a failed first enable. Authentication cleanup must inspect and unsubscribe the browser registration even without a saved server ID. Handle local-record save failures similarly.

3. **P1 — Notification titles expose actual chat content on the lock screen.**  
   [push-notice.rs:60](/Users/zainzafar/projects/fun/zenro/crates/server/src/push/push-notice.rs:60), [conversation-title.rs:64](/Users/zainzafar/projects/fun/zenro/crates/server/src/conversation/conversation-title.rs:64)

   **Scenario:** Automatic titles contain the first line of the user’s message, up to 60 characters. A confidential first message therefore becomes the notification title on every subscribed device. Removing error text from the body does not prevent this leak.

   **Fix:** Default to a generic title such as “Zenro.” Make chat-title previews a separate, explicit preference.

4. **P2 — Retries can duplicate alerts and replace newer information with older information.**  
   [push-hub.rs:52](/Users/zainzafar/projects/fun/zenro/crates/server/src/push/push-hub.rs:52), [push-delivery.rs:53](/Users/zainzafar/projects/fun/zenro/crates/server/src/push/push-delivery.rs:53), [push-worker.ts:84](/Users/zainzafar/projects/fun/zenro/apps/web/src/push/push-worker.ts:84)

   **Scenario:** An approval push retries while a later completion push succeeds. The old approval retry subsequently replaces “Finished,” because both use the same conversation topic/tag. Separately, an accepted push whose HTTP response times out gets sent again; `renotify: true` alerts again. The worker probe produced two notification calls for the identical payload. `Topic` replaces outstanding messages; it does not deduplicate messages already delivered. [RFC 8030 §5.4](https://www.rfc-editor.org/rfc/rfc8030#section-5.4)

   **Fix:** Carry a stable event ID and sequence. Supersede obsolete pending work, recheck current eligibility before retries, and persist duplicate/order information in the worker. Duplicate handling must still satisfy WebKit’s visible-notification requirement; simply dropping duplicate push events creates another problem.

5. **P2 — Transient database errors permanently discard notifications.**  
   [push-watch.rs:90](/Users/zainzafar/projects/fun/zenro/crates/server/src/push/push-watch.rs:90), [push-watch.rs:42](/Users/zainzafar/projects/fun/zenro/crates/server/src/push/push-watch.rs:42)

   **Scenario:** Reading chat facts or subscriptions fails once. `notify()` returns without a result, and the outer loop advances `last` beyond that event. It is never retried. A range-read failure also waits for another journal change despite logging “retrying”; the final event can remain stuck indefinitely.

   **Fix:** Return an explicit outcome, advance only after durable scheduling, and use a timed retry for database failures.

6. **P2 — Pending pushes and startup events are lost across restart.**  
   [push-watch.rs:26](/Users/zainzafar/projects/fun/zenro/crates/server/src/push/push-watch.rs:26), [store-schema-push.rs:3](/Users/zainzafar/projects/fun/zenro/crates/server/src/store/store-schema-push.rs:3), [server-start.rs:139](/Users/zainzafar/projects/fun/zenro/crates/server/src/server-start.rs:139)

   **Scenario:** Restart during a retry sleep loses that notification. The watcher starts at the current head, so it also skips recovery events written before it subscribes; startup reconciliation is spawned before the watcher. Schema v16 persists subscriptions, but no delivery jobs or delivery cursor.

   **Fix:** Persist expiring delivery jobs with a unique event/subscription key, and resume them after restart. Establish the watcher checkpoint before startup reconciliation. This is already documented as a best-effort limitation in [problems-log.md:9](/Users/zainzafar/projects/fun/zenro/docs/problems-log.md:9), rather than a newly discovered guarantee.

7. **P2 — A lost “away” report permanently suppresses a locked phone’s alert.**  
   [push-presence.rs:9](/Users/zainzafar/projects/fun/zenro/crates/server/src/push/push-presence.rs:9), [push-watch.rs:99](/Users/zainzafar/projects/fun/zenro/crates/server/src/push/push-watch.rs:99), [use-push-device.ts:51](/Users/zainzafar/projects/fun/zenro/apps/web/src/push/use-push-device.ts:51)

   **Scenario:** The phone reports that it is viewing a chat, then closes, loses connectivity, or suspends before its ordinary fetch clearing presence arrives. A run finishes within the 75-second presence window. The notification is discarded, and presence expiry never revisits it.

   **Fix:** Retain suppressed notices until the client acknowledges receiving/reading the event or presence expires, then recheck delivery. A final `keepalive` away report helps, but cannot establish reliable suppression by itself.

8. **P2 — The watcher repeatedly scans historical notice events, including with no subscribers.**  
   [push-watch.rs:16](/Users/zainzafar/projects/fun/zenro/crates/server/src/push/push-watch.rs:16), [store-schema-limits.rs:7](/Users/zainzafar/projects/fun/zenro/crates/server/src/store/store-schema-limits.rs:7)

   **Scenario:** Every journal-head change, including streamed text, runs the query. The existing `(type, run_id)` index makes SQLite search historical rows by type and then filter sequence. An in-memory 50,000-row fixture required **12,584 VM steps** to fetch one new notice, versus **119** with `(type, seq)`. The watcher runs even with zero subscriptions; each eligible event additionally rereads chat facts and the complete subscription list.

   **Fix:** Add an appropriate sequence index, skip notification processing when nobody subscribes, and fetch subscriptions once per bounded batch rather than once per event.

9. **P2 — Delivery concurrency and batch memory have no explicit bound.**  
   [push-hub.rs:52](/Users/zainzafar/projects/fun/zenro/crates/server/src/push/push-hub.rs:52), [push-watch.rs:55](/Users/zainzafar/projects/fun/zenro/crates/server/src/push/push-watch.rs:55), [server-running.rs:45](/Users/zainzafar/projects/fun/zenro/crates/server/src/server-running.rs:45)

   **Scenario:** Every event/device pair immediately spawns a detached task. With 50 devices, a burst of N events creates 50N tasks, potentially alive for roughly 220 seconds under maximum retry delays. Journal ranges are also collected without pagination. Shutdown neither tracks nor drains these delivery tasks.

   **Fix:** Page journal reads and use a bounded delivery queue with fixed workers and explicit shutdown ownership. Coalesce superseded work before spawning it. Individual retries are finite; the defect is admission and concurrency, rather than an indefinitely growing retry loop.

10. **P2 — Clicking a notification can lose its destination.**  
    [push-worker.ts:52](/Users/zainzafar/projects/fun/zenro/apps/web/src/push/push-worker.ts:52)

    **Scenario:** `matchAll(includeUncontrolled: true)` selects an older app page, a token screen, or another same-origin window without the message listener. The worker focuses it, posts a message, and considers the click handled. It never updates the URL or checks acknowledgement. The probe completed this path with a dropped message and no navigation.

    **Fix:** Navigate the selected client to the validated `/?c=…` URL, or require a message acknowledgement and fall back to navigation/opening a window. Recover from focus failures too.

11. **P2 — Tabs overwrite one another’s presence.**  
    [push-presence.rs:25](/Users/zainzafar/projects/fun/zenro/crates/server/src/push/push-presence.rs:25), [use-push-device.ts:43](/Users/zainzafar/projects/fun/zenro/apps/web/src/push/use-push-device.ts:43)

    **Scenario:** Tabs share one browser subscription ID. A hidden tab’s `null` heartbeat removes another visible tab’s presence; two visible chats continually overwrite each other. Delayed requests can also restore an older viewing state. This causes unwanted pushes and incorrect suppression.

    **Fix:** Identify reporting windows separately, order each window’s reports, and aggregate fresh visible windows per subscription.

12. **P2 — Subscription repair gives up after one transient failure.**  
    [use-push-device.ts:21](/Users/zainzafar/projects/fun/zenro/apps/web/src/push/use-push-device.ts:21), [use-push-device.ts:62](/Users/zainzafar/projects/fun/zenro/apps/web/src/push/use-push-device.ts:62)

    **Scenario:** A lost or re-keyed subscription needs repair, but the initial refresh encounters a network error. Later heartbeats only report presence; visibility changes and reconnection never retry registration. The page can remain open without working push until reloaded. There is also no subscription-change handler in the worker.

    **Fix:** Add bounded, cancellable repair on reconnect/foreground and handle subscription changes where supported, under the same consent ownership as finding 1.

13. **P2 — Retry-After is shortened, causing premature retries and lost delivery.**  
    [push-delivery.rs:47](/Users/zainzafar/projects/fun/zenro/crates/server/src/push/push-delivery.rs:47), [push-delivery.rs:99](/Users/zainzafar/projects/fun/zenro/crates/server/src/push/push-delivery.rs:99)

    **Scenario:** A provider asks for 600 seconds; the code clamps that to 60 and can exhaust all attempts before the provider permits another request. HTTP-date values are ignored entirely. Both delay-seconds and HTTP-date are valid forms. [RFC 9110 §10.2.3](https://www.rfc-editor.org/rfc/rfc9110.html#name-retry-after)

    **Fix:** Parse both forms and honor the requested earliest retry time. Persist a later attempt or expire the job explicitly instead of retrying early.

14. **P2 — Valid Unicode titles lose their notification destination.**  
    [push-notice-read.ts:17](/Users/zainzafar/projects/fun/zenro/apps/web/src/push/push-notice-read.ts:17), [conversation-title.ts:11](/Users/zainzafar/projects/fun/zenro/apps/web/src/conversations/conversation-title.ts:11)

    **Scenario:** A legal 120-character title containing supplementary Unicode characters can exceed 200 JavaScript UTF-16 units. The worker rejects the entire notice and substitutes the generic fallback with an empty conversation ID. Reproduced using 120 emoji characters.

    **Fix:** Validate text using the same character-count convention as the server. A title-length problem should not discard an otherwise valid conversation ID.

15. **P2 — An interrupted VAPID-key write can prevent the whole server from restarting.**  
    [push-vapid-key.rs:60](/Users/zainzafar/projects/fun/zenro/crates/server/src/push/push-vapid-key.rs:60), [server-start.rs:86](/Users/zainzafar/projects/fun/zenro/crates/server/src/server-start.rs:86)

    **Scenario:** A crash or write failure after `create_new()` leaves an empty or partial key file. Subsequent boots treat it as an existing identity, reject it, and fail server startup—even if nobody uses push.

    **Fix:** Write and sync a private temporary file, atomically rename it into place, and sync the directory. Preserve the existing refusal to silently replace a corrupt established identity.

The reference implementations provide useful patterns, with limits:

- **T3** at `e9d61252` coalesces publication by thread and owns retry timers within a scope ([AgentAwarenessRelay.ts:141](/Users/zainzafar/explore/t3code/apps/server/src/relay/AgentAwarenessRelay.ts:141)). Its native delivery uses durable queues with bounded retries ([worker.ts:347](/Users/zainzafar/explore/t3code/infra/relay/src/worker.ts:347)), rechecks current state/preferences before sending ([ApnsDeliveries.ts:910](/Users/zainzafar/explore/t3code/infra/relay/src/agentActivity/ApnsDeliveries.ts:910)), and Android keeps a persisted, bounded 64-alert duplicate history ([AgentNotifications.kt:140](/Users/zainzafar/explore/t3code/apps/mobile/modules/t3-agent-notifications/android/src/main/java/expo/modules/t3agentnotifications/AgentNotifications.kt:140)). Its native suppression behavior cannot be copied directly into iOS Web Push.
- **T3 pruning is mixed:** FCM invalidation matches the failed token ([FcmDeliveries.ts:309](/Users/zainzafar/explore/t3code/infra/relay/src/agentActivity/FcmDeliveries.ts:309)); APNs invalidation matches only user/device ([LiveActivities.ts:449](/Users/zainzafar/explore/t3code/infra/relay/src/agentActivity/LiveActivities.ts:449)). Zenro’s key-conditional 404/410 deletion is already safer than that APNs path.
- **Zeron** at `4443e6b` provides desktop notifications, without Web Push subscriptions or durable delivery retries ([notify/src/lib.rs:62](/Users/zainzafar/explore/comet/crates/notify/src/lib.rs:62)). Its useful patterns are transition baselines and expiring per-viewport focus ([desktop_notify.rs:76](/Users/zainzafar/explore/comet/crates/engine/src/desktop_notify.rs:76), [desktop_notify.rs:152](/Users/zainzafar/explore/comet/crates/engine/src/desktop_notify.rs:152)). Its fallback spawns a thread per notification, so it is not a bounded delivery design to copy.

Other requested checks:

- **Presence-map leak:** none found. Reports prune expired entries, and the authenticated global request limit bounds recent insertions. Stale entries can remain while idle, but this is bounded retention.
- **404/410 pruning race:** the conditional delete checks subscription ID and both keys, protecting a refreshed subscription ([push-subscription-store.rs:74](/Users/zainzafar/projects/fun/zenro/crates/server/src/push/push-subscription-store.rs:74)).
- **iOS silent pushes:** the worker calls `showNotification()` for valid, empty, and malformed payloads. Preserve this behavior: WebKit can revoke subscriptions that violate visible-delivery requirements. [WebKit guidance](https://webkit.org/blog/12945/meet-web-push/)
- **Worker updates:** `/push-worker.js` exists as a standalone classic script. Replacements use the normal waiting lifecycle; `clients.claim()` does not activate a waiting replacement. There is no immediate-update path, so deployment procedures must account for open clients. [Service Worker specification](https://www.w3.org/TR/service-workers/)
- **VAPID subject:** `mailto:push@example.com` has the required URI form; I found no basis to claim that Apple necessarily rejects it. Actual acceptance remains unverified ([push-vapid-jwt.rs:9](/Users/zainzafar/projects/fun/zenro/crates/server/src/push/push-vapid-jwt.rs:9)). [Apple guidance](https://developer.apple.com/documentation/usernotifications/sending-web-push-notifications-in-web-apps-and-browsers)

Verified: **11 web push tests, 24 push tests from the existing Rust binary, installed TypeScript compiler check, diff checks, and focused in-memory probes.** No fresh Rust build, migration integration run, real push-service delivery, or real iPhone install/update/click test was performed.

**Confidence: 95%**, based on source traces and reproduced failure interleavings; device behavior remains unproven. No files changed.

