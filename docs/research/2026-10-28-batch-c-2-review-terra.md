NEEDS FIX

Reviewed `origin/main...origin/fix/batch-c-web-desktop` at head `86e5d3c9cd940e39cf2cd4b3dbf95ea456a946e5`. The earlier review was at `7bdbda95`. Web probes executed type-stripped branch-head source in memory with synthetic data; native timing and delivery paths were source-traced.

**Prior findings**

1. **STILL OPEN — P1, thought masking.** The original unbroken-token and newline probes no longer exposed their dummy values. A new window-edge probe does expose a quoted password; see new P1 #1 below. `apps/web/src/transcript/activity-text.ts:86`, `:106`.

2. **CLOSED for the reported probes — P1, saved-steer loss.** On a simulated storage-quota failure, replay returned `unsaved` and retained the saved steer. For a fresh steer whose draft had been replaced, replay saved `earlier A` plus `draft B` before deleting the record. Cross-tab and current-draft failures remain below. `apps/web/src/steer/steer-replay.ts:64`, `:109`; `apps/web/src/steer/steer-restore.ts:39`.

3. **STILL OPEN — P1, native capture lifetime.**
   - At 125 seconds, a pending permission request has no native take for `stop_take` to stop. A grant during the five-second grace period can still pass `is_current` and open the microphone; `force_end` closes it at 130 seconds. `apps/desktop/src-tauri/src/speech/speech-commands.rs:36`, `apps/desktop/src-tauri/src/speech/speech-bridge.rs:104`.
   - The page counter is checked before `window.eval`, and events carry no take ID. An old final event can pass the check, then arrive after a new take starts. In an in-memory probe of the branch’s page-side recognizer, the new take accepted the old final; its subsequent cancel sent no native cancel. The native scheduling race itself was not run on a Mac. `apps/desktop/src-tauri/src/speech/speech-bridge.rs:27`, `:54`; `apps/web/src/dictation/dictation-shell.ts:102`.
   
   **Fix:** Invalidate a pending start when the backstop fires, and fence delivery at the receiving page by both page generation and take identity.

4. **CLOSED — P1, Markdown masking.** Retrying `thoughtTail("**token**=hunter2", 6)` returned `["token=[hidden]"]`; the backticked-key case was also covered by the new normalization path. The separate window-edge leak remains open. `apps/web/src/transcript/activity-text.ts:151`.

5. **STILL OPEN — P1, another tab’s draft can be overwritten.** The exact earlier probe, where tab B had saved its edit *before* restoration read storage, now preserves B. In an interleaving probe, however, B saved a newer edit after the restore read and before its write; restoration overwrote that edit and deleted the steer record. The readback only confirms the overwriting write. `apps/web/src/steer/steer-restore.ts:40`, `:46`, `:48`. **Fix:** Coordinate restoration with concurrent draft writers or retain separate drafts.

6. **STILL OPEN — P2, replay duplicates body and comments.** The unchanged-tray probe is fixed. When a second comment is added while the steer is in flight, the probe produced two copies of the message body and first comment on the next send; the second comment appeared once. The code recognizes only an exact whole-tray match. `apps/web/src/steer/steer-restore.ts:26`, `:30`. **Fix:** Reconcile the comments already carried by the saved steer with the current tray.

7. **CLOSED — P2, long ordinary thoughts disappear.** The 5,580-character single-line probe now returned a nonempty label and panel excerpt. `apps/web/src/transcript/activity-text.ts:85`.

8. **CLOSED at source level — P2, global raw-thought cache.** The module-global `lastMasked` reference has been removed; the current masking function retains no complete raw thought in a module-global cache. I did not repeat the prior forced-GC measurement. `apps/web/src/transcript/activity-text.ts:106`.

**New P1s from this round**

1. **The shortened masking window exposes a quoted password.** For `password="${"hunter2 ".repeat(200)}"`, the previous head returned `password="[hidden]"` in both displays. At this head, both the label and panel exposed repeated `hunter2` values. The 1,280-character input slice cuts off the key; `afterPartial` discards only the first word and displays the remaining password words. `apps/web/src/transcript/activity-text.ts:79`, `:85`, `:106`. **Fix:** Preserve enough masking state to recognize a credential whose key is outside the slice, or suppress an unsafe partial value; retain a regression probe for this edge.

2. **Restoration can erase the current tab’s only copy of a draft.** In the probe, storage contained tab B’s draft while tab A still displayed its own unsaved edit. Restoration built from B and called `show`, replacing A’s visible text; A’s edit was absent from the resulting saved draft. This can occur after a failed typing write, which `writeDraft` silently ignores, or after another tab replaces the shared stored draft. `apps/web/src/steer/steer-restore-composer.ts:14`, `:18`; `apps/web/src/composer/composer-draft.ts:25`. **Fix:** Reconcile both the current composer text and persisted draft before replacing either.

3. **Restoration can delete a newly added reply comment.** The interleaving probe read a tray containing comment A, added comment B before restoration cleared the tray, then found an empty tray and no B in the restored text. `clearTray` removes the whole current tray, including comments absent from the saved steer. `apps/web/src/steer/steer-restore.ts:40`, `:54`; `apps/web/src/reply-comments/reply-comment-store.ts:136`. **Fix:** Remove only comments proven to be included in the restored steer, while preserving concurrent additions.

The “fixed” statements in `docs/debt.md:73`, `:91`, and `:93` need reconciliation with these remaining cases. `git diff --check` passed and the checkout remained clean. Review confidence: **92%**; the source probes demonstrate the stated logic, while the cross-tab and native schedules have not been reproduced in live applications.

🟡 Not checked: builds, test suites, CI, real tabs, microphone, or the 0.2 ms gate; P1s block merge.


hook: Stop
hook: Stop Blocked
