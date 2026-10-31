# Clean UI rules

Set on 2026-10-31. Every screen scores 9 or above from a real screenshot before it ships. References are in
`docs/design-refs`; `clean-layout-reference.png` leads, mixed with macOS. When unsure, follow Apple's principles.

- No coloured side stripes. `styles/no-side-stripe.test.ts` enforces it.
- Selection is a soft filled row. Status is a word, dot or icon, said once.
- One neutral surface. One neutral primary action per view. Teal is for focus, selection and status.
- Pills are for buttons and chips only. Fields, rows, notices and anything that can wrap use the field or card corner.
- Sans for all UI. Mono for code, commands, paths and branches.
- No native selects: use `ui/select-field.tsx`.
- Deck and chat cards share one spacing: `--deck-card-pad`, `--deck-card-gap`, `--deck-list-gap`.
- Rare details fold away. Actions stay reachable by hover, `...` or a touch hold.
- Personality is calm. One small mountain touch at most, in empty states and successes, never in errors.

## Hero art

Hero art matches the brand board: rendered stipple, real terrain, facets and horn arcs on near-black. A thin vector
line next to that board reads as unpolished. `tools/brand/ridge` renders the setup art; it ships as CSS masks, so the
theme sets its colour.
