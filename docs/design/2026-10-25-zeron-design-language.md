# Zeron design language, for Markhor

Read from Zeron's source (`~/explore/comet`, MIT, rev `4443e6b`). Nothing was run. Every Zeron value cites
`file:line`. Short paths: `ui/` = `crates/ui/src/`, `theme/` = `crates/theme/src/`, `veil/` =
`crates/veil/src/lib.rs`, `proto/` = `crates/proto/src/`. Markhor paths are under `apps/web/src/`.
Component anatomy, the full motion list and the web gaps are in
[the appendix](2026-10-25-zeron-design-language-appendix.md).

**The feel in one line:** one neutral grey ink at a few alpha steps, Geist at 11–14 px, edge-to-edge panels split by one hairline, rounded
surfaces with a 16 px blur, and every hover fading over 150 ms, with almost nothing else moving.

**Conflict to decide first:** Zain's earlier picks (`design/inputs/README.md`) say sharp edges, mono uppercase
labels and warm Maxwell / Vektra grounds. Zeron is the opposite on all three: rounded (6–26 px), sentence-case
Geist labels ("never an uppercase eyebrow", `ui/settings/widgets.rs:461-463`), neutral greys. The mapping in §7
assumes "match Zeron"; rows marked ⚑ flip those earlier picks.

## 1. Typography

Fonts: **Geist** for UI, **Geist Mono** for code, terminal and counts (`ui/theme.rs:1205-1208`; eight weights
each bundled, `ui/typography.rs:253-272`). UI sizes are rems on a 16 px base the user can set from 12 to 20
(`ui/typography.rs:87-118`, `121-123`); code, diff and terminal stay in fixed px. No letter-spacing anywhere:
GPUI has none, so the only tracking is uppercase menu headings faked with hair spaces (`ui/popover.rs:964-993`).
Weights: 400 body, 500 labels/chips/buttons, 600 headings and bold, 700 table headers.

| Role | Size / line | Weight | Colour | Source |
|---|---|---|---|---|
| Agent body text | 14 / 22 | 400 | text | `ui/markdown/render.rs:33-34` |
| Headings h1 / h2 / h3 / h4+ | 19/27, 16/24, 15/22, 14/22 | 600 | text | `ui/markdown/render.rs:866-873`, `1205-1213` |
| User bubble | 14 / 22 | 400 | text | `ui/transcript.rs:172`, `7476-7477` |
| Composer input | 14 / 22.75 | 400 | text; placeholder "Do anything…" | `ui/composer.rs:110-111`, `9861` |
| Code block | Geist Mono 12.5 / 18 | 400 | syntax | `ui/markdown/render.rs:36-37`, `ui/typography.rs:125` |
| Diff line | Geist Mono 12 / 21 | 400 | syntax | `ui/changes.rs:74`, `88` |
| Terminal | Geist Mono 13 | 400 | terminal fg | `ui/typography.rs:126` |
| Sidebar chat title | 13 / 17 | 400 | text at 80%, 100% on hover/selected | `ui/shell.rs:9272-9273`, `9022-9028` |
| Sidebar subline (project @ device, time) | 11 / 14 | 400 | muted at 50% | `ui/shell.rs:9222-9224`, `8983-8987` |
| Sidebar section header | 12 | 500 | muted at 50%, sentence case | `ui/shell/spaces.rs:2266-2268` |
| Count badge | Geist Mono 10 | 500 | muted at 70% | `ui/shell/spaces.rs:2293-2296` |
| Tool group summary / tool text | 12 / 18 | 400 | muted, text on hover | `ui/transcript.rs:110-112`, `8394-8403` |
| Composer chips (model, effort) | 12 | 500 | muted → text | `ui/pickers.rs:3895-3896` |
| Menu row / picker row | 13 | 400 | text at 90% → 100% | `ui/popover.rs:919`, `1219` |
| Menu heading | 10, uppercase, ≈0.1 em | 500 | muted | `ui/popover.rs:968-976` |
| Key hint | system UI font 11 | 400 | muted at 50% | `ui/popover.rs:1147-1158` |
| Code-block language, copy label | 11, 10.5 | 400 | muted | `ui/markdown/render.rs:2565`, `2520` |
| Dialog title / body | 15 / 13 (line 19) | 600 / 400 | text / muted | `ui/popover.rs:1292-1306` |
| Buttons (dialog) | 13 | 500 primary, 400 ghost | on-solid / muted→text | `ui/popover.rs:1327-1360` |
| Settings page title / row title / row text | 20/26, 13/17, 12/16 | 500, 500, 400 | text, text, muted | `ui/settings/widgets.rs:331-344`, `564-572`, `576-590` |

