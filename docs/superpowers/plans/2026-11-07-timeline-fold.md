# Timeline Fold and Tool Rows Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan
> task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Finished turns collapse to "Worked for X" + the answer; tool rows say what they did with a kind icon and a
clear target, computed once on the server.

**Architecture:** A pure `tool_facts` in the contract crate, stored on tool blocks; the web transcript row builder
gains a turn-fold layer above the existing group layer; tool rows render from facts.

**Tech Stack:** Rust contract/server/mobile-core, React/TS web, node:test, cargo test.

**Spec:** `docs/superpowers/specs/2026-11-07-timeline-fold-design.md`

## Global Constraints

- ENGINEERING.md: files under 200 lines (any file), no `any`, no unwrap/expect outside tests, comments per rules.
- No new dependencies. Serde defaults on every new field. Schema bump with a migration that defaults old rows.
- Rust: `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0` on every cargo line, `-p` only
  for touched crates, never `--workspace`.
- Copy: "Worked for 2m 3s", "Ran", "Read", "Edited", "Wrote", "Searched", "Fetched", "Called", "Started agent",
  "Open diff", "Show work after a turn", "Folded", "Open".
- Do not commit (subagent commits are blocked by a hook); list files per task.

## Review Focus

- A turn with a pending approval or question when it ends (expired): stays unfolded, the card stays visible.
- Find hit inside a folded turn: the fold opens and scrolls to the hit.
- Very old journals without facts: rows fall back to today's labels, never blank.
- Streaming: the running turn never folds mid-run; when it ends, the fold must not jump the scroll position of a
  user reading above (keep the anchor).
- A turn whose final block is a tool (no final assistant text): fold all work and show "Worked for X" only; the
  changes row still shows.

---

### Task 1: `tool_facts` in the contract

**Files:** create `crates/contract/src/tool-facts.rs` (+ `tool-facts-tests.rs` via `#[path]`), export in `lib.rs`.

**Interfaces:** `pub fn tool_facts(name: &str, input: &str) -> ToolFacts`; `ToolFacts`/`ToolKind` as in the spec,
serde snake_case, `Default` = `{ kind: Other, target: None, added: None, removed: None }`.

- [ ] Tests, one per harness tool you find in the adapters (name the source file:line in a comment-free test name):
  Claude Bash/Read/Edit/MultiEdit/Write/Grep/Glob/WebFetch/WebSearch/Task/TodoWrite/ExitPlanMode/`mcp__s__t`;
  Codex command execution, apply_patch, file change, web search, MCP; OpenCode, ACP, Pi, Cursor names as found.
  Edit counts: `old_string` 3 lines → removed 3, `new_string` 5 lines → added 5. Command target cut to first line
  and 200 chars. Invalid JSON → kind from name only, target None.

### Task 2: Store and send facts

**Files:** `crates/server/src/run/run-tools.rs`, block writer/select + schema migration (follow the pattern
of the latest migration), `crates/contract/src/block.rs` (`Block::Tool` gains `facts: ToolFacts` with
`#[serde(default)]`), the `run.tool_call` event/facts type, rebuild path, `crates/mobile-core` decode (ignore or
default), TS mirrors in `apps/web/src/contract/run/block-contract.ts` and `tool-event-contract.ts` (reader accepts
missing as default).

- [ ] Tests: recorded tool block carries facts computed from the full (uncut) input; a 10 KB Write input still
  gets its path; old block JSON without `facts` decodes to default; rebuild recomputes. Run touched crates' tests.

### Task 3: Work rows (web)

**Files:** `apps/web/src/transcript/tool/tool-block.tsx` and split pieces: create `tool-row-label.ts`
(`toolRowLabel(facts: ToolFacts, name: string): { verb: string; target: string | null; counts: string | null }`,
pure, + test), `tool-kind-icon.tsx` (reuse `art/kind-icons.tsx` from the approvals work; add read/search/web/mcp/
agent/todo icons there), `tool-detail-command.tsx`, `tool-detail-edit.tsx` (Open diff → existing diff pane open at
path; find how `turn-diff-link.tsx` opens a file), `tool-detail-mcp.tsx`. `tool-summary.ts` uses facts kinds when
present, its regex only as fallback.

- [ ] Tests for `toolRowLabel` across kinds and the fallback; summary wording ("Ran 3 commands · edited 2 files").

### Task 4: Turn fold (web)

**Files:** `apps/web/src/transcript/view/transcript-rows.ts` (+ a new `turn-fold.ts` pure module:
`foldTurns(slots, runs, open: Set<string>): Slot[]` that replaces a finished turn's work with one `turn_fold` slot),
`transcript-row-body.tsx` (render `turn_fold` as the "Worked for" row), `use-open-groups.ts` (or a sibling hook)
for per-turn open state, find bar integration (`apps/web/src/find/`), the run_status row (the existing "Worked for"
line merges into the fold row, not duplicated), Settings → Chat toggle (find the chat settings section and the
local setting pattern, e.g. `timeline/timeline-setting.ts`).

- [ ] Tests for `foldTurns`: completed turn folds all but final assistant text and changes; running, failed,
  interrupted turns don't fold; pending approval/question keeps the turn open; plan card stays outside the fold;
  a turn ending in a tool shows only the fold row and changes; setting Open → nothing folds.
- [ ] Measure: a mock turn with 200 tool blocks (add a mock script if needed): fold/unfold and scroll, no
  long-animation-frame over 50 ms; report numbers.

### Task 5: Check

- [ ] All web checks; touched crates' cargo tests and clippy `-D warnings`. Screenshots (dark, desktop and 375 px):
  a folded finished turn, the same opened, a running turn with a live row, a failed command row expanded, an edit
  row expanded with Open diff, into `/private/tmp/claude-501/timeline-shots/`. Rate out of 10; under 9, fix and
  re-shoot.
