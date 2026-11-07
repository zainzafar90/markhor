# Approvals, Modes and Plan Card Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan
> task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Approvals say what kind of thing is asked, can be remembered for the session, answer by keyboard and
shrink to one line once answered; the permission mode is always visible; Claude plans render as a plan card.

**Architecture:** One new decision (`allow_session`) and one new status (`allowed_session`) flow from the web card
through the HTTP route and server to each adapter, which maps it to its native "remember" answer only when the
request said it can. Web-side, the approval card is rebuilt from small components keyed on a tool kind from the
existing classifier; the composer bar gets a mode chip and plan button; `ExitPlanMode` tool blocks render as a
plan card that owns the pending approval's actions.

**Tech Stack:** Rust/Tokio + SQLite server and adapters, React/TypeScript/Vite web app, vitest, cargo test.

**Spec:** `docs/superpowers/specs/2026-11-07-approvals-and-modes-design.md` (read it first; T3 citations there).

## Global Constraints

- ENGINEERING.md rules: files and components under 200 lines, kebab-case domain names, `/* */` comments of 8
  words max only when deleting them lets someone break a rule, no `any`, no `unwrap()`/`expect()` outside tests.
- No new dependencies (web or Rust).
- No left accent lines, no tinted card backgrounds; amber only on the small status text/icon.
- Copy: "Waiting for you", "Allow", "Allow for session", "Deny", "Allowed", "Allowed for session", "Denied",
  "Expired", "Ask", "Accept edits", "Auto", "Full access", "Plan", "Implement", "Keep planning".
- Serde: new fields default so old journal rows and blocks still decode.
- Rust tests: `cargo test -p <crate>` only for touched crates, always with
  `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0` on the same command line.
  Never `cargo test --workspace`.
- Web checks: `pnpm --dir apps/web test`, `pnpm --dir apps/web typecheck` (or the scripts package.json names),
  `pnpm --dir apps/web lint` if present.
- Commits: one line, conventional prefix, no attribution lines. Body: "Built by Sonnet 5.5; Opus revision pending."

## Review Focus

- An approval resolved on another device while this card shows buttons: the card must collapse to the server
  status, not keep stale buttons (server status already wins in `approval-card-state.ts`; test the new status).
- `allow_session` sent for a request with `can_allow_session = false` (race, old client): recorded `allowed`.
- Number keys pressed while typing in the composer or a question's "Other" input must not answer approvals.
- Two approvals pending at once: keys answer the first pending one in transcript order only.
- Old blocks without `can_allow_session` / journals with only allow/deny still load (decode tests).

---

### Task 1: Contract

**Files:**
- Modify: `crates/contract/src/write.rs:110-120` (`Decision`), `crates/contract/src/event-status.rs:8-13`
  (`ApprovalStatus`), `crates/contract/src/adapter-event.rs:32-36` (`ApprovalRequested`),
  `crates/contract/src/block.rs:96-101` (`Block::Approval`), `crates/contract/src/turn-input.rs:32-35`
  (`ApprovalDecision`), plus the event that carries `run.approval_requested` in `crates/contract/src/event.rs`.
- Modify TS mirrors: `apps/web/src/contract/run/approval-contract.ts`, `apps/web/src/contract/run/block-contract.ts`.

**Interfaces (Produces):**
- Rust: `Decision::{Allow, AllowSession, Deny}` (snake_case `allow_session`).
- Rust: `ApprovalStatus::{Pending, Allowed, AllowedSession, Denied, Expired}`.
- Rust: `pub enum ApprovalAnswer { Allow, AllowSession, Deny }` in turn-input.rs;
  `ApprovalDecision { native_id: String, answer: ApprovalAnswer }` replaces `allow: bool`.
  Add `impl ApprovalAnswer { pub fn allows(self) -> bool }`.
- Rust: `can_allow_session: bool` with `#[serde(default)]` on `ApprovalRequested`, the requested event payload
  and `Block::Approval`.
- TS: `DECISIONS = ["allow", "allow_session", "deny"]`, `APPROVAL_STATUSES` and `RESOLVED_APPROVAL_STATUSES`
  gain `"allowed_session"`, `ApprovalRequested` and the approval block type gain `can_allow_session: boolean`
  (reader accepts the field missing as `false`), `decidedStatus("allow_session") === "allowed_session"`.

- [ ] Step 1: failing tests: Rust serde round-trip for `Decision::AllowSession` ("allow_session"), a JSON
  `Block::Approval` without `can_allow_session` decodes with `false`; TS test that `readApprovalRequested`
  accepts both shapes and `decidedStatus` maps all three decisions.