## 2. Spacing and density

Spacing ladder 4 / 8 / 12 / 16 (`ui/theme.rs:839-842`). Hairlines are 1 px everywhere.

| Thing | Value | Source |
|---|---|---|
| Titlebar (tabs, traffic lights) | 38 px | `ui/theme.rs:819` |
| Sidebar width | 256 default, 242–400 | `ui/settings.rs:40-42` |
| Sidebar chat row | 45 px (two lines), 29 compact, +14/16 with branch/PR line; padding 6 × 8; 2 px between lines | `ui/shell.rs:1015-1035`, `9036-9051` |
| Sidebar list gap / section gap / section header | 2 / 12 / 28 px | `ui/shell.rs:1038`, `ui/shell/spaces.rs:2186-2188` |
| Sidebar footer buttons | 28 px | `ui/shell.rs:1055` |
| Transcript column | 736 default, 560–1200, step 16 | `ui/settings.rs:379-382` |
| Composer width | column + 2 × 16; 768 max on a new chat | `ui/shell.rs:291-299`, `ui/composer.rs:84` |
| Composer height | 49 compact, 120 → 304 expanded (text box 76–260) | `ui/composer.rs:58-81` |
| Right pane / files panel | 520 (min 360) / 286 | `ui/settings.rs:45-52` |
| Gap between turns / blocks / beside tools / other | 16 / 12 / 12 / 8 | `ui/transcript.rs:2032-2049` |
| Fade band at transcript and sidebar edges | 24 px | `ui/theme.rs:831`, `ui/shell.rs:1122` |
| Popover card | 4 px inset, 2 px row gap, rows 6 × 8 | `ui/popover.rs:307-315`, `910-919` |
| Picker row / search row | 32 / 40 px | `ui/popover.rs:1163`, `1199` |
| Settings page | 760 max, 40 side padding, sections 32 apart, rows ≥ 60 | `ui/settings/widgets.rs:311-312`, `460`, `530-545` |

**Radii** (paths under `ui/`; concentric: inner = outer − border − inset, `ui/popover.rs:313-315`):

| 4.5 | 6 | 7 | 8 | 9 | 10 | 12 | 16 | 26 |
|---|---|---|---|---|---|---|---|---|
| inline code | controls, footer chips | menu rows | sidebar rows, chips, buttons | tool cards | panels, code blocks, palette rows | popovers, settings cards | user bubble, dialogs, palette | composer |
| `render.rs:1196` | `theme.rs:837` | `popover.rs:314` | `shell.rs:9045-9049` | `transcript.rs:8562` | `theme.rs:835`, `render.rs:2595` | `popover.rs:307` | `theme.rs:833` | `composer.rs:74` |

**Borders and dividers:** the theme border is white 10% (dark) / black 12% (light) (`theme/builtins.rs:125`).
Inside cards, dividers are lighter still: 6–8% (`ui/popover.rs:997-1005`, `1175-1186`). Light mode scales
hairlines up 1.35× so lines hold on white (`ui/theme.rs:374`). Settings cards have no outline at all, only a
4.5% fill (`ui/settings/widgets.rs:505-527`). The sidebar is the same glass plus a 5% wash and a right hairline
(`ui/shell.rs:8350-8368`).

## 3. Colour

Runtime colours come from the theme variants, not the older constants in `ui/theme.rs` (`ui/theme.rs:1408-1497`).
Hover, active and borders are **alpha over whatever is below**, not opaque greys (`theme/builtins.rs:110-126`).

