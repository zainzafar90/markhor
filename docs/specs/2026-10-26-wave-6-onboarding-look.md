# Wave 6: Onboarding (2 of 2): look and feel

2026-10-26. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @17d6416.
Part 1, [the flow](2026-10-26-wave-6-onboarding.md), holds the steps and their state.

## Goal
Zain loved Zeron's onboarding. Take its feel: one quiet column, a frame that never jumps, content that fades up
gently, choices that apply the moment you click, and a closing summary. Not its design language (Markhor keeps its own
themes and type), and not its gaps (no keyboard, unexplained disabled buttons).

## Behaviours

B1 (Must). Layout, desktop:
- One centred column, 560 px wide with 40 px side padding.
- Steps 1 to 4 share one fixed-height frame: header on top, footer at the bottom, body between. Height is the
  viewport minus 64 px, clamped to 420 to 640 px. Back and Continue never move between steps; the body scrolls inside.
- Welcome and Done have no header or footer and are centred in the viewport.
Source: Zeron "One frame shared by the numbered steps … so Back and Continue never move" (`comet/crates/ui/src/onboarding.rs:438-441`);
sizes (`onboarding.rs:112-116`).

B2 (Must). Layout, phone: full width with 20 px padding; the footer sticks to the bottom above the safe area; the body
scrolls; no fixed frame height.

B3 (Must). Progress: thin segments, 20 × 3 px, 4 px apart, done and current in the accent and the rest faint, then
"2 of 4" in small muted text. Welcome and Done show none.
Source: Zeron (`onboarding.rs:701-732`).

B4 (Must). Motion:
| What | Motion | Source |
|---|---|---|
| Step change | Only the body animates: opacity 0 → 1 while rising 4 px, 500 ms, `cubic-bezier(0.16, 1, 0.3, 1)` | `comet/crates/ui/src/motion.rs:366,440,583-591`; keyed per step `onboarding.rs:772` |
| Header and footer | Fade in once on entering setup, then stay still across steps | `onboarding.rs:487-513` |
| Choice cards (theme, mode) | Border and label blend to the accent over 150 ms ease-out; snap on first paint | `comet/crates/ui/src/settings/widgets.rs:408-434` |
| Agent row expand | 140 ms fade with a 2 px drop | `motion.rs:447,614-616`; `settings/harnesses.rs:454-458` |
| Buttons | Hover 150 ms colour blend; primary dims to 90% | `motion.rs:481`; `onboarding.rs:610-630` |
| Rescan | Old rows dim, never blank; rows don't shift when a status changes | `harnesses.rs:248-250,1085-1101` |
With reduced motion, everything snaps to its end state and nothing moves.
Source: Zeron honours reduced motion everywhere (`motion.rs:17-21`).

B5 (Must). Keyboard, which Zeron lacks:
- Enter runs the primary button (Get started, Continue, Start a chat), unless focus is in a text field or a button.
- Esc goes Back (not on Welcome or Done). Esc inside the sign-in terminal goes to the terminal.
- Tab moves through every control in order; every card and row is a real button or checkbox with a visible focus
  ring.
- On step change, focus moves to the step heading, and a polite live region reads "Step 2 of 4, Machines".
Source: Zeron's buttons are plain clickable divs with no tab stop and no Enter or Esc
(`onboarding.rs:610-660`; `comet/crates/ui/src/popover.rs:1327-1359`). T3 autofocuses primaries and blocks
Escape entirely (`t3code/apps/web/src/components/onboarding/WelcomeWizard.tsx:221-225,322-330`).

B6 (Must). Every disabled or unusual button state has a one-line reason under it, in the step's muted text. No
button is ever greyed without words.
Source: Zeron greys Continue to 0.35 with no reason (`onboarding.rs:642-652`).

