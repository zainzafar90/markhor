**NO-GO — fix the correctness and accessibility issues below.** Reviewed `1d4c4b4..82f0300` read-only. Findings are ranked by impact; performance findings describe code costs, not measured browser timings.

1. **P2 — Importing a distinct theme can silently overwrite another.**  
   [theme-vscode-fallback.ts:37](/Users/zainzafar/projects/fun/zenro/apps/web/src/theme/theme-vscode-fallback.ts:37), [theme-custom.ts:106](/Users/zainzafar/projects/fun/zenro/apps/web/src/theme/theme-custom.ts:106)  
   Names become storage IDs through a lossy ASCII slug. “C++” and “C#” both become `custom-c`; “夜” and “昼” both become `custom-theme`. Saving the second removes the first without warning.  
   **Fix:** Disambiguate IDs when different labels collide, or require an explicit replacement choice.

2. **P2 — The theme list pushes settings controls beyond an unscrollable viewport.**  
   [theme-picker.tsx:39](/Users/zainzafar/projects/fun/zenro/apps/web/src/theme/theme-picker.tsx:39), [theme.css:1](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/theme.css:1)  
   The added list consumes up to 320px. Its enclosing `.sidebar-settings` has no scrolling, while `.app` clips overflow. The committed [1280×800 screenshot](/Users/zainzafar/projects/fun/zenro/apps/web/docs/screenshots/themes-settings-list.png) already cuts off the pairing form; shorter windows lose more controls. Scrolling the theme list cannot reveal them.  
   **Fix:** Make the settings panel fill the available height with `min-height: 0` and `overflow-y: auto`.

3. **P2 — Palette project search silently omits existing projects.**  
   [use-palette-sources.ts:31](/Users/zainzafar/projects/fun/zenro/apps/web/src/palette/use-palette-sources.ts:31), [use-sidebar-model.ts:38](/Users/zainzafar/projects/fun/zenro/apps/web/src/shell/use-sidebar-model.ts:38)  
   Palette projects come directly from the sidebar’s filtered, paginated index. With more than 50 projects, an unloaded project cannot be found. An active sidebar filter also hides unrelated projects from the palette. Chats belonging to omitted projects lose their project-name search field.  
   **Fix:** Give palette search its own project query/pagination scope, independent of the sidebar filter, and expose incomplete/loading results.

4. **P2 — Failed message searches are presented as “Nothing matches.”**  
   [palette-status.tsx:36](/Users/zainzafar/projects/fun/zenro/apps/web/src/palette/palette-status.tsx:36)  
   Search for text with no local matches while the message request fails or returns `invalid`. `nothing` becomes true and replaces the explanatory error with “Nothing matches.” This also violates ENGINEERING’s rule against converting failures into empty results.  
   **Fix:** Prioritize failure/invalid messages; show the empty result only after a successful search confirms it.

5. **P2 — Building palette sources can perform quadratic work before the dialog opens.**  
   [use-palette-sources.ts:28](/Users/zainzafar/projects/fun/zenro/apps/web/src/palette/use-palette-sources.ts:28), [use-workspace-index.ts:139](/Users/zainzafar/projects/fun/zenro/apps/web/src/shell/use-workspace-index.ts:139)  
   Every worktree chat calls `index.worktree()`, which searches the worktree array linearly. With 10,000 chats and 10,000 distinct live worktrees, source construction performs approximately **50 million ID comparisons**, synchronously before `showModal()`. The ranking test excludes this preparation.  
   **Fix:** Build a worktree lookup map once per index update and use constant-time branch lookups.

6. **P2 — Moving the selection reranks all 10,000 chats.**  
   [command-palette.tsx:38](/Users/zainzafar/projects/fun/zenro/apps/web/src/palette/command-palette.tsx:38), [palette-rank.ts:101](/Users/zainzafar/projects/fun/zenro/apps/web/src/palette/palette-rank.ts:101)  
   Arrow keys and pointer movement change `nav.active`, triggering another complete ranking pass. A broad query matching every chat scores and sorts all 10,000 entries again merely to move the highlight between twelve displayed results.  
   **Fix:** Memoize sections against query, menu, source data and ranking context; keep selection changes outside that computation.

7. **P2 — Palette navigation intercepts IME composition keys.**  
   [command-palette.tsx:92](/Users/zainzafar/projects/fun/zenro/apps/web/src/palette/command-palette.tsx:92)  
   Composition is checked only for Enter. When an IME emits ArrowDown/ArrowUp with `isComposing=true`, the handler prevents the normal action and moves the palette selection, interfering with candidate navigation.  
   **Fix:** Return immediately for composing events before handling any palette navigation keys.

8. **P2 — Touch and assistive-technology users lack explicit Back/Close controls.**  
   [command-palette.tsx:121](/Users/zainzafar/projects/fun/zenro/apps/web/src/palette/command-palette.tsx:121)  
   Submenu return depends on Escape or Backspace; closing depends on Escape or a backdrop click. Neither action has a semantic button. A phone user entering “Change theme” has no visible Back action, and the backdrop is unavailable through normal focus navigation.  
   **Fix:** Add labelled Close and submenu Back buttons, retaining the shortcuts.

9. **P2 — Menus follow anchors after those anchors become clipped.**  
   [menu.tsx:45](/Users/zainzafar/projects/fun/zenro/apps/web/src/ui/menu.tsx:45)  
   Open a chat menu, then scroll its row above the conversation list’s top edge while it remains inside the browser viewport. `isOnScreen()` checks only viewport bounds, so the top-layer menu remains visible over the sidebar header even though its anchor is hidden by the scroll container. Previously scrolling closed it.  
   **Fix:** Check the anchor against its scroll-container clipping bounds, or close on anchor-container scroll until that visibility check exists.

10. **P2 — Partial storage failure restores the theme flash.**  
    [theme-store.ts:87](/Users/zainzafar/projects/fun/zenro/apps/web/src/theme/theme-store.ts:87), [index.html:20](/Users/zainzafar/projects/fun/zenro/apps/web/index.html:20)  
    Near the storage quota, writing the small theme choice can succeed while writing its larger variable cache fails. `unsaved` remains false. On reload, the boot script rejects the missing/mismatched cache and leaves the system palette active until application JavaScript applies the named theme.  
    **Fix:** Persist choice and boot variables atomically in one validated record, and surface persistence failure.

No imported-theme HTML/JavaScript/CSS injection path was found: colors are hex-normalized, output roles are fixed, text uses React escaping, and external theme references are not fetched. All **56 changed text files** are within 200 lines. Only literal `as const` assertions appeared; no explicit `any` or unsafe casts were found. `git diff --check` passed.

Tests, build, live focus/ARIA checks, and first-paint/10k timings remain unrun. Nested isolation failed with `sandbox_apply: Operation not permitted`; the [security-audit skill](/Users/zainzafar/.agents/skills/security-audit/SKILL.md) requires: “If every control cannot be enforced, do not execute target code.”

**Confidence: 90% overall**, based on source traces and committed screenshots; runtime impact remains unmeasured.

🟢 Read-only review complete; checkout unchanged.