| Role | Dark | Light | Source |
|---|---|---|---|
| Content plane (bg) | `#060606` | `#ffffff` | `theme/builtins.rs:246`, `280` |
| Shell / sidebar | `#0d0d0d` | `#f3f3f5` | `:247`, `:281` |
| Card | `#0e0e0e` | `#ffffff` | `:249`, `:283` |
| Raised (chips, jump pill) | `#343438` | `#ededf0` | `:248`, `:282` |
| Dialog / overlay (derived) | `#151516` / `#1b1b1c` | `#fefefe` / `#ffffff` | `:121-122` |
| Hover | white 11% | black 6% | `:123` |
| Selected row (sidebar, menus) | grey 92% at 11% | grey 10% at 6% | `ui/theme.rs:1781-1809` |
| Active (accent) | accent 18% | accent 10% | `:124` |
| Border / strong | white 10% / 18% | black 12% / 22% | `:125-126` |
| Text / muted / faint | `#e8e8ea` / `#a9a9ae` / `#85858a` | `#303035` / `#62626a` / `#797981` | `:250-252`, `:284-286` |
| Solid (primary button, send) | `#ebebef` on black | `#232328` on white | `:111-115`, `:131` |
| Accent | `#8b7cf6` | `#5b43e8` | `:253`, `:287`, `theme/lib.rs:313` |
| Accent wash / selection | 22% / 35% | 12% / 24% | `theme/lib.rs:383-385` |
| Danger / warning / success | `#f87171` / `#facc15` / `#34d399` | `#dc2626` / `#a16207` / `#15803d` | `:254-256`, `:288-290` |
| Input fill | raised at 72% | white | `:138` |
| User bubble | grey 92% at 8% | grey 10% at 4% | `ui/theme.rs:1792-1797` |
| Scrollbar thumb | text at 30% / 42% hover / 55% drag | same | `ui/theme.rs:1630-1636` |
| Modal scrim / palette scrim | black 60% / 35% | black 32% | `ui/theme.rs:1737-1754`, `ui/shell/command_palette.rs:1450` |
| Diff add / delete / hunk | success / danger, 5.5% row wash, 3 px bar at 55% | same | `ui/changes.rs:4542-4561`, `theme/builtins.rs:140-142` |

**Layering:** dark climbs by lightness in small steps (`#06 → #0d → #0e → #15 → #1b`); light keeps every floating
plane white and lets border plus shadow separate it (`ui/theme.rs:623-633`). Floating surfaces are frosted: a
16 px backdrop blur under a translucent tint (`ui/frost.rs:20`, `ui/popover.rs:317-340`); a shadow is drawn only
when frost is off, because it would show through the glass (`ui/popover.rs:334`).

**Accent use is narrow.** It marks the caret, text selection, inline code (accent text on accent wash), quote
rails, list markers, checked tasks, links and the working glyph (`ui/theme.rs:1487-1492`,
`ui/markdown/render.rs:616-650`). Buttons are **not** accent: primary and send use the near-white / near-black
solid (`ui/popover.rs:1348-1360`, `ui/composer.rs:10748-10762`). Status is tone text or a 6 px dot, failures tint
the single tool chip, never the group header (`ui/shell.rs:8765-8772`, `ui/transcript.rs:8396-8402`).

## 4. Motion (summary; full list in the appendix)

