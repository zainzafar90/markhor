# Wave 2: Layout parity (medium widths and phone/desktop)

2026-10-25. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @999cb85.

## Goal
The chat stays readable at every window width, and every action on desktop can be done on a phone, and the reverse. Opening the session panel must never crush the chat.

## Behaviours

**B1 (Must). Chat column floor.** With sidebar and a right pane both open, the chat column is never narrower than 480 px. If it would be, the right pane stops being a column and becomes an overlay sheet (B2).
Source: T3 keeps main content at least 640 px when dragging the sidebar (`t3code/apps/web/src/components/threadSidebarWidth.ts:4`, `t3code/apps/web/src/components/AppSidebarLayout.tsx:410-414`). Zeron keeps the pane inside a budget that reserves the conversation (`comet/crates/ui/src/shell/files_panel.rs:177`, `comet/crates/ui/src/settings.rs:49-51`). Markhor has no floor (see Markhor today).

**B2 (Must). Three width modes, not two.** Wide (room for chat floor plus panel): panel is a column. Medium: panel is an overlay sheet from the right, over the chat, with a backdrop; the chat does not resize. Phone (640 px and under): bottom sheet, as today.
Source: T3 switches the right panel to a sheet at 980 px (`t3code/apps/web/src/rightPanelLayout.ts:1`, `t3code/apps/web/src/components/ChatView.tsx:661,968-978`). Zeron has a "takeover" mode when it does not fit (`comet/crates/ui/src/shell/files_panel.rs:185-196`). Markhor has only two modes.

**B3 (Must). Sidebar collapses before chat shrinks.** Below the medium line the sidebar rail+list becomes a drawer, as on phone, so the chat gets the width. Medium mode keeps only the 48 px rail.
Source: T3 `Sidebar collapsible="offcanvas"` (`t3code/apps/web/src/components/AppSidebarLayout.tsx:405-406`). Zeron fixes a minimum window of 900x600 so it never faces this (`comet/crates/ui/src/lib.rs:422`). Markhor: sidebar is always a fixed 316 px column above 640 px.

**B4 (Must). Follow-bottom survives a resize.** If the chat is pinned to the bottom while streaming, a window resize, a panel opening or closing, or a sidebar change keeps it pinned (gap 0 px at the next painted frame). If the user scrolled up, the visible row holds its position (drift 1 px or less).
Source: Markhor `apps/web/src/transcript/use-transcript-scroll.ts:170` (ResizeObserver on the column). Bench S8 covers rewrap, not a pane open.

**B5 (Must). Panel memory per width class.** Remember panel open/closed separately for wide and medium. Phone never remembers (as today). Resizing across a line restores what that class last had; it never opens a sheet on its own at medium or phone.
Source: Markhor `shell/use-panel-state.ts:3-35` keeps one flag for desktop. T3 stores widths per key (`t3code/apps/web/src/hooks/useResizableWidth.ts:33`). Open issue: sidebar state saved but not restored, `pingdotgg/t3code#24191`.

**B6 (Must). Parity of actions.** Every action in the table below is reachable by touch with a 44 px target, and every phone-only control has a desktop route.
Source: Markhor parity table below.

**B7 (Should). Phone landscape and iPad.** At phone landscape (short height, width over 640) the header shrinks and the composer does not exceed 40% of height. On iPad portrait (768) use medium mode; iPad landscape (1024) uses wide mode. The reading column is centred with a 768 px max.
Source: Zeron iOS centres a 768 column on iPad/landscape (`comet/apps/ios/Zeron/Session/SessionViewController.swift:218-222`). Markhor `--column-width: 760px` (`apps/web/src/styles/tokens.css:121`).

**B8 (Must). Keyboard open on iOS.** The composer stays visible above the keyboard, the transcript keeps its bottom pinned if it was pinned, and no page-level scroll appears. Safe-area insets apply to the bottom sheet, composer and drawer (left/right too in landscape).
Source: Zeron iOS tests cover keyboard dismiss and composer rest (`comet/apps/ios/ZeronUITests/SessionFlowTests.swift:50,714-728,778-784`). Markhor uses `100dvh` and bottom inset only (`styles/shell.css:4`, `composer.css:44`); `visualViewport` not found in code.

**B9 (Should). Shortcut-only actions have a touch route.** New chat, chat switch 1-9, palette, rename (F2) each have a visible control.
Source: Markhor `shell/use-new-chat-hotkey.ts`, `conversations/use-chat-shortcuts.ts`, `shell/pane-header.tsx:41-46`. T3 bug: Cmd+1..9 dead when sidebar closed (`pingdotgg/t3code#21789`).

**B10 (Later). Draggable panel and sidebar widths** with the same floor as B1. Zeron has 242-400 sidebar and 360 min pane (`comet/crates/ui/src/settings.rs:40-52`).

