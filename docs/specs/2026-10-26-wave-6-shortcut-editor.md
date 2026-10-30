# Wave 6: Shortcut editor

2026-10-26. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @17d6416.

## Goal
See every Markhor keyboard shortcut in one list and rebind any of them by pressing the new keys. Clashes with Markhor's own
keys, the browser and the OS are caught before saving. Every hint in the app shows the current binding.

Depends on: wave 3 [dictation](2026-10-25-wave-3-dictation.md), decision 7 in the [wave 3 index](2026-10-25-wave-3-specs.md):
dictation owns the collision registry (Markhor keys, browser and OS reserved keys incl. Fn Fn; refuse or warn). This
spec reuses it and adds no second checker. If this lane starts first, it builds the registry to decision 7 in the
file dictation names, and dictation adopts it. Wave 5 [voice](2026-10-26-wave-5-voice.md) B11 registers its key there.

## Behaviours

B1 (Must). One list of actions, each with an id, label, group, scope and default. Every key handler and every hint
(tooltips, palette rows, "⌘↵" labels) reads its binding from this list. Groups: Chats, Composer, Search, Panels,
Voice, Desktop app.
| Action | Default (Mac / other) | Scope |
|---|---|---|
| New chat | ⌘N / Ctrl+N | global |
| Command palette | ⌘K / Ctrl+K | global |
| Find in chat | ⌘F / Ctrl+F | global |
| Search project | ⌘⇧F / Ctrl+Shift+F | global |
| Next / previous recent chat | ⌃Tab / ⌃⇧Tab | global |
| Chat 1 to 9 | ⌘1…9 / Ctrl+1…9 | global |
| Chat above / below | ⌘↑ / ⌘↓ | global |
| Flip queue and steer; queued "Send now" | ⌘↵ / Ctrl+Enter | composer |
| Hold to dictate (wave 3) | picked by dictation | composer, hold |
| Save file (wave 4 file editor B2) | ⌘S / Ctrl+S | editor |
| Voice mode (wave 5 voice B11) | picked by voice | global |
| Focus Markhor from anywhere | off | desktop app, system-wide |
Source: Zeron's fixed list of 24 ids with labels and defaults (`comet/crates/ui/src/settings.rs:1395-1511`). T3's
84 command ids (`t3code/packages/contracts/src/keybindings.ts:37-125`). Markhor's keys are hard-coded per file today
(Markhor today below).

B2 (Must). Fixed keys are listed greyed with "Fixed": Enter to send, Shift+Enter, Esc, Tab, copy/paste/undo/select
all, ⌘↵ inside comment and edit boxes (wave 4 PR review B1, B9), and the OS keys (⌘Q, ⌘W in the desktop app, ⌘H,
⌘M, ⌘,). They can't be rebound and count as taken.
Source: Zeron reserves ⌘↵ for the composer (`comet/crates/ui/src/settings/shortcuts.rs:673-675`) but does not check its
own fixed menu keys (`comet/crates/ui/src/app_menus.rs:145-161`, palette `shell.rs:501-503`).

B3 (Must). Recording: click the key chip; it reads "Press keys…". The next combo is taken.
- Esc cancels and keeps the old binding.
- Backspace or Delete alone clears it to "Unassigned".
- Tab moves focus as usual and is never recorded.
- Bare modifiers are ignored; keep listening.
- A combo needs ⌘/Ctrl or Alt/Option, except F1 to F19 alone.
- Digits and punctuation are read by physical key, so layouts don't change them.
- Single combos only, no sequences. Leaving the chip (blur) cancels.
Source: Zeron Esc cancels, bare modifiers ignored, Backspace records "backspace", bare keys allowed
(`comet/crates/ui/src/settings/shortcuts.rs:35-43`; `settings.rs:1719-1746`). T3 records Tab when focus enters the
input (`t3code/apps/web/src/components/settings/KeybindingsSettings.tsx:739,830`) and uses `event.code` for digits
(`t3code/packages/shared/src/keybindings.ts:32-54`).

B4 (Must). Checks run through the collision registry before saving:
- Another Markhor action in an overlapping scope: refused, "⌘K is used by Command palette". A "Swap" button moves the
  old action to this action's previous key, in one save.
- A fixed key or an OS key (⌘Space, ⌘Tab, Fn Fn): refused with the reason.
- A browser key (⌘W, ⌘T, ⌘N, ⌘L, ⌘R, ⌘1…9 in a tab): saved with a warning, "Your browser may take this first; the
  desktop app gets it". Such a binding shows a small "app only" mark when Markhor runs in a browser tab.
Comparison is on the normalised combo for this platform, not the stored text.
Source: Zeron refuses clashes by comparing stored strings (`shortcuts.rs:666-671`). T3 only warns, also on raw
strings (`t3code/apps/web/src/components/settings/KeybindingsSettings.logic.ts:176-196`), and shows "The browser may
claim some shortcuts first. The desktop app receives them all." (`KeybindingsSettings.tsx:1249-1266`).

B5 (Must). Scopes, not an expression language: global, composer (the composer has focus), terminal (wave 5 terminal
has focus: it gets every key except ⌘K and the chat jumps), editor (wave 4 file editor has focus), palette. Two actions clash only if their scopes overlap.
Source: T3's `when` grammar with `!`, `&&`, `||` and a visual builder (`t3code/packages/shared/src/keybindings.ts:306-438`).