| What | Duration | Easing | Source |
|---|---|---|---|
| Every hover wash and text brighten | 150 ms | `cubic-bezier(0.4,0,0.2,1)` | `ui/motion.rs:476-481` |
| Popover in: opacity 0.3→1, 2–4 px travel | 140 ms | `ease` | `ui/motion.rs:447`, `616-639`, `ui/popover.rs:537` |
| Popover out: fade, half travel back, blur fades too | 100 ms | `ease` | `ui/motion.rs:450`, `642-670`, `ui/popover.rs:480` |
| Dialog in: fade + 2 px rise | 180 ms | `ease` | `ui/motion.rs:452`, `673-680` |
| Entrances (new content) fade + 4 px rise | 500 ms | `cubic-bezier(0.16,1,0.3,1)` | `ui/motion.rs:440`, `584-592` |
| Sidebar / pane width | 200 ms | `ease-out` | `ui/motion.rs:456` |
| Disclosure height (sections, diff files) | 180 ms | `ease-out` | `ui/motion.rs:463` |
| Tool group fold | 140 ms | `ease-out` | `ui/transcript.rs:116` |
| Tool rows appear: stagger 65 ms after 90 ms | 360 ms | expo out | `ui/transcript.rs:126-132` |
| Sidebar reorder (FLIP) | 260 ms | `cubic-bezier(0.22,1,0.36,1)` | `ui/shell.rs:967` |
| Composer compact ↔ expanded | 180 ms; first send 420 ms | ease-out / quint | `ui/motion.rs:463-468`, `ui/composer.rs:340-368` |
| Streaming text: each new chunk fades in, opacity only | 120–400 ms (3× the chunk gap) | power 1.6 | `veil:20-39`, `ui/markdown/render.rs:7-9` |
| Scroll-to / jump glide | 500 ms | `ease-in-out` | `ui/motion.rs:475` |
| Stick-to-bottom while streaming | spring (damping 0.7, stiffness 0.05, mass 1.25) | — | `ui/transcript.rs:192-220` |

**Not animated, on purpose:** switching chats or routes (snaps, `ui/composer.rs:449-457`); presses (one `:active`
in the whole app, `ui/shell/spaces.rs:8690`); text layout while streaming (opacity only); the tool header's own
colour (snaps, `ui/transcript.rs:8403`); everything under reduced motion (`ui/motion.rs:17-25`).

## 5. Component anatomy (short; detail in the appendix)

- **Sidebar:** two-line rows, no selection rail, selected = 11% wash; titles fade out over 20 px instead of `…`
  (`ui/shell.rs:1060-1080`); sentence-case section headers with a mono count when collapsed.
- **Composer:** one 26 px pill, frosted, slate hairline; chips are borderless ghosts; send is a 28 px solid circle.
- **Transcript:** agent text sits on the page with no bubble; user text in a soft 16 px bubble right-aligned at
  80% width; tools and thinking fold into one quiet "Ran 3 commands · edited 2 files" line with a rail.
- **Popovers / palette:** frosted 12 px card (palette 16 px, 560 wide), 4 px inset, concentric row radii.

## 6. Interaction feel

- Hover fades rather than snaps (tool headers excepted), and hover looks the same as the keyboard highlight (`ui/popover.rs:945-962`).
- Click anywhere on the composer pill focuses the input (`ui/composer.rs:11431-11440`); the caret stays solid
  while typing and only blinks after 500 ms idle (`ui/composer.rs:163-170`).
- Sends are optimistic: the user bubble shows at 65% until confirmed and rolls back on failure
  (`ui/transcript.rs:7478`, `ui/state.rs:1835`, `3977`). The last 12 transcripts stay cached for instant
  switching (`ui/state.rs:43-45`).
- Keys: ⌘K palette, ⌘N new chat, ⌘B sidebar, ⌘/ model picker, ⌘1–9 jump to rows (hold ⌘ to see the numbers on
  the rows), Ctrl+Tab next chat, ⌘⇧A archive; ↑↓ or Ctrl+N/P and Enter in every menu
  (`ui/shell.rs:501-507`, `ui/settings.rs:1377-1379`, `1476-1509`, `ui/shell.rs:9294-9305`, `ui/popover.rs:282-295`).
- Double-click a sidebar title to rename in place; right-click opens the menu at the pointer
  (`ui/shell.rs:9088-9107`). Hover a row 550 ms for a detail card (`ui/shell/session_hover_card.rs:16-18`).

## 7. Mapping: Zeron → Markhor now → change (by visible impact)