B7 (Must). Copy. Plain, short, one ellipsis character (…) everywhere:
| Step | Title | Line | Buttons |
|---|---|---|---|
| Welcome | Welcome to Markhor | Your coding agents, on your computers, from any screen. | Get started |
| Look | Make it yours | Pick a look. Change it any time in Settings. | Back · Continue |
| Machines | Your machines | Markhor runs on each computer you add. Chats run where their folder is. | Back · Skip · Continue |
| Agents | Your agents | Found Claude Code and Codex on VPS. Sign in to any you want to use. / Looking for agents on VPS… | Back · Skip · Continue |
| Project | Your first project | A project is a folder on one of your machines. | Back · Skip · Add a folder / Import N projects |
| Done | You're all set | Pick a project and start a chat. / Add a project to start your first chat. | Start a chat / Add a project · I'll do this later |
Agent row lines: "Ready", "Signed out · Sign in", "Too old (2.0.1, needs 2.1) · Update", "Not installed · copy
`<command>`", "Still checking…".
Source: Zeron titles "Welcome to Zeron", "Make it yours", "Install an agent", "You're all set" and its lines
(`onboarding.rs:804,881,1046,1121-1146,1269`). T3 mixes "..." and "…" ("Checking...", "Pairing...").

B8 (Must). Look applies on click: the whole flow repaints in the picked theme at once, and the choice is saved
before Continue.
Source: Zeron applies and saves the mode and accent immediately (`comet/crates/ui/src/appearance.rs:144-191`).

B9 (Should). The Done summary card is 400 px wide, one row per area with a quiet label on the left; the check mark
sits in a 48 px accent-washed circle above the title.
Source: Zeron Done (`onboarding.rs:1196-1321`).

B10 (Later). A per-step illustration; a subtle background behind the column (Zeron paints the wallpaper around it,
`onboarding.rs:363-424`).

## Markhor today
- The auth gate is a small centred card with a heading, a line and one field (`apps/web/src/auth/token-screen.tsx:18-46`).
  Onboarding should look like its continuation.
- 12 built-in themes plus VS Code theme import (`apps/web/src/theme/theme-builtins.ts`, `theme-import-dialog.tsx`;
  [feature gaps](../research/2026-10-25-feature-gaps-zeron-t3.md) "Look").
- Markhor has no motion tokens yet; this spec's two curves (500 ms expo-out, 150 ms ease-out) become the first.

## Edge cases
- Small laptop windows (under 520 px tall): the frame clamps to 420 px and the body scrolls; the footer stays visible.
- Very long machine or agent lists: the body scrolls; the header and footer don't.
- Right-to-left text is out of scope for now; layout uses logical start and end so it can follow.
- Theme picked with poor contrast: the existing contrast check (`apps/web/src/theme/theme-contrast.ts`) applies.
- Phone landscape: same as phone; the footer never covers the focused field.

## Performance budget (S57, look part)
| What | Target | How measured |
| --- | --- | --- |
| Auth gate to Welcome painted | p95 ≤ 300 ms | S57, Playwright, cold cache |
| Step change | no task over 50 ms; 60 fps on the phone profile | S57 trace |
| Onboarding chunk | ≤ 40 KiB gzip, lazy, never loaded after done | bundle report |

## Their bugs to avoid
- Zeron: no keyboard path at all (`onboarding.rs:610-660`). Lesson: B5.
- Zeron: greyed Continue with no reason (`onboarding.rs:642-652`). Lesson: B6.
- T3: Escape swallowed (`WelcomeWizard.tsx:221-225`); mixed ellipses. Lesson: B5, B7.

## Left out on purpose
Zeron's wallpaper picker and background effects (`onboarding.rs:916-1032`), its accent preset row (Markhor themes
carry their accent), and T3's modal dialog shell.

## Hard constraints
- Use Markhor's theme tokens, not Zeron's colours or type. Motion respects `prefers-reduced-motion`.
- Semantic controls only (ENGINEERING.md: keyboard, focus and labels are not optional).
- Components under 200 lines, named `onboarding-*`.

## Acceptance checklist
- [ ] Back and Continue sit at the same pixel on steps 1 to 4 at 800 px and 1,000 px tall (B1).
- [ ] Body fade-up is 500 ms expo-out; reduced motion snaps (B4).
- [ ] The whole flow can be finished with the keyboard only; focus lands on each heading (B5).
- [ ] No disabled button without a reason line (B6). Copy matches B7 and uses "…" only.
- [ ] S57 passes.

## Not verified
- How Zeron's flow feels at 60 fps on a real phone; Zeron's phone apps were not read for onboarding.
- Whether the 500 ms fade feels slow on repeated Back and Continue; consider 300 ms after a user test.
