# Markhor basics

- [ ] Native Claude Code, Codex and OpenCode with their permitted native login,
  sessions and permissions. Pi is deferred in current scope; no API billing switch.
- [ ] Durable queue: retries cannot silently lose, reorder or duplicate execution.
- [ ] One execution owner per session. Queue-next and targeted steer are separate.
- [ ] Mac and mobile share server state across slow links, disconnect and reconnect.
- [ ] Durable history, explicit unknown outcomes and no blind rerun after ambiguity.
- [ ] Fast long chats, clean T3-style interaction, Codex-quality polish and headless
  Linux ARM64 support.

These are product requirements, not claims that the current fixtures satisfy them.
The [original plan](agent-workspace-plan/START_HERE.md),
[acceptance scenarios](agent-workspace-plan/spec/test-cases.json) and
[current evidence/status](agent-workspace-plan/state/STATUS.md) remain canonical.
Keep the proposed Rust/Tokio, SQLite and shared React/TypeScript/Vite stack.

Build next: one real native Claude conversation, two browser clients, durable
queued sends and reconnect, following M1/M2's existing requirements. Resolve the
append/receipt/payload contracts needed for that slice in code and behavior tests.
Keep queue-next distinct from steer and unknown delivery distinct from completion.

Claude Code builds, Sol reviews, coordinator assigns bounded tasks. One repository
writer; local phase-stack commits; no pushes, deployments, new credentials or
security/billing changes. Detailed docs support implementation; more standalone
planning or probe scaffolding is not the default next task. Unrun M0/Linux gates
remain visible and unpassed.
