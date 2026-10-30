NO-GO

- **P1 — Missing speech API can crash the chat.** [voice-synth-browser-api.ts:69](apps/web/src/voice/voice-synth-browser-api.ts:69): `instanceof SpeechSynthesis` throws when that constructor is absent. Availability is checked while rendering completed replies, before any speech click, and there is no error boundary. Reproduced `ReferenceError`. **Fix:** guard constructor availability and return an unavailable state safely.

- **P2 — Credential masking leaks spoken secrets.** [voice-speakable.ts:24](apps/web/src/voice/voice-speakable.ts:24): synthetic `Password: ` followed by an inline-code passphrase becomes “Password: [hidden] horse battery staple.” A token in the paragraph after `token:` is spoken intact. **Fix:** mask complete credential values using Markdown boundaries and preserve credential context across paragraphs.

- **P2 — Hide/crash cleanup depends on a living page.** [desktop-app.rs:163](apps/desktop/src-tauri/src/desktop-app.rs:163), [speech-out.rs:73](apps/desktop/src-tauri/src/platform/speech-out.rs:73): native cleanup handles app exit only. Hiding does not stop speech; a renderer crash cannot execute `pagehide`. A paused child can remain stopped indefinitely, retaining its watcher and polling four times per second. This breaks ENGINEERING’s explicit resource-cleanup rule. **Fix:** stop the owning reading on native hide, renderer termination and window destruction.

- **P2 — Another window can stop the active reading.** [page-bridge.js:109](apps/desktop/src-tauri/src/window/page-bridge.js:109), [speech-out-commands.rs:55](apps/desktop/src-tauri/src/platform/speech-out-commands.rs:55): every window sends global `speech_stop` on `pagehide`. Reloading idle window B stops window A’s speech without notifying A. Pause/resume/stop also lack the current-origin check used by speak. **Fix:** enforce current-origin and reading/window ownership on controls and teardown.

- **P2 — Late completion can skip a new paragraph.** [speech-out-commands.rs:17](apps/desktop/src-tauri/src/platform/speech-out-commands.rs:17), [voice-synth-shell.ts:80](apps/web/src/voice/voice-synth-shell.ts:80): completion events contain no reading ID. If an old completion arrives after Next or a replacement reading starts, the new subscription accepts it and advances prematurely. Reproduced at the adapter boundary. **Fix:** carry a reading ID through requests and events; reject stale completions.

- **P2 — Speech starts after navigation or Escape during preparation.** [voice-read-aloud.ts:57](apps/web/src/voice/voice-read-aloud.ts:57): guards are installed after asynchronous parsing, and `latest` changes only on another read request. Reproduced navigating to another chat and pressing Escape before parsing completes: the old reply still starts speaking. **Fix:** make preparation cancellable immediately and recheck ownership before starting.

- **P2 — Browser Pause → Stop → Read can remain silent.** [voice-synth-browser-api.ts:57](apps/web/src/voice/voice-synth-browser-api.ts:57): cancellation never clears the synthesizer’s paused state. A subsequent reading queues silently while the UI says “speaking.” Reproduced with a specification-conforming adapter; both `cancel()` and `speak()` preserve pause. **Fix:** reset pause after cancellation or before starting a fresh reading. [Web Speech specification](https://webaudio.github.io/web-speech-api/#tts-methods)

- **P2 — Pagination can truncate the spoken reply.** [voice-read-aloud.ts:47](apps/web/src/voice/voice-read-aloud.ts:47), [voice-reply-source.ts:13](apps/web/src/voice/voice-reply-source.ts:13): extraction reads only loaded transcript blocks. Reopening a long, tool-heavy run can leave its completion button loaded while earlier reply text is outside the page. Reading then omits that text or incorrectly reports nothing to read. **Fix:** load the complete run’s reply before extraction.

- **P3 — New comments break the documented limit.** [speech-out-commands.rs:30](apps/desktop/src-tauri/src/platform/speech-out-commands.rs:30) exceeds [ENGINEERING.md:45](ENGINEERING.md:45)’s eight-word limit; several other new comments do likewise. **Fix:** shorten constraint comments and remove narration.

Reviewed merge `259b0048` against first parent `410aaba4`. Focused voice/mock/gate tests, scoped lint/format and diff checks passed. Typechecking failed on missing `@xterm/xterm` in the existing terminal module. Native audible SIGSTOP behavior, desktop speech tests/builds and network silence remain unverified. No files edited.

Confidence: **95%** in the reported source/probe findings.