- [ ] Step 2: run them, see them fail. Step 3: implement. Step 4: run `cargo test -p markhor-contract` and the
  TS test, pass. `cargo check -p markhor-server` will now fail in adapters/server: expected, fixed in Tasks 2-3.
- [ ] Step 5: commit `feat(contract): allow-for-session approvals`.

### Task 2: Server

**Files:** `crates/server/src/approval/approval-request.rs`, `approval-decide.rs`, `approval-status.rs`, the
block writer for approvals and its SQLite schema/migration, `crates/server/src/rebuild/rebuild-event*.rs`,
`crates/server/src/push/push-notice.rs` (match arms), HTTP decision route.

**Interfaces:** Consumes Task 1. Produces: `fn effective_answer(decision: Decision, can_allow_session: bool) ->
ApprovalAnswer` (pure, in `approval-decide.rs` or a new `approval-answer.rs`) and stored
`can_allow_session` per approval.

- [ ] Step 1: failing tests: `effective_answer(AllowSession, false) == Allow`; `(AllowSession, true) ==
  AllowSession`; deciding `allow_session` on an approval stored with `can_allow_session = true` resolves with
  status `allowed_session` and the adapter receives `ApprovalAnswer::AllowSession`; a stored approval without
  the column value (migration default 0) resolves `allow_session` as `allowed`.
- [ ] Step 2-4: fail, implement (schema migration adds `can_allow_session INTEGER NOT NULL DEFAULT 0`), pass with
  `cargo test -p markhor-server approval` (low-disk env vars on the same line).
- [ ] Step 5: commit `feat(server): remember approvals for the session`.

### Task 3: Adapters

**Files:** `crates/adapter-claude/src/approval.rs` (+ where `ApprovalRequested` is built from the control
request), `crates/adapter-codex/src/approval-pending.rs` + its reply builder (`reply_for`),
`crates/adapter-acp/src/acp-prompt-permission.rs`, `crates/adapter-opencode/src/approval-drive.rs` +
`approval-api.rs`, `crates/adapter-pi/src/drive-dialog.rs`, cursor adapter decision site,
`crates/adapter-fake/src/fake-turn.rs`.

**Interfaces:** Consumes `ApprovalAnswer`, sets `can_allow_session` per the spec table.

- [ ] Step 1: failing tests per adapter:
  - Claude: request with `permission_suggestions: [..]` → `can_allow_session: true`; answer `AllowSession`
    writes an allow line whose response has `updatedPermissions` equal to those suggestions; no suggestions →
    `false`.
  - Codex: command and file-change approvals → `true`; `AllowSession` reply uses the session-scoped accept
    value. Confirm the exact wire value from our codex protocol code and from T3
    (`~/explore/t3code/apps/server/src/orchestration-v2/Adapters/` Codex adapter); flag in the report if they differ.
  - ACP: options containing `allow_always` → `true` and `AllowSession` selects that option id; none → `false`.
  - OpenCode: `true`; `AllowSession` replies `"always"` (check `approval-api.rs` body shape; T3 fixture
    `opencode2_permission`).
  - Pi, Cursor, fake: `false`; `AllowSession` behaves like `Allow`.
- [ ] Step 2-4: fail, implement, pass with `cargo test -p <adapter crate>` for each touched crate.
- [ ] Step 5: commit `feat(adapters): native allow-for-session answers`.

### Task 4: Approval card (web)

**Files:**
- Modify: `apps/web/src/approvals/approval-card.tsx`, `approval-card-state.ts`, `use-approval-decision.ts`.
- Create: `apps/web/src/approvals/approval-kind.ts` (pure: tool name → `{ kind, label, icon }` reusing
  `transcript/tool/tool-summary.ts` classification; export from there if needed rather than duplicating),
  `approval-actions.tsx` (buttons + kbd hints), `approval-answered-row.tsx` (collapsed one-line row),
  `use-approval-keys.ts` (1/2/3 handling), CSS next to existing approval styles.
- Test: `approval-kind.test.ts`, `approval-card-state.test.ts` (extend), `use-approval-keys.test.ts`.

**Interfaces:** `approvalKind(toolName: string): ApprovalKind` where
`type ApprovalKind = "command" | "file_change" | "file_read" | "web" | "plan" | "other"`;
`approvalKeyAction(key: string, target: EventTarget | null, offered: { session: boolean }): Decision | null`.