| # | Zeron | Markhor now | Proposed change |
|---|---|---|---|
| 1 | Geist / Geist Mono | system sans / SF Mono (`styles/tokens.css:58-62`) | Self-host Geist woff2 (OFL); set `--font-sans`, `--font-mono` in `tokens.css` |
| 2 ⚑ | Neutral `#060606/#0d0d0d`, white/`#f3f3f5`; alpha hover/border | Warm opaque greys (`tokens.css:5-14`) | Make Zeron palette the built-in light/dark in `theme-builtins.ts` + `tokens.css`; `bg-hover`, `bg-active`, `border*`, `bg-user` become `#rrggbbaa` |
| 3 ⚑ | Radii 6–26, concentric | 1–2 px (`tokens.css:91-94`) | `--radius-xs:4.5px; -sm:6px; -md:8px; -lg:12px`; add `--radius-xl:16px`, `--radius-pill:26px` |
| 4 | Floating frosted pill composer, 49 px compact | Sharp box, 2 px radius (`styles/composer.css:1-27`) | `composer.css`: radius 26, `backdrop-filter: blur(16px)`, translucent `bg-raised`, 28 px round solid send |
| 5 | 150 ms colour fade, `cubic-bezier(.4,0,.2,1)` on all washes | 120 ms, `(.22,1,.36,1)` (`tokens.css:97-99`) | `--motion-hover:150ms; --ease-hover:cubic-bezier(.4,0,.2,1)`; use on every `background`/`color` transition |
| 6 | Sidebar rows 45 px, 13/17 title at 80%, 11/14 subline, radius 8, no rail | 46 px, 14 px, inset accent rail (`styles/sidebar.css:102-126`) | `sidebar.css`: sizes and opacity as Zeron; drop `box-shadow` rail; selected = `bg-active` wash; `mask-image` fade for long titles |
| 7 | Primary button = solid near-white/black | Teal in light, already near-white in dark (`tokens.css:18`) | Light `--accent` = `#232328` solid; keep purple as `--accent-tint` (caret, links, selection, inline code) |
| 8 ⚑ | Sentence-case 12 px/500 labels, no tracking | Mono uppercase 10.5 px, 0.07 em (`tokens.css:74`) | Labels in sans sentence case; keep mono only for counts, IDs, times |
| 9 | Frosted 12 px menus, 13 px rows 6×8, 140/100 ms in/out | Opaque 2 px menu, 28 px rows (`styles/ui-menu.css:1-35`) | `ui-menu.css`: radius 12, padding 4, row radius 7, blur 16; `@starting-style` fade + 2 px travel |
| 10 | User bubble: 8%/4% wash, radius 16, no border, 10×16, max 80% | Bordered box, 85% (`styles/transcript.css:58-66`) | `transcript.css .user-bubble`: drop border, radius 16, padding 10/16, max-width 80% |
| 11 | Streaming chunks fade in 120–400 ms | None | Wrap each appended chunk in a span with an opacity keyframe; no layout change |
| 12 | Tool group: one muted 12 px summary, shimmer while live, rail | Mono badges (`styles/tool.css:43-93`) | `tool.css`: sans 12/18 muted summary; `background-clip:text` sweep 3.4 s; rows stagger 65 ms |
| 13 | Column 736, composer column + 32 | 760 (`tokens.css:108`) | `--column-width: 736px` |
| 14 | Code block radius 10, 28 px header, 12.5/18 | 2 px, xs text | `markdown-code.css`: radius 10, header 28, `font-size:12.5px; line-height:18px` |
| 15 | Palette 560 wide, radius 16, scrim 35%, key-cap footer | 620, 2 px (`styles/palette.css:2-21`) | `palette.css`: width 560, radius 16, blur 16, backdrop black 35% |
| 16 | Scrollbar thumb text 30%, 3→5 px in menus | `#00000033` | `--scrollbar-thumb` = text at 30% |
| 17 | Sidebar 256 wide | 268 (`tokens.css:102`) | `--sidebar-width: 256px` |

Things a browser cannot copy are listed in the appendix (§D) with the nearest web equivalent.
