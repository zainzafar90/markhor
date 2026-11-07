# Right Panel (Details) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan
> task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The Details panel reads like Claude's: Environment, Context, Changes with one next-step button, then the
existing sections, all as flat rows with hairlines.

**Architecture:** Web-only. Reuse the data hooks the panel already gets (`DetailsPanelProps`: workspace, status,
worktree, branch, base, diff, bar). New small row components; the ship block becomes a primary button chosen by a
pure function plus a `⋯` menu reusing the existing ship actions.

**Tech Stack:** React/TypeScript, existing CSS tokens, node:test.

**Spec:** `docs/superpowers/specs/2026-11-07-details-panel-design.md`

## Global Constraints

- ENGINEERING.md: files under 200 lines (any file), kebab-case domain names, no `any`, comments per the rules.
- No new dependencies. Code taken from T3 (MIT) gets a line in `THIRD_PARTY_NOTICES.md`; prefer writing our own.
- Copy exactly: "Environment", "Context", "Changes", "N% used", "Compact", "Commit", "Push", "Create PR", "PR #N",
  "Offline", "Reconnecting", "worktree".
- Every action reachable today stays reachable.
- Web checks: `pnpm --dir apps/web test`, `typecheck`, `lint`.
- Do not commit (the repo's git gate blocks subagent commits); list files per task.

## Review Focus

- Branch with no upstream, detached HEAD, no git at all (plain folder): Changes and Branch rows must not lie.
- PR state unknown while loading: no flicker between "Push" and "Create PR"; show the last known or nothing.
- Very long project paths and branch names: truncate, never wrap the row or push the action off.
- Context window unknown (agent didn't say) and used = 0.
- Phone sheet width (375 px): all rows fit, `⋯` menus open on screen.

---

### Task 1: Rows and section shell

**Files:** create `apps/web/src/details/details-row.tsx` (`DetailsRow({ icon, label, detail?, action? })`),
restyle `details-section.tsx`/`details-section.css`/`details-rows.css` to the spec's visual rules (hairlines, no
boxes), add a foldable title variant to `details-fold.tsx` if needed.

- [ ] Test: a render test or pure-model test that `DetailsRow` puts `detail` after the label and `action` last.
  Implement, run checks.

### Task 2: Environment section

**Files:** create `details/details-environment.tsx` and `details/environment-rows-model.ts` (+ test):
`shortParent(path: string, home: string | null): string` (`/Users/z/projects/fun/markhor` → `~/projects/fun`),
`machineState(status: EnvStatus): "Offline" | "Reconnecting" | null`. Move worktree actions into the Branch row's
`⋯` (reuse `details-worktree.tsx` pieces). Where the home folder comes from: find it in the environment/session
data; if not available, show the parent path without `~` and say so in the report.

- [ ] Tests for both pure functions, including a path not under home, a root path, Windows-style path ignored.

### Task 3: Context section

**Files:** `details/details-context.tsx`, reuse `context/context-meter-model.ts`; create
`details/context-format.ts` (`formatTokens(n: number): string` → `999`, `12.3k`, `98.7k`, `120k`, `1M`, `1.5M`)
+ test. Bar thresholds: accent < 80 %, amber ≥ 80 %, red ≥ 95 %. Fold state in localStorage (try/catch).

- [ ] Tests: `formatTokens` table above; percent rounding (0.4 % shows "<1% used", 0 shows "0% used").

### Task 4: Changes section with one next step

**Files:** `details/details-changes.tsx`, create `details/next-ship-step.ts` (+ test):
`nextShipStep(bar: GitBar): { kind: "commit" } | { kind: "push" } | { kind: "create_pr" } | { kind: "open_pr";
number: number } | null` derived from the existing `GitBar` fields; create `details/changes-more-menu.tsx`
holding all other ship actions that `ShipBar` offers today (read `git/ship-bar.tsx` and reuse its handlers).
Remove the separate "Commit and push" section from `details-panel.tsx`.

- [ ] Tests: dirty → commit; clean + ahead → push; clean + pushed + no PR → create_pr; open PR → open_pr; nothing
  to do → null; unknown PR state → same as last known (or null), never flips.

### Task 5: Restyle remaining sections and check

**Files:** `details-todos.tsx`, `details-agents.tsx`, `details-dev-server.tsx`, `details-panel.tsx`,
`details-fold.tsx` + CSS.

- [ ] Run all web checks. Screenshots in the mock (`pnpm --dir apps/web dev --port 5193 --strictPort`, `/?mock=1`,
  open a chat, open the panel) in dark and light, desktop width and 375 px, into
  `/private/tmp/claude-501/details-shots/`. Rate the panel honestly out of 10 against the Claude screenshot
  description in the spec; under 9, fix and re-shoot.
