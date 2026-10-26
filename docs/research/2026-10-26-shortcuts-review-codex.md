NO-GO

- **P1 — A valid shortcut can also send the draft.** [shortcut-collision.ts:27](/Users/zainzafar/projects/fun/zenro/apps/web/src/shortcuts/shortcut-collision.ts:27) reserves only `Mod+Enter`. Binding New chat to `Alt+Enter` succeeds; pressing it in the composer executes both Send and New chat. **Fix:** reserve every chord consumed by fixed send handlers and ensure one event dispatches one action.

- **P2 — Default modifier aliases change meaning.** [composer-keys.ts:112](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/composer-keys.ts:112). On Mac, `Ctrl+Enter` previously selected the alternate queue/steer action; now it performs the primary send. `Ctrl+S` also loses stash/save behavior. **Fix:** preserve existing default aliases and include them in collision checks.

- **P2 — Editor scope is declared but unenforced.** [file-editor-panel.tsx:52](/Users/zainzafar/projects/fun/zenro/apps/web/src/file-editor/file-editor-panel.tsx:52). With a dirty file open and the composer focused, default ⌘S both stashes the draft and saves the file. This retained behavior violates B5. **Fix:** gate Save file on editor focus and honor event consumption.

- **P2 — Recording can execute the shortcut being recorded.** [use-shortcut-recording.ts:74](/Users/zainzafar/projects/fun/zenro/apps/web/src/shortcuts/use-shortcut-recording.ts:74). Recording handles events at the button, after window capture handlers. Recording the voice shortcut activates voice and never reaches the chip; chat shortcuts also navigate during recording. **Fix:** suspend normal shortcut dispatch while recording.

- **P2 — Swap can report success for a conflicting map.** [shortcut-swap.ts:35](/Users/zainzafar/projects/fun/zenro/apps/web/src/shortcuts/shortcut-swap.ts:35). Swapping New chat onto ⌘S moves Stash, but leaves Save file on ⌘S. Reload then rejects both saved changes. **Fix:** validate both assignments against the complete resulting map before writing.

- **P2 — Reset changes another action.** [shortcut-store.ts:83](/Users/zainzafar/projects/fun/zenro/apps/web/src/shortcuts/shortcut-store.ts:83). Swap New chat with Command palette, then reset New chat: Palette also falls back to its default. **Fix:** collision-check Reset and offer Swap or refuse it without changing other bindings.

- **P2 — The new editor default displaces an existing binding.** [shortcut-actions.ts:62](/Users/zainzafar/projects/fun/zenro/apps/web/src/shortcuts/shortcut-actions.ts:62). A valid pre-merge configuration with Stash unassigned and New chat on ⌘S loses that binding after upgrading. **Fix:** track known action IDs and start the newly added conflicting action Unassigned, as specified.

- **P2 — Recent-chat keyup handling regresses.** [chat-shortcuts.ts:57](/Users/zainzafar/projects/fun/zenro/apps/web/src/conversations/chat-shortcuts.ts:57). Releasing Shift while Control remains held prematurely commits the cycle and changes subsequent navigation. A standalone F13 binding never ends its cycle on keyup. **Fix:** track the cycle’s base modifier and handle standalone-key release.

- **P2 — Text-entry events can become commands.** [shortcut-match.ts:11](/Users/zainzafar/projects/fun/zenro/apps/web/src/shortcuts/shortcut-match.ts:11). A composition event with `keyCode=229`, `key="Process"` and `isComposing=false` can match through its physical code. AltGr+Q typing `@` also triggers New chat when bound to `Ctrl+Alt+Q`. **Fix:** preserve and check IME-229 and AltGraph information before matching.

- **P2 — One corrupt value discards every valid binding.** [shortcut-storage.ts:21](/Users/zainzafar/projects/fun/zenro/apps/web/src/shortcuts/shortcut-storage.ts:21). `{"find.chat":"Mod+G","chat.new":42}` resets Find too and reports only a whole-file error. This retained validation violates B7. **Fix:** validate entries individually and preserve valid bindings.

Confidence: **95%**. Passed 172 focused tests, typecheck, lint, formatting and diff checks; separate in-memory probes reproduced the findings. No files changed. Build, browser/WKWebView and S11/S54 benchmarks were not run.

