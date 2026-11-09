# Themes

A theme is a set of colour **roles**. Components never use a raw colour: every colour in `src/styles/*.css`
comes from one of the role variables below (a test, `theme-tokens.test.ts`, fails on any raw colour outside
`tokens.css`). Switching a theme only swaps variables on `<html>`; nothing re-renders and no layout changes.

## Files

| File                                                            | What it holds                                                                                                                                                      |
| --------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `theme-roles.ts`                                                | `THEME_ROLES`, the role list, and the `Theme` type (`name`, `label`, `scheme`, `colors`).                                                                          |
| `theme-builtins.ts`                                             | `LIGHT_THEME` and `DARK_THEME`. Mirrored in `styles/tokens.css` as `light-dark(light, dark)`.                                                                      |
| `theme-named.ts`                                                | Twelve core palettes, derived on first use. `loadMoreThemes()` adds the classic, popular, editor and terminal palettes (`theme-seeds-*.ts`) from a separate chunk. |
| `theme-derive.ts`                                               | Seed (ground, ink, accent, tones, syntax) to all 42 roles; raises any failing foreground.                                                                          |
| `theme-mix.ts`                                                  | Hex normalising, mixing, alpha flattening and `raiseContrast`.                                                                                                     |
| `theme-choice.ts`                                               | The choice (`system`, `light`, `dark`, `named`) under `localStorage["markhor.theme"]`, and `applyThemeChoice`.                                                     |
| `theme-store.ts`                                                | The app-lifetime owner of the choice and custom themes; storage only persists it.                                                                                  |
| `theme-contrast.ts`                                             | WCAG ratios; text pairs ≥ 4.5:1, focus and selection indicators ≥ 3:1.                                                                                             |
| `theme-custom.ts`                                               | Imported themes under `localStorage["markhor.custom-themes"]`, at most 24, validated on read.                                                                      |
| `theme-jsonc.ts`, `theme-vscode*.ts`                            | VS Code theme import: JSONC, key map, nearest built-in fallback, warnings.                                                                                         |
| `theme-picker.tsx`, `theme-list.tsx`, `theme-import-dialog.tsx` | Settings: mode, named list, import.                                                                                                                                |

## How a theme is applied

- **Boot:** an inline script in `index.html` applies the saved choice before first paint. For a named theme it
  reads the roles the store cached under `markhor.theme-vars`. `applySavedTheme()` then applies it again.
- **System:** no `data-theme` on `<html>`; `color-scheme: light dark` lets each `light-dark()` follow the OS.
- **Light / Dark:** `data-theme="light"` or `"dark"` pins `color-scheme`; the same `light-dark()` values resolve.
- **Named:** `data-theme` is set to the theme's `scheme`, and every role is set as an inline custom property on
  `<html>` (`--bg: #…`). Inline values beat `tokens.css`. A named choice whose theme is not installed falls back
  to System and logs a warning. Previews (palette, import) apply without saving; ending one re-applies the choice.

Values are hex: `#rrggbb`, or `#rrggbbaa` where a role needs alpha (`selection`, `scrollbar-thumb`, `backdrop`,
`shadow`). Contrast checks ignore alpha.

## Named themes and contrast

Palettes are ported from deesign's theme crate (see `NOTICE.md`). `deriveTheme` keeps the backgrounds as seeded and
mixes any failing foreground toward the text colour, black or white until it passes. Adjusted from the source
palettes: faint text in all twelve; muted text in Tokyo Night Light, both GitHub and all three Ayu; tones in every
light palette (so badges pass on their tints); syntax colours in Catppuccin Latte, Tokyo Night Light and Ayu Light;
Ayu Light's accent tint and focus ring; comments in Catppuccin Mocha, Tokyo Night, Dracula, Ayu Dark and Mirage;
red in Dracula, GitHub Dark and the dark Ayus; the accent tint in Dracula and GitHub Dark.

## VS Code import

Paste JSON or pick a `.json` file (≤ 1 MB; nothing else is read: `include` and external `tokenColors` are reported,
not followed). `colors` keys map by the table below (first key present wins), `tokenColors` scopes and
`semanticTokenColors` fill the syntax roles, translucent surfaces are flattened over `bg`, and every other role comes
from the built-in of the same scheme whose `bg` is nearest. Failing contrast pairs are listed as warnings; they never
block the import.

