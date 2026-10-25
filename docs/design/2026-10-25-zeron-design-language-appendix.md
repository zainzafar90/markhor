# Zeron design language: appendix

Companion to [the main spec](2026-10-25-zeron-design-language.md). Same short paths: `ui/` = `crates/ui/src/`,
`theme/` = `crates/theme/src/`, `veil/` = `crates/veil/src/lib.rs`, `proto/` = `crates/proto/src/`.

## A. Component anatomy

### Sidebar

| Part | What Zeron does | Source |
|---|---|---|
| Column | Same window glass plus a 5% wash, 1 px right hairline; scroll edges fade over 24 px | `ui/shell.rs:8350-8368`, `1122` |
| Chat row | Line 1: "project @ device" 11/14 muted 50%, status word or time on the right. Line 2: 13 px harness icon at 80%, title 13/17. Radius 8, padding 6 × 8, gap 2 | `ui/shell.rs:9209-9293` |
| Row states | Rest: text 80% (archived 55%, faded to 40% opacity). Hover: 150 ms fade to full text and hover wash. Selected: wash only, no ring, no rail. Hover never dims a selected row | `ui/shell.rs:9009-9055`, `8695-8699` |
| Long titles | Fade out over the last 20 px, no ellipsis | `ui/shell.rs:1060-1080` |
| Status | 6 px dot or 11 px glyph in the status colour; hovering the row swaps the time for an Archive control in the same fixed slot (30 px wide, 14 px tall) | `ui/shell.rs:8765-8781`, `9294-9350` |
| Jump legend | Holding ⌘ shows "⌘1…⌘9" in the time slot (42 px wide) | `ui/shell.rs:1049-1052`, `9302-9305` |
| Section header | 28 px, 12 px medium muted 50% sentence case; collapsed shows a mono 10 px count badge (16 px tall, radius 4, 6% ink) | `ui/shell/spaces.rs:2245-2298` |
| Groups | Organize by device, by project, or one list; sort by updated or created; toggles for branch, PR, harness, project icon and label | `ui/shell/spaces.rs:2165-2181` |
| Space (project) switcher | A 29 px trigger above the list: icon + 13 px medium name, radius 8, hover wash fade; an offline warning glyph instead of the word; opens a dropdown under it | `ui/shell/spaces.rs:4636-4767` |
| Machine | No separate switcher: device shows as "@ device" on each row and as a group header when grouped by device | `ui/shell.rs:9209-9228`, `ui/shell/spaces.rs:2168-2170` |
| Hover card | After 550 ms on a row a 284 px card shows beside it (10 px gap, 12 px padding); the next row within 400 ms skips the wait | `ui/shell/session_hover_card.rs:16-22` |
| Footer | Account and settings buttons, 28 px, 16 px avatar, 4 px apart | `ui/shell.rs:1055-1086` |

### Composer

| Part | What Zeron does | Source |
|---|---|---|
| Pill | Radius 26, 1 px slate hairline (`hsla(210,18%,78%,.09)` dark, `(210,18%,32%,.10)` light), frosted tint with 16 px blur; shadow only when not frosted | `ui/composer.rs:74`, `11427-11446`, `ui/theme.rs:1033-1045`, `10176` |
| Size | Compact one-line 49 px; grows to expanded on a newline or when text outgrows the line (32 px hysteresis); expanded text box 76–260 px, padding 16 top / 4 bottom | `ui/composer.rs:58-81`, `118-155` |
| Actions row | 42 px: picker group, 2 px gap, paperclip, 8 px gap, Send; insets 8 compact / 12 expanded | `ui/composer.rs:66-70`, `402-427` |
| Send | 28 px circle in the text colour, 14 px up-arrow in the page colour; hover 85%, blocked 35%; while running it is a stop: 11 px square, radius 3 | `ui/composer.rs:10688-10762` |
| Model + effort chip | One ghost button: 32 px tall, radius 8, padding ~10, 12 px medium; brand icon 16 px, model name, effort in a muted second tone; max 248 px; width glides as content changes; wash only on hover or open | `ui/pickers.rs:3783-3985` |
| Model / effort card | 256 wide; 48 px header; effort as a slider: 28 px rail, 44 × 32 pill thumb; 32 px model rows, about 7 visible; option rows 28 px | `ui/pickers/compact.rs:4-66` |
| Attachments | 56 px thumbnails, 8 px gap, 12 px above, 16 px sides, inside the pill above the text | `ui/composer.rs:294-316` |
| Footer under pill | 24 px row: checkout / branch chips, radius 6 | `ui/composer.rs:92-95`, `ui/pickers.rs:37-49` |
| Queue | A narrower tray (16 px inset each side) tucked 18 px behind the pill | `ui/composer.rs:85-89` |

### Transcript

