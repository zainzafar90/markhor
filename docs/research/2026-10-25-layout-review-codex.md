**NO-GO for layout-parity sign-off on `59f2430`.** Reviewed against its first parent and the supplied spec. Findings include existing paths that the merge leaves unresolved.

1. **P1 — iOS focus zoom bypasses keyboard sizing.**  
   [visual-viewport-height.ts:9](/Users/zainzafar/projects/fun/zenro/apps/web/src/shell/visual-viewport-height.ts:9), [tokens.css:67](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/tokens.css:67)  
   The composer inherits a 14 px font. Safari can automatically zoom small text inputs; the handler treats every scale change as pinch zoom and returns `null`, disabling the keyboard correction during normal typing. This platform behavior is documented in [Flutter’s mobile input guidance](https://docs.flutter.dev/ui/accessibility/web-accessibility#viewport-zoom-and-mobile-text-inputs).  
   **Fix:** Give mobile text inputs at least 16 px text while preserving user zoom. Verify keyboard opening and dismissal on an iPhone.

2. **P2 — Resizing discards an edited commit message.**  
   [main-content.tsx:91](/Users/zainzafar/projects/fun/zenro/apps/web/src/shell/main-content.tsx:91), [changes-card.tsx:36](/Users/zainzafar/projects/fun/zenro/apps/web/src/git/changes-card.tsx:36)  
   Edit the commit message in the wide panel, then narrow below 1120 with default medium memory. The pane unmounts, destroying `PublishBox`’s local draft. Widening restores the panel with the generated template. T3’s [RightPanelSheet.tsx:24](/Users/zainzafar/explore/t3code/apps/web/src/components/RightPanelSheet.tsx:24) explicitly keeps its popup mounted.  
   **Fix:** Own the draft outside the responsive pane, keyed by conversation, or retain the mounted panel while hiding it accessibly.

3. **P2 — A large composer can still push Send behind the keyboard.**  
   [composer.css:2](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/composer.css:2), [composer.css:20](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/composer.css:20)  
   Only `.app` adopts the visual height. The non-shrinking composer still permits a textarea of `40dvh`, plus its controls, context and margins. A long paste can therefore exceed the keyboard-reduced space; `.app` clips the overflow. B7’s limit also applies to the whole composer, not just its textarea.  
   **Fix:** Budget the entire composer against the available app height and scroll its input internally.

4. **P2 — Fixed phone overlays ignore the corrected app height.**  
   [right-pane-sheet.css:3](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/right-pane-sheet.css:3), [shell.css:169](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/shell.css:169)  
   The sheet and drawer remain fixed to `inset: 0`; sheets additionally use `88dvh`. Shrinking `.app` does not constrain these fixed descendants. Focusing the panel’s commit textarea can leave panel content behind the keyboard. The drawer also lacks bottom safe-area padding.  
   **Fix:** Constrain overlays to the corrected visible viewport and apply their own safe-area padding.

5. **P2 — Visual viewport panning receives no correction.**  
   [visual-viewport-height.ts:28](/Users/zainzafar/projects/fun/zenro/apps/web/src/shell/visual-viewport-height.ts:28)  
   The handler reads height and `window.scrollY`, but ignores `visualViewport.offsetTop`. When the visual viewport pans with `scrollY === 0`, an offset-only scroll produces no corrective write. This leaves the shell displaced or introduces a composer-to-keyboard gap. WebKit has a [reported reproduction of this distinction](https://bugs.webkit.org/show_bug.cgi?id=311821).  
   **Fix:** Track the visible viewport’s position as well as height, apply an initial measurement, and verify positioning through keyboard dismissal. The missing response was reproduced with mocked viewport events; device behavior remains unverified.

6. **P2 — An open drawer leaves the right pane interactive above its backdrop.**  
   [right-pane-layout.css:22](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/right-pane-layout.css:22), [shell.css:150](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/shell.css:150), [main-content.tsx:76](/Users/zainzafar/projects/fun/zenro/apps/web/src/shell/main-content.tsx:76)  
   At 800 px, open a session sheet, then open the conversation drawer. The sheet is at z-index 25, above the drawer backdrop’s 20, and only `<main>` becomes inert. Panel controls remain clickable and focusable while the drawer is open.  
   **Fix:** Put the pane below the drawer backdrop and make it inert during drawer ownership, or prevent both overlays from opening together.

7. **P2 — Automatic sidebar collapse loses focus.**  
   [shell-sidebar.tsx:35](/Users/zainzafar/projects/fun/zenro/apps/web/src/shell/shell-sidebar.tsx:35), [sidebar-drawer.css:29](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/sidebar-drawer.css:29)  
   Focus a conversation control at 1024 px, then narrow to 1023. `drawer.open` remains false, so the focus effect does not run; CSS hides the focused list. There is no fallback for this transition. T3 explicitly transfers focus before applying inertness in [ui/sidebar.tsx:221](/Users/zainzafar/explore/t3code/apps/web/src/components/ui/sidebar.tsx:221).  
   **Fix:** Include responsive visibility in focus ownership and retain enough focus history to recover to a visible opener without stealing focus from a dialog.

8. **P2 — The focus-return fix misses pane-content replacement.**  
   [right-pane.tsx:27](/Users/zainzafar/projects/fun/zenro/apps/web/src/shell/right-pane.tsx:27), [right-pane.tsx:79](/Users/zainzafar/projects/fun/zenro/apps/web/src/shell/right-pane.tsx:79)  
   Activate “View diff” or “← Session” with the keyboard. The focused subtree disappears, but `RightPane` remains mounted, so its unmount-only cleanup does nothing. Focus falls out of the pane.  
   **Fix:** Transfer focus when switching panel content, including transitions caused by width changes. Zeron’s [navigation_focus.rs:26](/Users/zainzafar/explore/comet/crates/ui/src/shell/navigation_focus.rs:26) retains focus origin through detachment.

9. **P2 — Escape does not close a sheet opened from its keyboard trigger.**  
   [right-pane.tsx:70](/Users/zainzafar/projects/fun/zenro/apps/web/src/shell/right-pane.tsx:70)  
   Opening the sheet does not move focus from the header toggle. Escape therefore bubbles through `<main>`, never through the sibling right-pane handler. The advertised Escape behavior only works after focus enters the pane.  
   **Fix:** Give the active sheet a scoped dismissal handler that also works from its opener and respects nested overlays. The recorded non-modal design does not require a focus trap, but still needs reliable dismissal.

10. **P2 — Escape in a native dialog also closes the drawer underneath it.**  
    [use-drawer.ts:25](/Users/zainzafar/projects/fun/zenro/apps/web/src/shell/use-drawer.ts:25), [command-palette.tsx:139](/Users/zainzafar/projects/fun/zenro/apps/web/src/palette/command-palette.tsx:139)  
    Open the palette from the drawer and press Escape. The window listener closes the drawer before the dialog’s native cancellation handling. In a palette submenu, Escape should return to the parent menu, yet also dismisses the underlying drawer and invalidates its focus-return target.  
    **Fix:** Restrict dismissal to the topmost active overlay; account for modal dialogs rather than relying solely on keyboard bubbling.

11. **P2 — Fractional widths fall between the CSS modes.**  
    [sidebar-drawer.css:2](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/sidebar-drawer.css:2), [right-pane-layout.css:20](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/right-pane-layout.css:20)  
    At 640.5 px, JavaScript chooses medium, but neither phone CSS nor the `min-width: 641px` rules apply. At 1023.5 px, JavaScript still chooses drawer mode while drawer CSS no longer applies. Zooming and display scaling can produce fractional viewport widths; [W3C documents this exact breakpoint gap](https://www.w3.org/TR/mediaqueries-5/#mq-min-max).  
    **Fix:** Use complementary range queries, such as `width > 640px` and `width < 1024px`, and test fractional boundaries.

12. **P2 — The 44 px touch-target requirement remains incomplete.**  
    [touch-targets.css:2](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/touch-targets.css:2), [sidebar-rail.css:20](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/sidebar-rail.css:20), [composer-controls.css:37](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/composer-controls.css:37)  
    iPad portrait and phone landscape use desktop-sized 34 px rail controls. Composer picker triggers remain 22 px tall even on narrow phones. The checked B6 acceptance item is broader than the implemented selectors.  
    **Fix:** Cover coarse-pointer layouts beyond 640 px and include composer controls in the touch-target rules.

13. **P2 — S17 can report success with an unusable chat.**  
    [bench-gates-layout.ts:12](/Users/zainzafar/projects/fun/zenro/tools/bench/src/bench-gates-layout.ts:12)  
    The width gate checks chat width only beside a column and never verifies the expected presentation mode. An executable probe supplied all 21 sweep widths with zero-width chats and sheets everywhere: **all seven gates passed**, reporting `narrowest … Infinity px`.  
    **Fix:** Require finite, valid chat widths at every step and assert expected column/sheet behavior at the relevant boundaries.

14. **P2 — S17 cannot currently execute its required WebKit acceptance path.**  
    [bench-layout-main.ts:16](/Users/zainzafar/projects/fun/zenro/tools/bench/src/bench-layout-main.ts:16), [bench-browser.ts:74](/Users/zainzafar/projects/fun/zenro/tools/bench/src/bench-browser.ts:74), [bench-trace.ts:87](/Users/zainzafar/projects/fun/zenro/tools/bench/src/bench-trace.ts:87)  
    The runner hardcodes Chromium; client setup requires CDP and tracing requires Chromium tracing. Installing WebKit alone will not make the unchecked acceptance item runnable.  
    **Fix:** Separate portable layout/follow probes from Chromium instrumentation and provide an explicit WebKit runner.

15. **P2 — The performance gate measures tasks, not the specified frame budget.**  
    [bench-trace.ts:69](/Users/zainzafar/projects/fun/zenro/tools/bench/src/bench-trace.ts:69), [bench-gates-layout.ts:70](/Users/zainzafar/projects/fun/zenro/tools/bench/src/bench-gates-layout.ts:70)  
    Several individually sub-16 ms tasks can collectively miss a frame deadline while this gate passes. The reported task maximum does not establish the spec’s per-frame bound.  
    **Fix:** Measure frame intervals and aggregate main-thread work between frame boundaries; retain task maximum as an additional metric.

16. **P2 — S17 startup failure skips resource cleanup.**  
    [bench-layout-main.ts:15](/Users/zainzafar/projects/fun/zenro/tools/bench/src/bench-layout-main.ts:15)  
    Browser launch and server startup happen before `try/finally`. If server startup rejects, Chromium and the temporary directory are not cleaned up. Executing this failure branch with stubbed resources produced zero cleanup calls.  
    **Fix:** Establish cleanup ownership immediately after each resource is acquired and clean up partially initialized runs.

17. **P3 — Width-only resizing starts redundant scroll commands.**  
    [use-transcript-scroll.ts:172](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/use-transcript-scroll.ts:172)  
    Observing the viewport invokes `scrollToEnd()` for every width change, even when the reading column is already capped at 760 px and neither content height nor viewport height changes. The installed virtualizer starts command reconciliation even at the current end position.  
    **Fix:** Filter viewport observations by height changes while retaining content-size observation for reflow.

The cached media-query set is bounded, subscriptions remove their listeners, and the transcript observer disconnects. I found no growing leak in those paths. The visual-viewport handlers have page lifetime under the current single bootstrap, although the initializer supplies no disposer. Menus and native dialogs use the browser top layer; their numeric z-index does not put them behind the sheets.

**Verification:** 25 focused tests passed. Web and bench typecheck, lint and formatting checks passed. No files changed. Builds, full benchmarks, browser interactions and real iOS tests were not run. Browser automation required approval unavailable under this session’s policy. S17 also provides no resize evidence for diff panes or phone-width transitions.

**Confidence: 85%**, based on current source, reference comparisons and executable probes; browser-specific outcomes still need runtime confirmation.

🟡 Review complete; layout-parity sign-off needs the fixes and runtime gates above.

