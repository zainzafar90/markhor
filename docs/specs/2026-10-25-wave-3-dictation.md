# Wave 3: Dictation

2026-10-25. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @18460f7.

## Goal
Talk instead of type in the composer on the Mac and on the phone. Audio stays on the device. Nothing is downloaded, and nothing goes to the Markhor server or a cloud service.

## Behaviours

B1 (Must). The system's own dictation works in the composer with no lost or doubled words. That means macOS Dictation (the mic key or Fn Fn) in Chrome, Safari and the desktop app, and the iPhone and Android keyboard mic. While text is being composed:
- ArrowUp history and `/` and `@` menus don't fire.
- Send doesn't fire.
- The draft is saved from input events, so dictated text survives a reload.

This is the zero-code path, and the phone story in wave 3.
Source: T3 notes that bare DOM focus "can misplace fast dictation" (`t3code/apps/web/src/components/ComposerPromptEditorTiptap.tsx:1648`). Markhor composer is a plain textarea (`apps/web/src/composer/composer.tsx:113-136`), and wave 2 already ignores keys during IME composition (wave 2 composer-power B1 to B4).

B2 (Must, desktop app). A mic button in the composer and a hold-to-talk shortcut, rebindable, with a default to be picked against the existing keys. It uses macOS on-device speech recognition through the desktop shell, so audio never leaves the Mac. Partial words appear in grey at the cursor while you speak. On release they become normal text.
Source: Zeron is hold-to-talk on `mod-d` (`comet/crates/ui/src/settings.rs:1450,1478`; `comet/crates/ui/src/composer.rs:2903-2972`), with no partials: "decodes once on Stop" (`comet/crates/voice/NOTICE.md`).

B3 (Must). A tap on the mic toggles instead of hold: tap to start, tap to stop. This helps keyboard and pointer users. A press under 300 ms with no speech shows "Hold to talk, or tap to start".
Source: Zeron `Tapped` hint (`comet/crates/ui/src/dictation.rs:166-172`).

B4 (Must). Text goes where the cursor was when dictation started. If the draft changed in the meantime (typed on, or changed on another device), the text goes at the end with a short "Added at the end". Speech is never thrown away.
Source: Zeron and T3 both refuse to insert when the draft changed, which loses the speech (`comet/crates/ui/src/dictation.rs:260-275`; `t3code/packages/client-runtime/src/voice-input/controller.ts:60-110`).

B5 (Must). Permissions: macOS asks for Microphone and Speech Recognition the first time. A denial shows "Allow Microphone and Speech Recognition for Markhor in System Settings → Privacy & Security", with a button that opens that page. The app needs the two usage strings and, when signed, the audio-input entitlement.
Source: Zeron's denied copy and plist (`comet/crates/ui/src/dictation.rs:78-83`; `comet/dist/macos/Info.plist:40-41`; `comet/dist/macos/Zeron.entitlements:5`). Markhor's plist has neither string (`apps/desktop/src-tauri/Info.plist:5-9`).

B6 (Must). Limits and states:
- Listening shows a level meter and the elapsed time.
- One take is at most 2 minutes. A countdown shows in the last 15 s.
- Esc cancels and discards.
- Recording stops when the window is hidden or the app loses focus.
- There is a visible indicator the whole time the mic is open.

Source: Zeron caps at 60 s (`comet/crates/voice/src/lib.rs:17`). T3 caps at 5 min (`controller.ts:5`). Zeron phase copy (`dictation.rs:174-197`).

B7 (Must). Language follows the system language. A setting picks another one if the Mac supports it on device. If on-device recognition isn't available for a language, the mic says so and doesn't fall back to a server.
Source: Markhor rule (no audio to a cloud service). T3's iOS path also uses Apple's on-device transcriber only (`t3code/apps/mobile/src/native/voiceTranscription.ios.ts:1-98`).

B8 (Should). In a desktop browser without the app, a mic button uses the browser's speech API. It is off by default, and a setting says plainly where the audio goes (Chrome sends it to Google).

B9 (Later). Send on release, voice commands ("send", "new line"), a Markhor mic button on the phone (the keyboard mic covers it), and pick-your-mic.