B6 (Must). Saving is immediate after a valid combo. "Reset" on a changed row puts its default back. "Reset all
shortcuts" resets only this list, after a confirm, and never touches other settings.
Source: Zeron's "Restore defaults" also resets the Voice and Appshot keys and two General settings
(`shortcuts.rs:1042-1073`). T3 has no reset-all.

B7 (Must). Bindings are saved per device, as platform-neutral text ("Mod+Shift+F"). The desktop app keeps its
system-wide shortcut in its own settings, as today. A saved file with an unknown id, bad text or a clash is loaded
key by key: the bad ones fall back to defaults and the page shows which.
Source: Zeron keeps the keymap in device-local `ui-settings.json` and falls back to defaults on a parse error
(`settings.rs:2179-2183`). T3 keeps a file per server and writes to all servers in parallel without rollback
(`KeybindingsSettings.tsx:1366-1384`). Markhor's desktop shortcut (`apps/desktop/src-tauri/src/platform/global-shortcut.rs:16-40`).

B8 (Should). A search box filters by label, group or key ("⌘⇧" finds every Cmd+Shift binding).
Source: T3 "Search keybindings" (`KeybindingsSettings.tsx:112-143`); Zeron has none.

B9 (Should). Hold actions (dictation, voice) show "Hold" next to the chip. Recording them is the same; the
press-and-release behaviour belongs to dictation.

B10 (Later). Sequences (⌘K then X), per-project keys, syncing bindings across devices, a JSON file to edit.

## Markhor today
- Hard-coded checks, one per file: new chat (`apps/web/src/shell/use-new-chat-hotkey.ts:9-11`), palette
  (`apps/web/src/palette/use-palette-hotkey.ts:10-15`), find (`apps/web/src/find/find-keys.ts:5-7`), project search
  (`apps/web/src/project-search/project-search-keys.ts:18-25`), chat jumps and Ctrl+Tab
  (`apps/web/src/conversations/chat-shortcuts.ts:13-40`), ⌘↵ (`apps/web/src/composer/composer-keydown.ts:12`,
  `apps/web/src/steer/queued-send-now.ts:20-25`).
- Settings live in the sidebar section (`apps/web/src/conversations/sidebar-settings.tsx`). Device settings use
  localStorage (theme, harness choice).
- The desktop app's system-wide shortcut is off unless set, and says when another app has it
  (`global-shortcut.rs:16-40`). No dictation key or collision registry exists yet (grep for dictation found nothing).
- ⌘N opens a new window in browsers ([feature gaps](../research/2026-10-25-feature-gaps-zeron-t3.md) #36).

## Edge cases
- Phone: no hardware keyboard, so the page says "Shortcuts need a keyboard" and is hidden from the phone settings
  list. An iPad with a keyboard gets the full page.
- Two devices: bindings differ per device on purpose; the page says "On this device".
- Desktop app vs browser on the same Mac: separate storage; the browser view marks app-only bindings (B4).
- IME composition: keys during composition never fire shortcuts (wave 2 composer-power B1 to B4).
- Non-US layouts: ⌘/ and ⌘[ are read by physical key; labels show the layout's character.
- A wave lands a new action whose default is already taken by a user binding: the new action starts Unassigned and
  the page shows a dot on it, not a silent clash.

## Performance budget (S54)
| What | Target | How measured |
| --- | --- | --- |
| Keydown lookup with 40 bindings | p95 ≤ 0.05 ms | S54 micro-bench |
| Composer keystroke | S11 unchanged | S11 |
| Shortcuts page open | p95 ≤ 100 ms; lazy chunk ≤ 15 KiB gzip | S54, bundle report |

## Their bugs to avoid
- T3 records Tab and traps keyboard users in an unassigned row (`KeybindingsSettings.tsx:739,830`). Lesson: B3.
- Zeron and T3 compare stored strings, so "cmd-s" and "mod-s" slip through (`shortcuts.rs:666-671`;
  `KeybindingsSettings.logic.ts:189`). Lesson: normalise first.
- Zeron accepts bare keys like "b" globally (`settings.rs:1728-1746`) and skips its fixed keys (`shell.rs:501-503`).
- Zeron's reset-all resets unrelated settings (`shortcuts.rs:1052-1063`).
- T3 writes its "Reset to default" as an explicit entry (`KeybindingsSettings.tsx:1419-1431`).

## Left out on purpose
T3's `when` expression language, 256-rule JSON file, file watcher and per-server sync
(`t3code/apps/server/src/keybindings.ts:578-613`). Zeron's Appshot global capture key.

## Hard constraints
- One registry, owned by dictation (wave 3 decision 7). No second conflict checker.
- No new server state; no contract change. Files named `shortcut-*`, components under 200 lines.

## Acceptance checklist
- [ ] Every current key in "Markhor today" reads from the list; hints update after a rebind (B1).
- [ ] Recording: Esc cancels, Backspace clears, Tab moves focus, bare keys refused (B3).
- [ ] Clash refused with Swap; OS key refused; browser key warned and marked (B4).
- [ ] Reset and Reset all touch only bindings (B6). A bad saved binding falls back alone (B7).
- [ ] S54 and S11 pass.

## Not verified
- Which browser keys each browser really keeps (Safari, Chrome, Firefox on macOS); the list in B4 is a starting set.
- How WKWebView in the desktop app passes ⌘W, ⌘N and ⌘1…9 to the page.