| Part | What Zeron does | Source |
|---|---|---|
| Agent text | No bubble, no avatar; markdown at 14/22 straight on the page | `ui/markdown/render.rs:31-34` |
| User message | Right-aligned bubble, max 80% of column, 8%/4% wash, radius 16, padding 10 × 16; over 5 lines it clips with an expand link | `ui/transcript.rs:7466-7482`, `170-179` |
| User attachments | 112 × 80 thumbnails above the bubble | `ui/transcript.rs:183-184` |
| Tool group | One 26 px header: 14 px chevron (rotates −90° → 0) + "Ran 3 commands · edited 2 files" in 12/18 muted; a thin trunk at x 12.5 with 6 px elbows leads to 16 px icons; rows 32 px; failures tint only the failing chip | `ui/transcript.rs:103-115`, `2075`, `8383-8430` |
| Tool detail | Output lines 18 px, 24 lines max then a "+N lines" row; detail split by a 6% hairline; subagent cards radius 9, 7% hairline, 3% fill | `ui/transcript.rs:806-821`, `8553-8565` |
| Live work | Summary shimmers (muted → text band, 3.4 s); finished groups read "Worked for 2m 4s" | `ui/transcript.rs:117-122`, `2128-2180`, `2401-2420` |
| Thinking | Not its own block: a "Thought process" chip inside the same tool accordion; while live it keeps the newest lines | `ui/transcript.rs:707-730`, `1538-1560` |
| Working line | Rotating word every 7 s (Thinking, Brewing, Tinkering…) | `ui/transcript.rs:2333-2361` |
| Code block | Radius 10, 3.5% ink fill, theme border; 28 px header with 2% ink and a bottom hairline, 11 px language, 22 px copy button ("Copied" on success); body 12 × 10 padding | `ui/markdown/render.rs:2490-2600` |
| Inline code | Accent text on accent wash, radius 4.5, 2 px side pad | `ui/markdown/render.rs:1190-1198` |
| Quote / list / table | Quote: 2 px accent rail at 60%, 5% accent fill, muted text. List: 4 px gap, accent numbers, real 5 px disc. Table: hairlines only, 12 px cell padding, bold header | `ui/markdown/render.rs:616-650`, `46-69` |
| Diffs | 21 px lines, 12 px mono, 36 px number gutter, 28 px marker (`+` `−` `·`), 3 px bar at 55%, 5.5% row wash, 28 px hunk header, sticky file header blurred 16 px | `ui/changes.rs:66-111`, `4542-4568` |
| Scroll to bottom | 30 px pill, radius full, 13 px label + arrow, frosted, 36 px above the composer; shows past 320 px from the end | `ui/shell.rs:11832-11917`, `ui/transcript.rs:63-77` |

### Popovers, palette, dialogs, settings

| Part | What Zeron does | Source |
|---|---|---|
| Popover card | Radius 12, theme border, 4 px inset, 2 px gap, 13 px text, frosted; opens 6 px from the trigger, kept 8 px inside the window | `ui/popover.rs:307-340`, `546-561` |
| Menu row | Padding 6 × 8, gap 10, radius 7; rest text 90%; hover and keyboard cursor share one wash | `ui/popover.rs:910-962` |
| Menu extras | Heading 10 px uppercase; separator full-bleed 7% hairline; key hint muted 50%; section block with top hairline | `ui/popover.rs:964-1005`, `1147-1160`, `1260-1271` |
| Searchable picker | 40 px search row with 14 px magnifier and full-bleed hairline; 32 px rows; selected = wash + 1 px inset ring | `ui/popover.rs:1163-1230`, `ui/theme.rs:1842-1854` |
| Menu scrollbar | 3 px thumb, 5 px on hover, lingers 1.4 s then fades 260 ms | `ui/popover.rs:1469-1481` |
| Command palette (⌘K) | 560 wide, radius 16, frosted, black 35% scrim; 44 px search header with 14 px input; 11 px section titles; footer of key caps (22 px, radius 5) and 10 px verbs; tabs on ⌘1–4; top edge fixed so typing never moves the card | `ui/shell/command_palette.rs:1310-1500`, `ui/shell.rs:525-537`, `ui/popover.rs:1054-1073` |
| Dialog | 360 wide, padding 20, radius 16, 10% hairline; field radius 8, 4% ink; buttons padding 6 × 12, radius 8 | `ui/popover.rs:1277-1360` |
| Settings | Takes the whole window: section list where the sidebar was. Page 760 max, 40 px sides; sentence-case 13 px section labels; cards radius 12 with a 4.5% fill and no outline; rows ≥ 60 px with 60% dividers inset 16; pill badges 10.5 px; switch 44.8 × 28.8 | `ui/shell.rs:8370-8380`, `ui/settings/widgets.rs:303-640` |
| Skeletons | 28 px bars, radius 6, 4% ink, pulsing 2.4 s, staggered | `ui/popover.rs:1377-1400` |

## B. Motion, the rest of the list

