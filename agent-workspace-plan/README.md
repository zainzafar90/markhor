# Markhor — engineering plan v1

**Owner:** Zain. **Prepared:** 23 October 2026. **Status:** planning package; application not implemented.
**Product / repository:** Markhor, `https://github.com/zainzafar90/zenro.git`, selected by the development handoff on 23 October 2026. The package stays in `agent-workspace-plan/`; root instructions point here. The original package and manifest are preserved at commit `004c10f`; the manifest is import provenance, not current-file verification.

## Start here

Read `START_HERE.md`, then `AGENTS.md`, then `state/STATUS.md`. Give Yellow `HANDOFF_TO_YELLOW.md` and access to this directory in a private repository or coding environment. The source of truth is the versioned repository, not the continuity of any conversation.

This package preserves the requirements and decisions from the discussion, specifies the proposed architecture, and supplies implementation tickets and acceptance scenarios. It does **not** establish that any provider integration, recovery guarantee, performance target, or VPS deployment has passed testing.

## Contents

| File | Purpose |
|---|---|
| `START_HERE.md` | Compact project brief and first execution order |
| `AGENTS.md`, `CLAUDE.md` | Persistent agent instructions and reading protocol |
| `HANDOFF_TO_YELLOW.md` | Standalone handoff prompt with a readback gate |
| `docs/PRODUCT.md` | User needs, scope, exclusions, definition of a daily driver |
| `docs/DECISIONS.md` | Constraints versus proposed choices; explicit change process |
| `docs/ARCHITECTURE.md` | Process ownership, local/remote environments, storage boundaries |
| `docs/PROTOCOL.md` | Commands, queues, approvals, event replay, cross-device consistency |
| `docs/RECOVERY.md` | Disconnects, crashes, reboots, unknown outcomes and recovery UX |
| `docs/ADAPTERS.md` | Native harness contracts, authentication gates and capability probes |
| `docs/PERFORMANCE.md` | Long-chat budgets, fixtures and measurements |
| `docs/UX.md` | T3-like interaction, Codex-inspired polish, mobile and artifacts |
| `docs/SECURITY_OPERATIONS.md` | Authentication, previews, resource controls, backups and upgrades |
| `docs/ROADMAP.md` | Dependency-ordered milestones and release gates |
| `docs/ACCEPTANCE.md` | Safety/reliability test strategy and evidence rules |
| `docs/RESEARCH.md` | Primary-source ledger; verified documentation versus untested behavior |
| `docs/HANDOFF.md` | Agent continuity, task ownership, checkpoint and review discipline |
| `spec/*.json` | Traceable requirements, tickets, test scenarios and adapter capability status |
| `state/*.md` | Current status, unresolved gates, debt and durable lessons |
| `templates/TASK_BRIEF.md` | Bounded implementation task template |
| `.github/PULL_REQUEST_TEMPLATE.md` | Review and evidence checklist |
| `tools/check_plan.py` | Package consistency checker, not an application test suite |

## Verify the planning package

```sh
python3 tools/check_plan.py
```

This checks identifiers, requirement/test coverage, task dependencies and required files. Passing it means the **plan is internally linked**, not that the product exists or is reliable.

## First delivery

Complete M0: establish source/version/auth evidence, run native adapter probes on the target environment, and define a deterministic fake harness for failure testing. In parallel, build the transcript performance fixture and a thin visual shell. Do not begin broad orchestration or a complete IDE.

No GitHub repository was created or modified, no dot was assigned work, no VPS was provisioned, and no real agent was run while preparing this package.
