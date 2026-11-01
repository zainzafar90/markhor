**NO-GO:** The review found paths that can lose pairings or pending data, send an action to a replacement server, expose secrets, and start chats with unintended choices.

### P1

1. **Removing one Android pairing can destroy another.** [SecretVault.kt:47](/Users/zainzafar/projects/fun/zenro/apps/android/app/src/main/java/local/markhor/mobile/pair/SecretVault.kt:47) deletes the shared Keystore key after checking for remaining entries, without synchronizing with another slot writing a pairing. If the write overlaps the check, its ciphertext can be saved under a deleted key.  
   **Fix:** Serialize vault reads, writes and last-entry key deletion across all slots.

2. **An unreadable vault record deletes a server’s pending data.** [fleet-core.rs:68](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-core.rs:68) treats a corrupt secondary pairing as an absent pairing and recursively deletes its folder, including drafts and the outbox.  
   **Fix:** Distinguish an absent record from an unreadable one and preserve the latter’s folder.

3. **Background cleanup can orphan a newly paired server.** [fleet-core.rs:70](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-core.rs:70) checks a slot once before deleting it. A second fleet can see the new folder as empty, pause, and delete it after foreground pairing completes; the server then disappears on restart, along with data written in that folder.  
   **Fix:** Coordinate slot reservation, adoption and cleanup across fleets, with a recheck under the same lock.

4. **A checked action can reach a replacement server.** [MarkhorModelChats.kt:50](/Users/zainzafar/projects/fun/zenro/apps/android/app/src/main/java/local/markhor/mobile/app/MarkhorModelChats.kt:50) checks the pairing ticket and then uses a mutable client. If that slot is re-paired before the asynchronous operation pins its session, a scratch new-chat prompt can go to the replacement server.  
   **Fix:** Carry the ticket into the core operation and validate it when the operation is admitted.

### P2

5. **A removal during pairing can still be undone.** The counter in [fleet-pair.rs:97](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-pair.rs:97) belongs to one fleet and is checked before adoption. A background fleet can remove the pairing, or removal can occur after the check, and the claim can subsequently install it again.  
   **Fix:** Fence removal and claim installation across fleets through the commit.

6. **A new server can consume its one-use code before storage is ready.** [fleet-pair.rs:95](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-pair.rs:95) checks existing slots, but the new slot’s directory and vault are created only after the claim. A failure there leaves the person needing another code.  
   **Fix:** Reserve and preflight prospective slot storage before claiming.

7. **A failed Android start can restore text onto a different server.** [NewChatSheet.kt:63](/Users/zainzafar/projects/fun/zenro/apps/android/app/src/main/java/local/markhor/mobile/newchat/NewChatSheet.kt:63) restores the failed request’s project, agent and text without restoring its server. If the person switches servers while the start is running, a subsequent scratch chat can send the restored text to the newly selected server.  
   **Fix:** Restore the original server binding with the failed input, or disable selection during the start.

8. **A temporary vault error can stop Android alerts.** [AttentionWorker.kt:51](/Users/zainzafar/projects/fun/zenro/apps/android/app/src/main/java/local/markhor/mobile/app/AttentionWorker.kt:51) treats an unavailable pairing ID as absent, clears notices and cancels periodic checks. A recoverable Keystore read failure can therefore suppress alerts until the app schedules checks again.  
   **Fix:** Preserve an unavailable state and retry without clearing or cancelling.

9. **Android can get stuck with no agent selected.** [NewChatLoader.kt:8](/Users/zainzafar/projects/fun/zenro/apps/android/app/src/main/java/local/markhor/mobile/newchat/NewChatLoader.kt:8) snapshots a server’s agents once. If projects arrive before the environment’s agent list, the empty selection is retained and reselecting that server does not reload it.  
   **Fix:** Refresh agent choices when the environment arrives and retry an empty selection.

10. **Nested JSON can show a password in web tool output.** [tool-secret-mask.ts:10](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/tool/tool-secret-mask.ts:10) leaves the password visible in output such as `{"response":"{\"password\":\"hunter2\"}"}`; the keyed patterns do not recognize the escaped nested key.  
    **Fix:** Mask credential fields inside escaped JSON strings before display.

11. **A truncated flag can bypass web masking.** [error-secrets.ts:120](/Users/zainzafar/projects/fun/zenro/apps/web/src/errors/error-secrets.ts:120) consumes the rest of a non-secret flag’s unclosed quoted value. For `--note "prefix --password hunter2`, the password remains visible. Escaped quotes in a password argument can also expose its remainder.  
    **Fix:** Continue scanning non-secret arguments and handle escaped quotes in credential values.

12. **Loading full tool output can freeze the web UI.** [tool-block.tsx:47](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/tool/tool-block.tsx:47) masks the entire output synchronously; the keyed expressions repeatedly scan suffixes of long unbroken text. A synthetic 32 KB line took about 0.95 seconds in local Node.  
    **Fix:** Make masking linear in output length and keep large work off the render thread.

13. **The displayed iPhone branch can differ from the created branch.** [NewChatChoicesModel.swift:48](/Users/zainzafar/projects/fun/zenro/apps/ios/Markhor/NewChat/NewChatChoicesModel.swift:48) displays the checked-out branch while representing it as no selection. The server can apply a project default for a different worktree base.  
    **Fix:** Display the effective project default or explicitly submit the selected mode and branch.