- [ ] Step 1: failing tests: `approvalKind("Bash") === "command"`, `("Edit"|"Write"|"apply_patch") ===
  "file_change"`, `("Read") === "file_read"`, `("WebFetch") === "web"`, `("ExitPlanMode") === "plan"`,
  unknown → `"other"`; `approvalKeyAction("1", body, {session:false}) === "allow"`, `"2"` with session false →
  `null`, `"2"` with true → `"allow_session"`, `"3"` → `"deny"`, any key with target an input/textarea/
  contenteditable → `null`; card state maps `allowed_session` to label "Allowed for session".
- [ ] Step 2-4: fail, implement, pass. Only the first pending approval in transcript order listens for keys.
  Resolved approvals render `ApprovalAnsweredRow` (kind icon, first summary line, muted outcome), click expands.
- [ ] Step 5: commit `feat(web): clearer approval card with session allow and keys`.

### Task 5: Mode chip and plan toggle (web)

**Files:** `apps/web/src/controls/composer-controls.tsx`, `agent-controls.ts`, `apps/web/src/composer/
composer-bar.tsx`, `composer-bar-desk.tsx`, `composer-more.tsx`, `composer-more-items.ts`, slash command list
(`apps/web/src/composer/slash/`), shortcut registry (`apps/web/src/shortcuts/`). Create
`apps/web/src/controls/mode-chip.tsx`, `plan-button.tsx` if `composer-controls.tsx` would pass 200 lines.

**Interfaces:** `modeIcon(mode: PermissionMode): IconName` in `agent-controls.ts`.

- [ ] Step 1: failing tests: `composer-more-items` no longer returns "Permissions:" or "Plan mode" items;
  `modeIcon` maps ask→lock, auto_accept_edits→pen, auto→sparkles, full_access→shield-off; `/plan` slash command
  toggles plan (test at the command-model level).
- [ ] Step 2-4: fail, implement, pass. Chip always shows on desktop (icon + short label), icon-only under the
  existing phone breakpoint. `⌘⇧A` opens the mode menu. Use existing icons in `apps/web/src/art/icon.tsx`;
  add SVG paths there only if one is missing (match stroke width of neighbours).
- [ ] Step 5: commit `feat(web): permission mode chip and plan button in the composer`.

### Task 6: Plan card (web)

**Files:** Create `apps/web/src/plans/plan-card.tsx`, `plan-card-model.ts` (+ test), CSS. Modify
`apps/web/src/transcript/store/block-row.tsx` (tool named `ExitPlanMode` → plan card),
`apps/web/src/transcript/tool/tool-groups.ts` (plan tool never folds into a group), approval rendering so an
`ExitPlanMode` approval renders nothing standalone and the plan card shows its actions.

**Interfaces:** `readPlan(inputPreview: string): { markdown: string } | null` (null when JSON is cut or has no
`plan` string; then fall back to the ordinary tool row); `planPreview(markdown: string): { text: string;
clipped: boolean }` (clipped when over 20 lines or 900 chars; preview = first 10 lines).

- [ ] Step 1: failing tests for `readPlan` (valid, truncated JSON → null, missing plan → null) and
  `planPreview` (19 lines not clipped, 21 lines clipped to 10, 1000 chars on one line clipped).
- [ ] Step 2-4: fail, implement, pass. Pending ExitPlanMode approval: "Keep planning" (deny) and "Implement"
  (allow, primary), keys `1`/`3`. On Implement also set the chat's plan setting off via `useChatSetting` unless
  the Claude adapter already flips it (read `drive-fence.rs` and report which). No pending approval:
  "Implement" sets plan off and sends "Implement the plan."
- [ ] Step 5: commit `feat(web): plan card for Claude plans`.

### Task 7: Mobile decode and checks

- [ ] Grep `apps/ios`, `apps/android`, `crates/mobile-core` for approval status/decision decoding; make
  `allowed_session` decode (shown as "Allowed") and unknown fields ignored. Swift/Kotlin build is not run by
  this task: report what was changed and what was not compiled.
- [ ] Run all web checks and the per-crate cargo tests for every crate touched; `cargo clippy -p` for those
  crates. Commit `fix(mobile): decode session-allowed approvals` if anything changed.

## Debt to log (in `docs/debt.md`, at the end)

- Typed feedback that declines and redirects (T3 `ChatComposer.tsx:3525-3528`).
- Codex proposed-plan cards.
- "Built by Sonnet 5.5, Opus revision pending" row: add this feature.
