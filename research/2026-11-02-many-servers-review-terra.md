The review found a wrong-server disclosure path and several pairing and lifecycle races.

1. **P1 — An open question can send its answer to a replacement server.** [QuestionViewModel.swift:76](/Users/zainzafar/projects/fun/zenro/apps/ios/Markhor/NewChat/../Ask/QuestionViewModel.swift:76) resolves the current client for a slot when the user submits. If a deep-link pairing replaces server A with server B at the same address while A’s question sheet is open, the sheet remains open and sends A’s answer text to B—even if B rejects the unknown question. The same issue can deny a matching approval on B; approval *allows* have a separate confirmation guard.  
   **Fix:** Bind ask sheets to a pairing generation and validate that generation in the core before sending.

2. **P2 — New-chat completion can open the wrong server.** [NewChatViewModel.swift:131](/Users/zainzafar/projects/fun/zenro/apps/ios/Markhor/NewChat/NewChatViewModel.swift:131) starts creation on the selected server but reads `serverId` again after the await. The [project picker remains enabled](/Users/zainzafar/projects/fun/zenro/apps/ios/Markhor/NewChat/NewChatComposer.swift:42), so selecting B while creation on A is pending opens A’s new chat ID on B. If B has that ID too, subsequent actions target B’s chat.  
   **Fix:** Capture the server ID with the request and use that captured value for completion.

3. **P2 — A delayed pairing can undo an unpair.** [fleet-pair.rs:94](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-pair.rs:94) claims over the network before recording its pairing fence. The user can close the pairing sheet and unpair the server while that request is pending; its response then chooses a slot and pairs it again.  
   **Fix:** Fence the fleet’s pairing attempt before the request and reject it if a relevant pairing is removed or changed meanwhile.

4. **P2 — A stale callback can replace a newer slot identity.** [fleet-core.rs:142](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-core.rs:142) reads the saved pairing and live identity before locking the slot record. A callback holding A’s old values can run after a re-pair has saved B’s identity. If B remains offline, later callbacks retain the stale A ID; [slot selection](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-pair.rs:23) can then choose B’s slot when A is paired at a new address, replacing B’s pairing and moving its held sends.  
   **Fix:** Publish slot state only under a shared pairing-generation fence, rejecting stale snapshots.

5. **P2 — Two fleets can corrupt the same slot record.** Each fleet creates its own [slot-record mutex](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-core.rs:97), while [record writes](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/cache/cache-file.rs:32) use the same `server.json.tmp`. A foreground identity update racing a background 401 can truncate or overwrite the other writer’s temporary file; a failed save is only logged. The phone can lose the saved identity needed to distinguish that server on a later pairing.  
   **Fix:** Serialize slot-record writes with a lock shared by every fleet using that folder.

6. **P2 — An old environment reply can overwrite a new pairing’s identity.** [session-live.rs:96](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/session/session-live.rs:96) releases the state lock after checking the epoch, then reacquires it to install the reply. A re-pair between those operations lets server A’s ID and agent list overwrite server B’s state. Sends on B can then carry A’s expected environment ID and be rejected.  
   **Fix:** Check the epoch and install the environment under the same state lock.

7. **P2 — Re-pairing leaves an open chat unusable.** Re-pairing invalidates existing [chat handles](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/chat/chat-ctx.rs:40), but [AppModel.swift:114](/Users/zainzafar/projects/fun/zenro/apps/ios/Markhor/App/AppModel.swift:114) closes chats only when the slot disappears. Re-pairing the same slot through a deep link leaves the old screen open; its draft saves and sends fail, so newly typed text is not saved.  
   **Fix:** Close or rebuild that slot’s open chat handles when its pairing changes.

8. **P2 — Removed slots retain workers and return on launch.** [remove_server](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-pair.rs:154) leaves the slot in the fleet, and [startup](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-core.rs:54) reopens every slot directory. Each retained live client has two runtime workers plus listener and draft-writer threads. Repeated add/remove cycles therefore grow the app’s thread and memory use across launches.  
   **Fix:** Release retired clients and remove empty non-primary slot directories once their screens are closed.

9. **P2 — Timed-out fleet requests keep running.** [fleet-projects.rs:26](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-projects.rs:26) times out the client call, but [MarkhorClient::run](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/ffi/ffi-client.rs:47) has already spawned the work; dropping its task handle detaches it. A project list that exceeds four seconds continues paging after the UI marks the server offline, and reopening the picker starts more work.  
   **Fix:** Abort the spawned client task when its fleet call times out or is cancelled.

10. **P2 — One slow server holds back another’s background alerts.** [fleet-background.rs:25](/Users/zainzafar/projects/fun/zenro/crates/mobile-core/src/fleet/fleet-background.rs:25) waits for every check before returning any alerts, and [BackgroundRefresh.swift:66](/Users/zainzafar/projects/fun/zenro/apps/ios/Markhor/App/BackgroundRefresh.swift:66) posts only after that return. A slow server delays a healthy server’s notification until it finishes or times out; if iOS ends the task first, the ready alert is lost for that run.  
    **Fix:** Post and confirm each server’s completed alerts without waiting for the other checks.

11. **P3 — Usage can continue showing a removed server.** [AppModel.swift:43](/Users/zainzafar/projects/fun/zenro/apps/ios/Markhor/App/AppModel.swift:43) refreshes usage only for a usage event. Removing or losing a server emits connection and inbox changes, so its limit can remain in the usage island until another usage event arrives.  
    **Fix:** Recompute merged usage when the server list changes.

Five focused tests from the existing prebuilt mobile-core test binary passed. The review was read-only, and the unrelated untracked `research/` directory remains untouched.

Not checked: a fresh build, the full suite, device behavior, or runtime reproductions of the races. Confidence: 90% in the code-traced findings.

**Counts: P1: 1 · P2: 9 · P3: 1**


