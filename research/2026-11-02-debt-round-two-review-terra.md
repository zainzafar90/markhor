**NO-GO.** Two pairing paths can still lose a server or its pending data. The remaining findings include incomplete fixes and regressions in alerts, new-chat recovery, and web masking.

### P1

1. **Cleanup can delete another fleet’s new pairing.** [fleet-pair.rs:106](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-pair.rs:106), [fleet-slot-live.rs:77](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-slot-live.rs:77)  
   One fleet can reserve an empty slot, while a second fleet opens and pairs into that same slot. When the first fleet detects the changed fence and fails, it still clears the reserved slot’s vault and directory. Pruning has the same check-then-delete gap. **Fix:** reserve slots across fleets and recheck the vault under the shared lock before clearing or deleting.

2. **Pairing can erase an unreadable server’s unsent data.** [fleet-core.rs:92](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-core.rs:92), [fleet-pair.rs:48](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-pair.rs:48)  
   An unreadable secondary vault is marked unpaired and offered as an empty slot. Adding a different server can select it and wipe its drafts and outbox during adoption. **Fix:** keep unreadable slots out of preflight and reuse until their data is recovered or explicitly discarded.

### P2

3. **Removal can still lose to pairing after the fence check.** [fleet-pair.rs:128](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-pair.rs:128), [fleet-pair-place.rs:21](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-pair-place.rs:21)  
   If a server is removed after the fences are checked but before slot selection, its slot becomes retired and the same claimed server can be installed into the spare. **Fix:** coordinate removal, slot selection, and adoption across fleets through the commit.

4. **Slot preflight does not check the slot’s disk storage.** [fleet-pair.rs:141](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-pair.rs:141), [fleet-pair.rs:151](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-pair.rs:151)  
   Creating a directory and rewriting the vault do not establish that the directory can be cleaned or written. For example, an existing empty slot with an undeletable cache file passes preflight; adoption then fails after the one-use code is spent. **Fix:** complete or verify the required slot-disk operations before claiming.

5. **One unreadable vault suppresses alerts from healthy servers.** [AttentionWorker.kt:51](/Users/zainzafar/projects/fun/zenro/apps/android/app/src/main/java/local/markhor/mobile/app/AttentionWorker.kt:51)  
   A transient read error for any listed server makes `pairingsOf` return null, so the worker retries before checking any server. A healthy server’s alerts are delayed as well. **Fix:** check available servers independently, preserve unknown pairings and notices, and retry the unavailable server.

6. **A failed Android start can still restore text under the wrong server.** [NewChatLoader.kt:45](/Users/zainzafar/projects/fun/zenro/apps/android/app/src/main/java/local/markhor/mobile/newchat/NewChatLoader.kt:45)  
   Start on A, switch the sheet to B, then let A become unavailable. If switching back to A fails, the fallback restores A’s text while B remains selected and can start the chat. **Fix:** keep the failed input bound to A and disable sending until that binding is restored or the user explicitly chooses another server.

7. **Late agents can still leave a new-chat sheet stuck.** [NewChatViewModel.swift:77](/Users/zainzafar/projects/fun/zenro/apps/ios/Markhor/NewChat/NewChatViewModel.swift:77), [NewChatLoader.kt:37](/Users/zainzafar/projects/fun/zenro/apps/android/app/src/main/java/local/markhor/mobile/newchat/NewChatLoader.kt:37)  
   On iOS, an initially empty agent list sets a failed state that is never refreshed when agents arrive; the project picker is disabled in that state. On Android, one transient error ends the new polling loop without restarting it. **Fix:** refresh on environment changes and keep retrying transient failures while the selection is empty.

8. **The chosen model can still be lost, and retries can stall the first send.** [newchat-created.rs:32](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/newchat/newchat-created.rs:32), [newchat-intent.rs:132](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/newchat/newchat-intent.rs:132)  
   A rejected or exhausted settings write is only logged; creation continues and later messages use the server default. The eight blocking retries also add 121 seconds of backoff before the first send when settings writes repeatedly fail. **Fix:** make the selected default durable with creation or retain a visible, retryable failure without blocking the send path for the full retry cycle.

9. **A retried create can lose the branch fallback warning.** [newchat-intent.rs:132](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/newchat/newchat-intent.rs:132), [conversation-existing.rs:135](/Users/zainzafar/projects/fun/zenro/crates/server/src/conversation/conversation-existing.rs:135)  
   If creation succeeds using a fallback branch but its response is lost, the retry receives a replay without the original `base_fetch` result. The first message proceeds and the phone shows no warning. **Fix:** persist and return the fetch result on create replay, or report an unknown fallback outcome after a lost reply.

10. **Nested credential arrays still display their contents.** [error-secrets.ts:24](/Users/zainzafar/projects/fun/zenro/apps/web/src/errors/error-secrets.ts:24)  
    A synthetic nested JSON value containing `"passwords":["hunter2"]` displays `hunter2`: the mask replaces the array opener, not its contents. **Fix:** mask the whole value of a credential-named field, including arrays and objects.

11. **Escaped spaces expose part of a flag value.** [error-secrets.ts:110](/Users/zainzafar/projects/fun/zenro/apps/web/src/errors/error-secrets.ts:110)  
    The valid shell argument `--password alpha\ bravo` renders as `--password [hidden] bravo`, exposing part of the password. **Fix:** consume backslash-escaped whitespace as part of an unquoted flag value.

12. **Masking is still quadratic for some long lines.** [error-secrets-runs.ts:67](/Users/zainzafar/projects/fun/zenro/apps/web/src/errors/error-secrets-runs.ts:67)  
    The trailing-dot expression repeatedly scans the suffix of `a` followed by many dots and another `a`. A 32 KB synthetic line took about **0.6 seconds** locally, despite the new speed tests passing. **Fix:** trim trailing dots with a linear scan and add this shape to the speed test.

### P3

13. **A single branch can still be unavailable.** [NewChatChoiceRules.swift:21](/Users/zainzafar/projects/fun/zenro/apps/ios/Markhor/NewChat/NewChatChoiceRules.swift:21)  
    If `main` is the only branch but the project default starts from a tag or commit, the menu is hidden and the user cannot select `main`. **Fix:** show the menu whenever a listed branch differs from the effective starting point.

14. **A single non-default model cannot be selected.** [NewChatChoiceRules.swift:16](/Users/zainzafar/projects/fun/zenro/apps/ios/Markhor/NewChat/NewChatChoiceRules.swift:16)  
    The new explicit Default option creates a choice when an agent returns one non-default model, but the menu still requires more than one returned model. **Fix:** count the explicit Default option when deciding whether to show the menu.

The Android vault lock, admission ticket, structured retry key, explicit folder pagination, and per-scope menu checks address their stated cases in the reviewed source. I found no separate overbuilding issue beyond the blocking model retries above.

The focused web suite passed **44 tests**. Confidence: **88%**; the masking failures were reproduced locally, while the mobile races are source-traced.

🟢 P1 2 · P2 10 · P3 2. Unchecked: native tests, devices, live servers and races.