14. **A remote branch can silently fall back to a different local branch.** [newchat-intent.rs:129](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/newchat/newchat-intent.rs:129) discards the create reply’s fetch result. If fetching `origin/release` fails, the server may start from local `release` and the phone gives no notice.  
    **Fix:** Preserve and surface the fallback result before or with the first send.

15. **The selected iPhone model is retained only for the first message.** [newchat-intent.rs:42](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/newchat/newchat-intent.rs:42) puts the choice on the first command while the conversation keeps its default model. Later messages request that default; providers such as OpenCode reset to it on resume.  
    **Fix:** Persist the selected model as the conversation default as part of creation.

16. **An in-flight iPhone menu response can be discarded permanently.** [NewChatChoicesModel.swift:98](/Users/zainzafar/projects/fun/zenro/apps/ios/Markhor/NewChat/NewChatChoicesModel.swift:98) requires the entire scope to match, although a project change does not reload models and an agent change does not reload branches. The corresponding menu can remain absent until another relevant scope change.  
    **Fix:** Validate each response against only the scope fields relevant to that request.

17. **Different new-chat requests can reuse the same retry key.** [newchat-create.rs:83](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/newchat/newchat-create.rs:83) joins fields with `|`, which is valid in a Git branch name. A held request for branch `release|` and text `hello` collides with branch `release` and text `|hello`, causing the old request to be reclaimed.  
    **Fix:** Compare structured fields or use an unambiguous serialized key.

18. **Android folder browsing can repeatedly scan a large directory.** [NewChatFolderPicker.kt:58](/Users/zainzafar/projects/fun/zenro/apps/android/app/src/main/java/local/markhor/mobile/newchat/NewChatFolderPicker.kt:58) automatically advances pages even when they contain only files, which mobile then filters out. A directory with 10,000 files triggers about 50 requests, each rereading and sorting the directory, while folder selection can remain disabled during loading.  
    **Fix:** Page a directory-only listing or require an explicit load-more action.

### P3

19. **Some iPhone branches cannot be selected.** [NewChatChoiceRules.swift:24](/Users/zainzafar/projects/fun/zenro/apps/ios/Markhor/NewChat/NewChatChoiceRules.swift:24) cuts the list at 40 and hides the menu for a single branch. The latter also blocks selecting the only branch when HEAD is detached.  
    **Fix:** Provide access to all returned branches and show the single option when there is no current branch.

20. **OpenCode cannot return to its default model from the picker.** [NewChatChoicesModel.swift:64](/Users/zainzafar/projects/fun/zenro/apps/ios/Markhor/NewChat/NewChatChoicesModel.swift:64) clears a choice only for an option marked default, but OpenCode’s returned models are not marked that way. After choosing one, the person must reopen or change scope to return to default.  
    **Fix:** Include an explicit agent-default option.

21. **Two distinct branches can appear as the same choice.** [NewChatBranchMenu.swift:10](/Users/zainzafar/projects/fun/zenro/apps/ios/Markhor/NewChat/NewChatBranchMenu.swift:10) identifies options only by name. A local `origin/release` and remote-tracking `origin/release` collide, and the server resolves that name as the remote ref.  
    **Fix:** Preserve branch kind and submit an unambiguous ref.

22. **Removed slots leave orphaned vault entries.** [fleet-pair.rs:112](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-pair.rs:112) preflights retired slots and writes tombstones; launch cleanup later removes their folders without clearing those entries. Repeated remove/add cycles accumulate entries and can keep Android’s shared key alive after the last real pairing is removed.  
    **Fix:** Exclude retired slots from preflight and clear orphaned tombstones during safe cleanup.

23. **Android repeats vault decryptions on the main thread.** [ServerWatch.kt:86](/Users/zainzafar/projects/fun/zenro/apps/android/app/src/main/java/local/markhor/mobile/app/ServerWatch.kt:86) reads both pairing ID and ticket for every server on every connection callback. Ten callbacks for ten servers cause at least 200 vault reads and decryptions.  
    **Fix:** Cache pairing identity and update only the changed slot, or coalesce the work off the main thread.

24. **One slow server delays Android’s new-chat sheet.** [fleet-projects.rs:21](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-projects.rs:21) waits for every project request, up to four seconds, before returning any results. A healthy server cannot be selected during that wait.  
    **Fix:** Present completed server results while the remaining requests continue.

25. **Find counts text that web masking hides.** [find-local.ts:16](/Users/zainzafar/projects/fun/zenro/apps/web/src/find/find-local.ts:16) and server search count raw tool output, while the transcript displays masked text. A search for a hidden password can report a match with no visible match to navigate to.  
    **Fix:** Make search counts and navigation use the displayed masked text.

The existing Android `primary` account still maps to `pairing-v2`; the shared-key race above can nevertheless make that record unreadable. The focused web suite passed **31 tests**, and synthetic probes confirmed the redaction, search and masking-performance cases.

Confidence: **93%**. The race outcomes follow the source and locking paths; they were not reproduced on devices. Not checked: device, browser, live-server and runtime concurrency behavior. The checkout remained unchanged, and no credential files were read.

**Counts: P1 4 · P2 14 · P3 7**