## Markhor today
Grid `rail 48 + sidebar 268 + 1fr (+ panel 320 or diff min(52vw,780))` (`apps/web/src/styles/tokens.css:114-117`, `apps/web/src/styles/shell.css:3`, `apps/web/src/styles/panels.css:1-11`). One breakpoint, 640 px, in `shell/use-drawer.ts:3` and CSS (`shell.css:159`, `right-pane-sheet.css:2`, `sidebar-rail.css:44`).

Chat width, computed from those tokens:

| Window | Panel | Sidebar | Chat width |
|---|---|---|---|
| 1100 | session panel | 316 | 464 |
| 1100 | diff (572) | 316 | 212 |
| 900 | session panel | 316 | 264 |
| 800 | session panel | 316 | 164 |
| 800 | diff (416) | 316 | 68 |

Below 641 px the chat is full width. Between 641 and about 1000 px with the panel open, the chat is under 300 px. No min on the chat column. Panel animation applies only above 640 (`shell.css:146`). The session panel needs 320 px and the composer wraps via container query at 520 px (`composer-controls.css:89`).

Parity inventory (D = desktop route, P = phone route):

| Action | D | P | Files |
|---|---|---|---|
| Conversation list | column | drawer, menu button | `app-shell.tsx:119-146`, `pane-header.tsx:76` |
| Sidebar modes (chats, settings) | rail | `.drawer-modes` | `sidebar-rail.css:40-62` |
| Session panel | header toggle, column | header toggle, sheet | `pane-header.tsx:96`, `right-pane-sheet.css` |
| Diff | panel button, column | sheet, 88dvh | `right-pane.tsx`, `right-pane-sheet.css:38` |
| Worktrees, usage, archived | sidebar | drawer then open; header has drawer button | `main-content.tsx:46-58` |
| Palette | hotkey, sidebar search | sidebar search in drawer only | `app-shell.tsx:131`, `palette.css:166` |
| Model picker, approvals, questions, queue | composer | composer, 640 rules | `model-picker.css:117`, `approval.css:121`, `question.css:41` |
| Rename | double-click, F2 | none (no long-press) | `pane-header.tsx:11-60` |
| New chat | hotkey, button | drawer button | `use-new-chat-hotkey.ts` |
| Row actions | hover | `(hover: none)` rules | `sidebar-row-actions.css:67` |
| Switch chat 1-9 | hotkey | n/a (drawer) | `use-chat-shortcuts.ts` |

Gaps: rename on phone; palette not in the header on phone; no medium mode; no `visualViewport`; no landscape left/right insets; no tablet rule (768 to 1024). iOS Safari `100dvh` handles the URL bar but not the keyboard.

## Edge cases
- Offline: layout does not change; the floating notice stays centred and within `100% - space-8` (`shell.css:96-105`).
- Crash/restart: browser reload restores the per-class panel flag (B5); server restart changes nothing in layout. Local storage blocked: defaults apply, no throw (as `use-panel-state.ts:8-14`).
- Phone: sheet closes on rotate to wide if it was a phone sheet; it reopens as column only if wide memory says open.
- Two devices on one chat: panel and width state are per device; never synced.
- Large inputs: a 10,000-line paste or a huge diff in the sheet must not push the composer off screen; the sheet keeps 12dvh backdrop (`right-pane-sheet.css:21`).
- Resize across a line while streaming: B4 holds, no content jump, no re-mount of the transcript (scroll offset kept).
- Window narrower than 360 px: drawer plus chat only, no horizontal scroll on body.

## Performance budget
| What | Target | How measured |
|---|---|---|
| Frames off bottom while following, with a resize each 100 ms | 0 | Extend S8 follow with a width-change variant (`tools/bench/src/scenario-reflow-follow.ts`) |
| Frames where transcript shrank, panel open/close | 0 beyond the one resize frame | S8 shrink probe (`tools/bench/src/bench-shrink-main.ts`) |
| New S17 resize gate: sweep 1400 to 700 px in 20 steps, long chat | worst layout shift under 1 frame; no frame over 16 ms main-thread on Mac Chrome and WebKit | New scenario, rAF frame times plus layout-shift observer |
| Chat column width, panel open, 800 to 1400 px | 480 px or more at every step | S17 asserts column width each step |
| Panel open to first paint | 100 ms or less | S17 |
| Keyboard open on phone: composer bottom to keyboard top | 0 to 2 px gap | Manual on mid iPhone Safari, then Playwright WebKit mobile emulation |

Baseline S8 is 0 of 240 frames off bottom (`docs/perf/2026-10-25-full.md:33-34,59`).

