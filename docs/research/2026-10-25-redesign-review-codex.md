**NO-GO — five P2 defects and one P3 defect.**

1. **P2 — “More…” overflows the New Project dialog.** [new-project-dialog.tsx:42](/Users/zainzafar/projects/fun/zenro/apps/web/src/projects/new-project-dialog.tsx:42), [ui-controls.css:61](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/ui-controls.css:61). The segmented control combines `width: 100%` with `flex: none`; “More…” and the gap then require additional width. At 375px, the button extends beyond the dialog, obstructing access to Clone. **Fix:** give the control `flex: 1; min-width: 0; width: auto` inside `.tabs`.

2. **P2 — Streaming dismisses sidebar menus.** [menu.tsx:27](/Users/zainzafar/projects/fun/zenro/apps/web/src/ui/menu.tsx:27). The capture listener closes the menu for every scroll outside it, including an unrelated transcript scroll. Opening Rename or a project menu while a long response streams therefore loses the menu on the next auto-follow adjustment from [use-transcript-scroll.ts:63](/Users/zainzafar/projects/fun/zenro/apps/web/src/transcript/use-transcript-scroll.ts:63). **Fix:** observe only scrollable ancestors of the anchor, or reposition when those ancestors scroll.

3. **P2 — Segmented selection has insufficient visual contrast.** [ui-controls.css:99](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/ui-controls.css:99). After focus leaves Theme, the selected radio is distinguished by a fill and border measuring only **1.17:1 / 1.47:1** against the light track, and **1.07:1 / 1.40:1** in dark. These fall below the [3:1 requirement for selection indicators](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html). **Fix:** add a contrasting check or rule and test state contrast alongside text contrast.

4. **P2 — Failed persistence makes Theme report the wrong selection.** [use-theme-choice.ts:25](/Users/zainzafar/projects/fun/zenro/apps/web/src/theme/use-theme-choice.ts:25). If storage rejects writes, selecting Dark updates the root successfully. Leaving Settings unmounts the picker; reopening initializes from storage again and reports System while the page remains dark. A focused React probe reproduced this mismatch. **Fix:** retain the active choice in an application-lifetime owner; treat persistence as a separate operation.

5. **P2 — Escape cannot dismiss custom tooltips.** [tooltip.tsx:61](/Users/zainzafar/projects/fun/zenro/apps/web/src/ui/tooltip.tsx:61). Focus or hover a desktop rail button, wait 350ms, then press Escape: the tooltip remains. Dismissal requires moving focus or the pointer. **Fix:** handle Escape while visible and cancel any pending show timer.

6. **P3 — Saved-theme initialization still permits a load flash.** [main.tsx:41](/Users/zainzafar/projects/fun/zenro/apps/web/src/main.tsx:41). The preference is applied only after the application module loads. With saved Dark, a light OS preference, and delayed JavaScript, the initial canvas can paint light first: module loading does not implicitly block rendering. ([HTML standard](https://html.spec.whatwg.org/multipage/scripting.html)) **Fix:** apply the guarded saved preference through a small synchronous bootstrap in `<head>`.

**Verification:** 421 tests passed; typecheck, lint, and formatting passed. A fresh in-memory CSS transform confirmed production `light-dark()` fallbacks, including forced themes. No changed source file exceeded 200 lines; no new raw component colours were found. No concrete performance regression identified. Browser verification was blocked by approval policy; build and performance benchmarks were not run. Checkout unchanged.

**Confidence: 93%** — source-traced findings, supported by focused probes; browser reproduction remains unverified.

🟢 Read-only review complete.

