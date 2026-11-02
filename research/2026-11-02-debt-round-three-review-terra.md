**NO-GO.** Two pairing paths can delete a server’s unsent data. The masking and first-send fixes also have gaps.

1. **P1 — Resuming clears the unreadable pairing the latest fix preserves.** [fleet-slot-live.rs:73](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-slot-live.rs:73), [session-pairing.rs:126](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/session/session-pairing.rs:126)  
   Launch pruning leaves an unreadable secondary slot alone, but foreground resume visits every slot and clears a corrupt vault record. On the next launch, pruning sees an empty slot and deletes its folder, including the outbox and drafts. Pairing can reuse it sooner. **Fix:** Preserve unreadable records through restore and preflight; treat them as unavailable until explicitly removed.

2. **P1 — A recovered busy vault can be overwritten as an empty slot.** [fleet-core.rs:92](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-core.rs:92), [fleet-pair.rs:66](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-pair.rs:66)  
   If a secondary server’s metadata is missing and its vault is busy during startup and its connection callback, `paired` is set to false. Once the vault recovers, pairing still uses that stale flag and can select the occupied slot for a different server. Adoption then wipes its pairing, drafts and outbox. This needs only one foreground fleet. **Fix:** Recheck the saved state before slot selection and reuse a slot only when it is confirmed missing.

3. **P2 — Credential containers still expose values.** [error-secrets.ts:34](/Users/zainzafar/projects/fun/zenro/apps/web/src/errors/error-secrets.ts:34)  
   The new container pattern stops at the first closing bracket or newline. For example, `{"passwords":[["first"],"secondSecret"]}` renders with `secondSecret` visible; multiline credential objects also leak. **Fix:** Consume the complete value with string-aware, balanced container scanning.

4. **P2 — A shell flag can expose part of its password.** [error-secrets.ts:119](/Users/zainzafar/projects/fun/zenro/apps/web/src/errors/error-secrets.ts:119)  
   Shells join adjacent quoted and unquoted fragments into one argument. `--password "first""secondSecret"` renders as `--password [hidden]"secondSecret"`. **Fix:** Consume all adjacent fragments of a credential argument before replacing it.

5. **P2 — A busy vault can still stop Android’s background checks.** [AttentionWorker.kt:51](/Users/zainzafar/projects/fun/zenro/apps/android/app/src/main/java/local/markhor/mobile/app/AttentionWorker.kt:51), [fleet-core.rs:95](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-core.rs:95)  
   If the only paired server is a secondary slot with missing metadata and its vault is busy when the background fleet opens, it is omitted from `servers()`. The worker sees an empty set, clears notices and cancels periodic checks. **Fix:** Preserve an unknown pairing state and cancel checks only when every slot is confirmed empty.

6. **P2 — Saving the model can still hold the first send for 15 seconds.** [newchat-intent.rs:131](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/newchat/newchat-intent.rs:131), [wire-http.rs:10](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/wire/wire-http.rs:10)  
   The single settings request is awaited before create confirmation and delivery. If that request stalls, the first message waits for its 15-second timeout even if the command endpoint could answer. **Fix:** Let delivery proceed independently and track the settings write separately.

7. **P2 — URL masking still has a quadratic path.** [error-secrets.ts:7](/Users/zainzafar/projects/fun/zenro/apps/web/src/errors/error-secrets.ts:7), [error-secrets.ts:55](/Users/zainzafar/projects/fun/zenro/apps/web/src/errors/error-secrets.ts:55)  
   The trailing-punctuation expression repeatedly scans a long punctuation run followed by a letter. A synthetic URL with 32 KB of dots took about **483 ms** in Node; full tool output is masked on the UI thread. **Fix:** Scan backward once for trailing punctuation and add this URL shape to the speed test.

The 51 focused web masking tests passed; synthetic probes reproduced the masking and timing cases. `git diff --check` reported whitespace in the committed earlier-review Markdown. Confidence: **90%** based on those probes and source tracing.

🟢 Count: P1 2 · P2 5 · P3 0. Not verified: native tests, devices or live servers.


