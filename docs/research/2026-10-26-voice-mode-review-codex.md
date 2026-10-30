NO-GO — PR #19, first-parent diff `85f11bd^1..85f11bd`.

- **P1 — Read aloud can become an unintended voice send.** [voice-mode-hear.ts:89](apps/web/src/voice/voice-mode-hear.ts:89), [voice-mode-speaker.ts:41](apps/web/src/voice/voice-mode-speaker.ts:41). Starting Read aloud while listening leaves the mic open. Replacing a voice reading also reports “ended” and reopens the mic while the replacement speaks. The controller/reader probe reproduced recognized playback being sent. **Fix:** coordinate every reading with microphone ownership; reopen only after the shared reader is idle. Violates B7.

- **P1 — Revoking browser recognition leaves capture running.** [use-voice-mode.ts:39](apps/web/src/voice/use-voice-mode.ts:39). Switching the opt-in off updates future recognizer selection but never cancels the current take. Its reopening wrapper retains the browser recognizer too. The probe showed selection becoming unavailable while capture remained listening with zero aborts. **Fix:** immediately end browser capture on consent withdrawal and recheck consent before reopening. Violates B6 and decision 8.

- **P1 — The dictation claim does not cover capture’s lifetime.** [use-dictation.ts:90](apps/web/src/dictation/use-dictation.ts:90). Dictation starts before its effect acquires the claim, ignores acquisition failure, and releases the claim on unmount while `dispose()` can still be finishing capture. A new chat’s voice session can therefore acquire ownership during the previous take’s shutdown. **Fix:** acquire before recognition starts, reject failed acquisition, and retain ownership until capture closes. Violates the shared-mic constraint.

- **P2 — Transcript stalls are treated as silence.** [voice-mode-take.ts:106](apps/web/src/voice/voice-mode-take.ts:106). Silence measures time since changed transcript text; audio levels never affect it. A recognizer buffering an unfinished phrase for 1.2 seconds triggers finishing despite continuing audio, followed by automatic sending. **Fix:** use a speech-activity/end signal; pause conservatively when completion is uncertain. Violates B5’s end-of-speech rule.

- **P2 — An edit tap can lose to the send deadline.** [voice-mode-bar.tsx:55](apps/web/src/voice/voice-mode-bar.tsx:55). Editing cancels only on `click`. Pointer-down at 1,990 ms followed by release at 2,010 ms lets the timer send first; the subsequent edit does nothing. **Fix:** cancel the window on pointer-down, retaining keyboard activation. Reproduced with the controller.

- **P2 — Startup failures retain resources indefinitely.** [voice-mode-session.ts:45](apps/web/src/voice/voice-mode-session.ts:45). A denied mic pauses the session, retaining the microphone claim, wake lock and tone context. The listening timer is gone, so the two-minute timeout cannot end it. After three simulated minutes, both claims remained held with zero timers. **Fix:** end failed startup or maintain a session-level inactivity deadline. Violates B9.

- **P2 — The 90-second speech cap is not enforced.** [voice-mode-rules.ts:36](apps/web/src/voice/voice-mode-rules.ts:36). The cap estimates duration from whitespace-separated words. A 26,000-character Japanese passage passes intact, and no playback deadline stops it. **Fix:** enforce an elapsed playback deadline, then announce “The rest is on screen” and resume listening. Violates B5.

- **P2 — Unsent transcripts disappear on reload.** [voice-mode-controller.ts:45](apps/web/src/voice/voice-mode-controller.ts:45). Only confirmation-window text reaches `keepPending`; listening partials are discarded on end, and neither phase persists words while active. Hiding mid-sentence preserved no draft in the probe. Reload also loses confirmation text. **Fix:** persist recoverable voice draft text before submission and clear it after durable outbox admission. Violates the crash/reload requirement.

- **P2 — Reconnecting is incorrectly considered online.** [use-voice-mode.ts:31](apps/web/src/voice/use-voice-mode.ts:31). `connection !== "offline"` includes `reconnecting`. With a known environment and unreachable server, the message enters the outbox without the required spoken “Not connected; it will send when back” warning. **Fix:** require `connection === "connected"` for online feedback.

- **P2 — Recording a shortcut can activate the microphone.** [use-voice-mode-guards.ts:23](apps/web/src/voice/use-voice-mode-guards.ts:23). The window capture handler consumes the voice binding before the shortcut recorder’s target handler receives it. Recording the current binding—or testing that collision in another picker—runs voice instead. **Fix:** suspend action dispatch while shortcut recording is active.

- **P3 — New exported helpers omit required return types.** [scenario-voice-mode-page.ts:24](tools/bench/src/scenario-voice-mode-page.ts:24). `counts`, `phaseIs` and `emitWords` rely on inferred exported returns despite ENGINEERING.md’s explicit annotation rule. **Fix:** annotate those boundaries.

152 focused web tests and 22 benchmark tests passed; lint, formatting and diff checks passed. Typecheck failed because this checkout cannot resolve unchanged dependency `@xterm/xterm`. Build, real mic/speaker, phone interruption/lock and network capture were not verified. No files edited.

**Confidence: 95% in NO-GO**, based on source tracing and in-memory reproductions with fake I/O.