## Markhor today
- There is no mic or speech code anywhere (grep of `apps`, `crates`, `docs` for microphone, getUserMedia, SpeechRecognition found nothing).
- The desktop shell has no microphone usage string and no entitlements file (`apps/desktop/src-tauri/Info.plist:5-9`). Its capabilities allow only the local page commands (`apps/desktop/src-tauri/capabilities/local-page.json:7-12`). The minimum macOS is 13.0 (`apps/desktop/src-tauri/tauri.conf.json:23-30`).
- The page bridge exposes `wake`, `focusComposer` and `openChat` (`apps/desktop/src-tauri/src/window/page-bridge.js:43-56`). Dictation adds start, stop and partial/final events.
- The composer insert helper exists (`apps/web/src/composer/composer-insert.ts:9-37`). Dictation needs insert-at-position and replace-the-partial on top of it.

## Edge cases
- Two devices: dictation is local. B4 covers a draft changed by another device mid-take.
- Offline: on-device recognition works offline. The text waits in the draft like typing.
- VPS vs Mac: no difference. Audio never touches either server.
- Crash or quit mid-take: the partial is lost. Text from finished takes is in the draft.
- Other apps using the mic (a call): the start fails with "Microphone is busy".
- Long silence: after 10 s of no speech, the take ends with "No speech heard".
- Composer has a selection when you start: the take replaces the selection. An empty result never erases it (Zeron `dictation.rs:260-275`).
- Phone: B1 only. Typing and dictation mixed on iOS must not duplicate the last word (test on device).

## Performance budget (S27)
| What | Target | How measured |
| --- | --- | --- |
| Press to "Listening" | ≤ 300 ms (permission already granted) | S27 manual on the Mac, logged timestamps |
| Release to final text, 10 s of speech | ≤ 800 ms | S27 manual |
| Partial updates | ≤ 10 renders/s, no long task, S11 keystroke p95 unchanged | Render counter |
| Idle cost | 0: mic closed, no recognizer alive | Activity Monitor and S18 idle numbers unchanged |
| App size added | ≤ 200 KB, no model files | S18 app size |

## Their bugs to avoid
- Zeron's on-device Parakeet model is a ~670 MB download, macOS arm64 only (`comet/crates/voice/model.json:1-23`; `comet/crates/voice/src/lib.rs:572`). Lesson: use the OS recognizer. Disk is tight.
- Zeron and T3 drop the transcript when the draft changed (B4).
- T3 has three heavy components (459, 261 and 237 lines) for a mic button (`t3code/apps/mobile/src/features/voice-input/*`), and needs iOS 26 (`voiceTranscription.ios.ts:36-52`). Lesson: one small component, and rely on the keyboard mic on phone.

## Left out on purpose
Zeron's Parakeet model, its download and its meter and waveform crates, and Codex realtime voice sessions (`comet/crates/voice-session`, `voice-media`, which stream audio to OpenAI). T3's Expo audio stack. The phone keyboard's mic already does phone dictation well.

## Hard constraints
- No audio or transcript goes to the Markhor server or any network service in B1 to B7.
- Adding usage strings and entitlements changes the signed app's privacy surface, so it needs Zain's OK (AGENTS.md).
- The native part is one small shell module behind the page bridge. The web part is one component and one hook, each under 200 lines.

## Acceptance checklist
- [ ] macOS Dictation and the iOS keyboard mic insert text with no loss, and no history or menu pops (B1).
- [ ] The desktop app mic works hold-to-talk and tap-to-toggle with grey partials (B2, B3).
- [ ] A draft changed mid-take gets the text at the end with a note (B4).
- [ ] Permission denied shows the settings path (B5).
- [ ] The 2 min cap, Esc, hidden-window stop and the indicator work (B6).
- [ ] No network traffic during a take (B7; check with the S18 network script).
- [ ] The S27 targets are met; S11 and S18 don't regress.

## Not verified
- Which macOS 13+ versions support on-device recognition for which languages, and whether partial results arrive in on-device mode.
- Whether WKWebView in the desktop app exposes the browser speech API at all (B8 is browser only).
- iOS keyboard dictation with our textarea was not tried on a device.
