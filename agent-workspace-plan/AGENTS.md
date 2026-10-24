# Agent operating contract

This repository builds a lean personal workspace around **native Claude Code, Codex and OpenCode**. Pi is excluded as a runtime. Do not create a replacement model agent loop or silently change authentication/billing.

## Read order at every task start

1. `START_HERE.md`
2. `state/STATUS.md` and `state/OPEN_QUESTIONS.md`
3. `docs/DECISIONS.md`
4. The selected ticket in `spec/backlog.json` and its relevant design documents/tests.

Read the relevant source material rather than relying on prior conversation memory. Keep this instruction file short; the detailed specifications are referenced documents, not automatically loaded magic.

## Authority and change control

User-approved changes and recorded constraints outrank proposed architecture. `docs/DECISIONS.md` records why a choice exists. Specifications define intended behavior; code and test evidence establish observed behavior. When they disagree, record the discrepancy. Do not silently rewrite a requirement to match an implementation.

Architecture defaults: independent small runtime; Rust/Tokio; React shared web/mobile UI; SQLite on local disk; server-owned sessions; explicit native adapters. Changes need a focused ADR with evidence, migration impact and a decision. Do not reopen framework comparisons on every task.

## Invariants

- Client, SSH and API lifetimes never own provider execution.
- One owner per native session. Before replacement, prove the old process tree cannot continue; expiry/DB fencing alone cannot stop arbitrary shell side effects.
- Accept commands durably and idempotently. Do not blindly resend an uncertain native invocation.
- Queue next is not steer. Queue state and model/config snapshots are server-authoritative.
- Persist approved state changes before acknowledging or broadcasting them. Explicitly identify missing output after failures.
- Never relabel interrupted, unknown or disconnected as completed.
- Long history is indexed and paginated. Rendering and per-token work cannot grow with total history length.
- Retain provider-native sessions/settings where permitted. UI compaction does not change model context.
- No new paid infrastructure, destructive cleanup, public service exposure, credential extraction or third-party login flow without explicit authorization.

## Implementation discipline

Take one ticket with a bounded file set. Write or identify its failing tests first. Preserve raw provider event type information alongside normalized events. Unsupported capabilities must be visible, not emulated silently. Put provider integration tests behind explicit credential/usage opt-in; never run paid loops by default.

Each PR includes requirement/test IDs, commands actually executed, environment/version information, measured results, limitations, security implications and rollback notes. Tests marked `not_run` stay `not_run` until executed. A skipped test is not a pass.

## End-of-task checkpoint

Update `state/STATUS.md`: branch/commit when available, ticket, changed behavior, verification evidence, unresolved failures and the exact next task. Update `state/DEBT.md` for consciously deferred work and `state/LEARNINGS.md` for durable implementation lessons. Propose ADRs when boundaries change. Do not declare a milestone complete without its gate evidence.

Use `docs/HANDOFF.md` for full ownership and review protocol. Never push to main, provision services, spend beyond authorized usage, or deploy to Zain's daily-driver environment without permission.
