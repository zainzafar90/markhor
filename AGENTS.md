# Zenro repository entry point

All code follows the [engineering base](ENGINEERING.md); it overrides older plan docs.

Start with the short [basic requirements](BASIC_REQUIREMENTS.md). Claude Code is
the primary builder, Sol reviews and the coordinator assigns bounded work. Keep
one writer; detailed docs support the working vertical slice.

The canonical engineering plan remains in `agent-workspace-plan/`. Read and follow
`agent-workspace-plan/AGENTS.md` before any task, then its `START_HERE.md`,
`state/STATUS.md`, `state/OPEN_QUESTIONS.md`, `docs/DECISIONS.md`, and the selected
ticket and acceptance scenarios under `spec/`. Paths in that package's instructions
are relative to `agent-workspace-plan/` unless explicitly repository-relative.

Native Claude Code, Codex and OpenCode are required; Pi is excluded as a runtime.
Preserve native authentication, billing, permissions and session ownership. Never
claim documentation or a plan check proves runtime acceptance.

Use stacked phase branches (`phase/m0`, then `phase/m1` from reviewed M0), not
new branches per feature. Preserve existing branches/commits; record phase bases.

Keep one repository writer. Commit bounded changes locally; do not push, deploy,
purchase infrastructure, read/copy credentials, run live provider prompts or change
authentication/security settings without the corresponding authorization. Record
decisions, blockers, debt and actual verification in the package's existing state
and evidence files. Stop at the task boundary requested by the coordinator.

Plan check from the repository root:

```sh
python3 agent-workspace-plan/tools/check_plan.py
```
