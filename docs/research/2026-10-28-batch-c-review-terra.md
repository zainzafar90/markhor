NEEDS FIX

Reviewed `origin/main...origin/fix/batch-c-web-desktop` at branch head `7bdbda953d60d5729fbf7a1da095df829bcb0fc3`. All line references below are to that commit, read with `git show`.

### Four reported P1s

1. **STILL OPEN — live-activity thought masking.** The two original examples are fixed: an unbroken 4,200-character token and `token=\nhunter2` were hidden in the branch-head probe. But the expanded activity panel still exposes credentials when Markdown surrounds the key; see new P1 #1 below. The masking claim therefore remains false for the same display surface. `apps/web/src/transcript/activity-text.ts:109`, `:155`.

2. **STILL OPEN — an older saved steer can lose its text.** With steer A saved, draft B persisted, and storage now full, a `run_mismatch` restores A into the visible box. But `writeDraft()` swallows the failed persistence, and `putBack()` deletes A’s saved record. The branch-head probe returned “Your earlier steer is back in the box”; after reload, only B remained. `apps/web/src/steer/steer-replay.ts:62`, `apps/web/src/composer/composer-draft.ts:21`.

   A related loss remains when a **fresh** steer is in flight: submit A, replace the draft with B before a mismatch arrives, and A is deleted without restoration because the command IDs match. The probe reproduced an empty saved-record set and B as the only remaining text. `apps/web/src/steer/steer-replay.ts:103`.

   **Fix:** Confirm durable restoration before deleting the record, and decide whether restoration is needed from the current draft, not just command-ID equality.

3. **STILL OPEN — native capture lifetime.** The new hooks end an active take on window destruction, page load and renderer termination, but two parts of the original finding remain:

   - **Source-traced backstop scenario:** If permission is pending at 125 seconds, `stop_take()` finds no native take to stop and does not finish the lease. A later permission grant can still pass `is_current()` and open the microphone. Likewise, a frozen renderer plus a recognizer that never finalizes leaves the lease held after the backstop. `apps/desktop/src-tauri/src/speech/speech-commands.rs:31`, `:71`, `apps/desktop/src-tauri/src/speech/speech-bridge.rs:81`.
   - **Source-traced page-replacement race:** An old final event can call `finish(id)` before navigation, then pause before `deliver()`. The replacement page can start a new take in the same window; the old, untagged final event can then reach its listener and end the new UI take while its native capture remains active. Delivery is keyed by window label, with no page generation or take ID in the event. `apps/desktop/src-tauri/src/speech/speech-bridge.rs:46`, `apps/desktop/src-tauri/src/speech/speech-event.rs:47`.

   **Fix:** Fence delivery by page generation and take identity, and make the native deadline finish and cancel the lease even when finalization or permission never completes.

4. **CLOSED at source/config level — microphone entitlement.** The configured entitlement file parses successfully and sets `com.apple.security.device.audio-input` to `true`. `apps/desktop/src-tauri/tauri.conf.json:28`, `apps/desktop/src-tauri/Entitlements.plist:5`. A signed bundle was not built or inspected, so its effective signature remains unverified.

### New bugs

1. **P1 — Markdown exposes credentials in the activity panel.** `thoughtTail("**token**=hunter2", 6)` returned `["token=hunter2"]` at the branch head; `origin/main` returned `["token=[hidden]"]`. The branch masks before removing Markdown, but no longer masks after `plain()` exposes the key. Backticked keys reproduce it too. The compact label remained masked in the probe. `apps/web/src/transcript/activity-text.ts:29`, `:155`.

   **Fix:** Mask the normalized displayed text as well as the full pre-cut input.

2. **P1 — restoring a steer overwrites a newer draft from another tab.** In the branch-head probe, one composer still held `old draft` while another tab had saved `newer edits from second tab`. Restoring the earlier steer wrote `earlier steer\n\nold draft` over the newer persisted draft. Closing or reloading the second tab then loses its edits. The restore reads the first composer’s cached value and writes it without reconciling the current persisted draft. `apps/web/src/steer/steer-restore.ts:12`, `apps/web/src/composer/use-composer-text.ts:101`.

   **Fix:** Reconcile restoration with the latest draft and its owner or revision before writing.

3. **P2 — replay restoration duplicates reply comments and the message body.** A saved steer contains `foldComments(draft, comments)`, while the draft and comment tray remain present after an unconfirmed send. On replay refusal, restoration prepends the already-folded steer to the raw draft; the next send folds the still-present comments again. The probe produced two copies of both the body and comment block. `apps/web/src/composer/use-composer-submit.ts:64`, `:80`, `apps/web/src/steer/steer-restore.ts:4`.

   **Fix:** Restore the saved body and comments without folding the same tray entries twice.

4. **P2 — long ordinary thoughts disappear from activity.** For a 5,600-character, single-line thought with no secret, the branch returned `null` for the label and an empty panel; `origin/main` returned both. Once the input exceeds the scan window, `afterPartialLine()` discards everything if the tail has no newline. `apps/web/src/transcript/activity-text.ts:83`, `:109`.

   **Fix:** Preserve a safely masked excerpt of long lines instead of dropping the entire activity.

5. **P2 — the new global cache retains the complete raw thought.** `lastMasked` stores the full input, including any secrets, until another thought replaces it, even after the originating activity owner releases its references. In a forced-GC in-memory probe, roughly 22 MiB was released only after a different thought replaced the cached value. This extends the previously reported activity-cache retention issue to a module-global reference. `apps/web/src/transcript/activity-text.ts:101`, `:114`.

   **Fix:** Avoid retaining the unbounded raw input globally; cache only bounded, masked data or scope the cache to the active owner.

`docs/debt.md:73`, `:91`, and `:93` mark the relevant batch-C items fixed despite the remaining failures above. The checkout stayed clean, and `git diff --check` passed.

Review confidence: **93%**. The web scenarios were exercised against source loaded from the pinned commit; the native races were source-traced.

Not checked: builds, project test suites, browser behavior, native microphone behavior, CI, and the signed bundle.

🟡 Review complete; the P1 fixes and regressions need correction.

