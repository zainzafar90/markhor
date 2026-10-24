# Durable handoff and agent execution protocol

## Why repository-first

The dot may have useful memory and connected context, but the project must not depend on it reproducing a long conversation. OpenAI documents that a dot starts with ChatGPT memory and can create tasks in an existing Codex cloud environment [S01]. That is useful capability, not a guarantee that every constraint from this conversation is automatically available in every coding task.

Use the repository as canonical desired state and verified progress. Chat is for discussion. Issues/PRs are execution history. The source ledger records external assumptions. The evidence folder proves tests. Agent memory is supplementary.

## Bootstrap

The development handoff selected **Zenro**, `https://github.com/zainzafar90/zenro.git`, in `/Users/zainzafar/projects/fun/zenro`. The package remains under `agent-workspace-plan/`; root `AGENTS.md` and `CLAUDE.md` discover it. Original import: `004c10f`. Preserve the files rather than replacing them with a shortened summary. Current execution/authorization state is in `state/STATUS.md`.

Give Yellow repository/environment access through the supported account controls. For Codex cloud tasks, create the coding environment first; dot task creation uses an existing environment [S01]. Do not assume this chat has performed that setup.

Send `HANDOFF_TO_YELLOW.md`. Ask for a readback before code: constraints, excluded scope, current repository revision, proposed stack, unresolved gates and first task. Check for the critical omissions: Pi excluded; native harnesses preserved; mobile and long chats foundational; no exact-once side-effect promise; no duplicate session owner; no silent subscription-to-API change.

## Task loop

Read current status and ticket dependencies. Claim one bounded task on the current phase branch. Stack `phase/m1` from the reviewed M0 checkpoint and later phases likewise; do not create a new feature branch per ticket. Record the exact reviewed base before starting the next phase. Existing historical branches/commits are preserved. Note contract revision and relevant design/test IDs. Implement and execute tests. Have an independent reviewer inspect critical changes. Update state and evidence in the same PR. Integrate only after gate review. Then select the next ready task.

One active implementation owner per ticket/file area prevents competing agents from interpreting different versions of the plan. A reviewer may inspect in parallel but must not silently modify the implementation worktree.

## Checkpoint after every task

`state/STATUS.md` records current milestone/ticket, branch and commit when available, actual delivered behavior, tests actually run, failures, blocking questions, outstanding review, authorized usage/environment and the next exact command/task. `state/DEBT.md` stores conscious deferrals with requirement impact and owner. `state/LEARNINGS.md` stores short repeatable lessons. ADR changes explain why the plan changed.

A failed experiment is useful evidence. Keep its conclusion and source, not every transient thought. Never overwrite a failure with “done” because a later agent could not reproduce the same environment.

## Context budgets

Keep `AGENTS.md` short and operational. Codex supports repository instructions through that file and has a documented instruction-loading size limit [S02]. The project documents must therefore be read explicitly by task; they are not assumed to enter model context automatically.

A new agent should need the start brief, current status, decision register and selected task packet—not the entire original chat and not every design file on every run. Relevant detailed specifications remain available on demand.

## Source-of-truth conflicts

Current user direction may change a constraint; record it as a dated decision. Code/test evidence may reveal an assumption false; open a discrepancy and propose a correction. An agent's memory cannot silently supersede a written decision. An old task brief cannot override a newer approved contract revision.

## Authority boundaries

Yellow can coordinate work and prepare code/review in an authorized environment. This pack is not authorization to buy infrastructure, expose services, extract credentials, make destructive changes, publish source or deploy over a running daily-driver system. Obtain approval for those steps.

Historical package preparation created planning files only. The 2026-10-23 development delegation subsequently authorized local baseline/M0-01 work; see status and evidence. No push, cloud environment, Linux ARM64 host or deployment is established by that delegation.

## Current role handoff (D31)

Claude Code is the next primary builder; Sol reviews; coordinator assigns. The
current writer stops on phase/m0 with the native attempt explicitly unknown and
no further provider call. BASIC_REQUIREMENTS.md is the short entry point; detailed
plan/safety gates remain reference. Select the exact reviewed base before creating
phase/m1. First bounded intake commit resolves append/receipt/payload rules and
implements M1-01 behavior tests, then build the existing real-Claude/two-client/
queued-send/reconnect vertical slice. Do not infer SDK auth from native CLI login.