## Their bugs to avoid
- Composer controls overlap with plan sidebar open on narrow windows: `pingdotgg/t3code#1197`. Lesson: sizing must follow the chat width (container query), not the window.
- AI chat panel overflows when the changed-file pane is widened: `pingdotgg/t3code#6181`. Lesson: B1 floor must apply to dragged widths too.
- Text clipped when tiled narrower than 840 px: `pingdotgg/t3code#8849`. Lesson: test at 700.
- Shortcuts dead in narrow windows with sidebar closed: `pingdotgg/t3code#21789`. Lesson: B9.
- Sidebar collapse saved, not restored: `pingdotgg/t3code#24191`. Lesson: B5 needs a reload test.
- Enter shortcut broken in mobile layout: `pingdotgg/t3code#16396`. Lesson: test send on phone layout.
- Zeron hides the problem with a 900x600 window floor (`comet/crates/ui/src/lib.rs:422`); a browser has no floor. Zeron issues: repo not searchable via gh (no access).

## Hard constraints
- No new dependency; CSS and `matchMedia` / `visualViewport` only.
- Each file under 200 lines, small components (`ENGINEERING.md`).
- Panel state is local to the browser; the server owns nothing here.
- Reduced motion keeps all transitions off (`apps/web/src/styles/base.css:192`).

## Acceptance checklist
Built 2026-10-25 on `worktree-agent-a5a7062c8690589f1`. Lines: phone ≤ 640, list drawer 641–1023 (rail stays),
session panel a column from 1120 (48 + 268 + 480 + 320), diff a column from 1280; below those both are sheets over
the chat. Lines live in `shell/use-shell-width.ts` and the CSS; `styles/layout-lines.test.ts` keeps them equal.

- [x] At 1100, 900, 800, 700 px with panel and diff open, chat column is 480 px or more or the pane is a sheet (B1, B2).
  Measured in mock mode: 1440 diff column 644 px beside a 480 px chat (was 375); 1100 to 800 sheets, chat 784/852/752.
- [x] Sidebar becomes a drawer at the medium line (B3). Rail opens and closes it; Escape and the backdrop close it.
- [x] Resize while streaming, pinned: gap 0; scrolled up: drift 1 px or less (B4, S8 variant). S17: 0 frames off,
  0 px drift widening 700 to 1400. A shorter window used to leave an idle pinned chat 360 px off; fixed.
- [x] Open at wide, close at medium, reload, resize back: each class restored (B5). Browser flow plus
  `shell/panel-memory.test.ts`.
- [x] Every row of the parity table works by touch at 375 px; rename and palette added (B6, B9). Shell targets are
  44 px on phones. Rename already had a touch route (row menu, Rename); palette is in the drawer (Search) and the
  rail. No header palette button was added.
- [x] iPad 768 and 1024, phone landscape render per B7 (Chromium device emulation: 1024 keeps the list, 768 is
  medium, phone landscape header 40 px, composer 38% of height).
- [ ] iOS keyboard open: composer visible, no page scroll, safe-area insets present (B8). Code is in
  (`shell/visual-viewport-height.ts`, `interactive-widget`, left/right insets); not run on a device.
- [ ] S17 resize gate passes on Chrome and WebKit. Chrome passes; WebKit is not installed here.

## Reference check after the build
Read after Markhor's version was built and measured (T3 `AppSidebarLayout`, `RightPanelSheet`, `chatCanvasLayout`,
`threadSidebarWidth`, `ui/sidebar`; Zeron `shell/panel_layout.rs`, `files_panel.rs`, `navigation_focus.rs`).
- Fixed: focus left in a collapsing list or a closing pane fell to `body`. T3 moves it out before `inert`; Zeron
  recovers it. Markhor now focuses the list on open and returns focus to the opener or the panel toggle.
- Fixed: T3's right sheet closes on Escape. Markhor's sheet does too (only when it is a sheet).
- Kept different: T3 re-renders the layout on every `resize` event; Markhor listens to three media queries only.
- Kept different: Zeron evicts the oldest-opened column and squeezes the sidebar between 242 and 400 px before
  hiding it; Markhor uses fixed lines (B3 order) and fixed widths until B10.
- Kept different: a hidden Zeron pane comes back with its tabs when space returns; Markhor restores the per-class panel
  flag (B5) but drops an open diff when the class changes.
- Already fine: T3 #21789 (shortcuts dead with the sidebar closed); Markhor's chat shortcuts read the list model, not
  the DOM.

## Not verified
- Real iOS Safari keyboard and `visualViewport` behaviour (not run; no device).
- Rendered widths are computed from tokens, not measured in a browser; dev server not started.
- T3's exact medium layout at 980 px (read the query and flags only, not the render).
- Zeron's compact-window math beyond the cited functions (`horizontal_fit`, takeover not fully read).
- Zeron GitHub issues (no access). T3 issues were read by title only.
- Whether rename has a touch path anywhere outside `pane-header.tsx`.