## Roles

### Surfaces

| Role         | Used for                                        | VS Code key that maps well         |
| ------------ | ----------------------------------------------- | ---------------------------------- |
| `bg`         | Main pane, transcript ground                    | `editor.background`                |
| `bg-sidebar` | Sidebar, right panel                            | `sideBar.background`               |
| `bg-rail`    | Icon rail                                       | `activityBar.background`           |
| `bg-raised`  | Cards, composer, menus, dialogs, inputs         | `editorWidget.background`          |
| `bg-subtle`  | Card header bands, table heads, segmented track | `editorGroupHeader.tabsBackground` |
| `bg-hover`   | Hovered rows and buttons                        | `list.hoverBackground`             |
| `bg-active`  | Selected row, pressed rail button               | `list.activeSelectionBackground`   |
| `bg-user`    | The user's message                              | `input.background`                 |

### Lines and text

| Role            | Used for                                       | VS Code key                           |
| --------------- | ---------------------------------------------- | ------------------------------------- |
| `border`        | Hairlines between sections                     | `panel.border`                        |
| `border-strong` | Control and card edges                         | `input.border` / `widget.border`      |
| `text`          | Body text                                      | `foreground` / `editor.foreground`    |
| `text-muted`    | Secondary text                                 | `descriptionForeground`               |
| `text-faint`    | Mono labels, timestamps, hints (still ≥ 4.5:1) | `disabledForeground` (check contrast) |

### Action

| Role              | Used for                                            | VS Code key                           |
| ----------------- | --------------------------------------------------- | ------------------------------------- |
| `accent`          | Primary button fill                                 | `button.background`                   |
| `accent-text`     | Text on the primary button                          | `button.foreground`                   |
| `accent-tint`     | Running dot, selection rule, caret, links, radios   | `focusBorder` / `textLink.foreground` |
| `focus`           | Focus ring                                          | `focusBorder`                         |
| `selection`       | Text selection (with alpha)                         | `editor.selectionBackground`          |
| `scrollbar-thumb` | Scrollbar (with alpha)                              | `scrollbarSlider.background`          |
| `backdrop`        | Dialog and drawer backdrop (with alpha)             | `widget.shadow`                       |
| `shadow`          | Floating menus, tooltips, dialogs only (with alpha) | `widget.shadow`                       |

### Status tones

Badges are tone text on the matching `-bg`; callouts are body text on `-bg` with a 2 px tone rule.

| Role                          | Meaning                          | VS Code key                                     |
| ----------------------------- | -------------------------------- | ----------------------------------------------- |
| `tone-blue`, `tone-blue-bg`   | Running, info, worktree          | `charts.blue`, `editorInfo.background`          |
| `tone-amber`, `tone-amber-bg` | Needs you, queued, warning       | `charts.yellow`, `editorWarning.background`     |
| `tone-orange`                 | Interrupted                      | `charts.orange`                                 |
| `tone-red`, `tone-red-bg`     | Failed, denied, deletions        | `charts.red`, `inputValidation.errorBackground` |
| `tone-green`, `tone-green-bg` | Done, allowed, additions, online | `charts.green`                                  |
| `tone-gray`                   | Unknown environment              | `disabledForeground`                            |

### Code

| Role                 | VS Code key / token scope                           |
| -------------------- | --------------------------------------------------- |
| `code-bg`            | `textCodeBlock.background`                          |
| `code-inline-bg`     | `textPreformat.background`                          |
| `syntax-keyword`     | `keyword`, `storage`                                |
| `syntax-string`      | `string`                                            |
| `syntax-number`      | `constant.numeric`, `constant.language`             |
| `syntax-comment`     | `comment`                                           |
| `syntax-title`       | `entity.name.function`                              |
| `syntax-type`        | `entity.name.type`, `support.type`                  |
| `syntax-attr`        | `entity.other.attribute-name`, `variable.parameter` |
| `syntax-addition-bg` | `diffEditor.insertedLineBackground`                 |
| `syntax-deletion-bg` | `diffEditor.removedLineBackground`                  |

## Adding a theme

Build a `Theme` with every role, run `contrastFailures(theme.colors)` and fix what it lists, then pass it in the
`installed` list to `applyThemeChoice`. Adding a role means: add it to `THEME_ROLES`, both built-ins and
`tokens.css`; the tests catch any one of the three left out.