| What | Duration | Easing | Source |
|---|---|---|---|
| Quick fade | 150 ms | `ease` | `ui/motion.rs:442` |
| New-chat canvas settles 10 px down into place | 500 ms | expo out | `ui/motion.rs:597-605` |
| Panel column resize (up to 240 ms when wide) | 180 ms | `ease` | `ui/motion.rs:457-459` |
| Resize past a limit: 5 px nudge and back | 220 ms | smoothstep | `ui/motion.rs:501-503`, `562-577` |
| Chevron rotate | 200 ms | `ease` | `ui/motion.rs:471` |
| Pill-nav indicator slide | 260 ms | `cubic-bezier(0.2,0,0,1)` | `ui/motion.rs:485-488` |
| Sidebar glyph open ↔ closed | 280 ms | quint out | `ui/motion.rs:484` |
| Terminal tab drag reorder | 150 ms | `ease-out` | `ui/motion.rs:461` |
| Tool connector line draws | 480 ms | quint out | `ui/transcript.rs:127-130` |
| Changing labels roll (old glyphs rise and shrink, new rise in, 2° tilt, 0.1 em blur, staggered) | 550 ms | quint out | `ui/roll_text.rs:1-42` |
| Freshly sent prompt glides to rest 48 px under the top | ~230 ms | 85% kept per frame | `ui/transcript.rs:224-237` |
| Loader cells pulse (opacity 0.08 → 1, scale 0.9 → 1) | 2.4 s | `ease` | `ui/motion.rs:490`, `proto/motion.rs:24-28` |
| Matrix spinner wave | 750 ms | `ease` | `ui/motion.rs:492` |
| Wallpaper crossfade | 180 ms | `cubic-bezier(1/3,1,2/3,1)` | `ui/motion.rs:444-445` |
| Boot splash out: hold 150 ms, fade + 6 px lift | 500 ms | `ease` | `ui/motion.rs:454`, `683-690` |
| Caret blink (solid while typing) | 500 ms on / off | step | `ui/composer.rs:163-170` |
| Text-selection edge scroll | 24 ms ticks, ≤ 24 px | quadratic ramp | `ui/transcript.rs:86-88` |
| Hover delays: submenu grace / mention tooltip / slider tooltip | 300 / 420 / 500 ms | — | `ui/popover/hover_intent.rs:144`, `ui/composer.rs:890`, `ui/pickers/compact.rs:209` |

Loaders tick at 30 fps on a shared clock, not every frame, to save CPU (`ui/motion.rs:48-63`).
Exits are always shorter than entrances (`ui/motion.rs:448-450`).

## C. Why it feels fast

- Layout commits at once; animation is paint only (opacity, offset), so nothing reflows mid-motion
  (`ui/markdown/render.rs:3-9`, `ui/motion.rs:27-28`).
- Heights are computed, not measured (rows, tool folds, code lines), so folds and lists never jump
  (`ui/transcript.rs:89-91`, `ui/shell.rs:1008-1027`).
- Optimistic sends, optimistic sidebar writes with rollback, and a 12-transcript cache
  (`ui/composer.rs:3`, `ui/state.rs:1835`, `3977-4019`, `ui/state.rs:43-45`).
- Fixed-width slots for times, badges and hover controls, so nothing shifts on hover (`ui/shell.rs:9306-9350`).
- The status strip under the transcript is always reserved (24 px), so the composer never moves
  (`ui/theme.rs:823-825`).

## D. What a browser cannot match, and the nearest thing

| Zeron | Why not on the web | Nearest web equivalent |
|---|---|---|
| Window glass over the desktop (80% tint, `ui/theme.rs:795-813`) | Pages cannot see the desktop | Opaque shell colour; keep blur for in-page floating surfaces (`backdrop-filter: blur(16px)`) |
| Per-glyph edge fades (`ui/edge_fade.rs:1-6`) | — | `mask-image: linear-gradient(...)` on the scroller and on long titles |
| Trackpad rubber band (`ui/overscroll.rs:1-30`) | Browser owns it | Native overscroll on macOS Safari / Chrome; do nothing |
| Haptics on effort steps (`ui/pickers.rs:9714`) | No haptics API on desktop web | None; a crisp thumb snap |
| Shimmer drawn through moving clips (`ui/transcript.rs:2134-2180`) | — | `background: linear-gradient; background-clip: text` animated |
| Rolling labels (`ui/roll_text.rs`) | — | Per-character spans with transform + filter blur, or skip |
| Hover fades driven per element (`ui/motion.rs:720-760`) | — | Plain CSS `transition: background-color, color` |
| Scale on menu/dialog open was dropped (GPUI has no div scale, `ui/motion.rs:28-30`) | Web can scale | Optional `scale(.96 → 1)`; Zeron itself ships without it |
| User-set UI size 12–20 px (`ui/typography.rs:87-118`) | — | Set `html { font-size }` and use `rem` |

## E. Not found in code

- No pressed/active styles beyond one `opacity(0.8)` (`ui/shell/spaces.rs:8690`); presses are not designed.
- No letter-spacing anywhere (GPUI lacks it); dialog `tracking-tight` from the original is not reproduced.
- No general focus-ring system: focus-visible is set per control (accent border or accent wash), e.g.
  `ui/composer.rs:7346`, `ui/todo_panel.rs:421`.
- No line heights for plain UI labels outside the explicit ones listed; GPUI's default applies.
- No standalone machine switcher (see Sidebar → Machine).
- No light-mode shadow recipe for selected chips: tried and rejected (`ui/theme.rs:1822-1829`).
