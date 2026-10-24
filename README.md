# Zenro

Personal coding workspace around native Claude Code, Codex and OpenCode.
T3-inspired interaction, Codex-quality polish, fast long chats, reliable sessions
and queues, desktop/mobile synchronization, and headless Linux ARM64 execution
are the product constraints. Pi is excluded as a runtime.

The existing [engineering plan](agent-workspace-plan/START_HERE.md) remains in place.
Start with [repository instructions](AGENTS.md) and
[basic requirements](BASIC_REQUIREMENTS.md), then
[current status](agent-workspace-plan/state/STATUS.md). Test fixtures and a thin UI
baseline exist; the usable native queue slice is still to build.

`crates/intake` is the first M1 source: durable SQLite command intake behind a
loopback-only authenticated HTTP boundary. It does no native dispatch. Its tests
have **not yet compiled or run**; see
[M1-01 evidence](agent-workspace-plan/evidence/m1-01/README.md).

```sh
cargo test --manifest-path crates/intake/Cargo.toml
```

Repository: `https://github.com/zainzafar90/zenro.git`.
Selected name: **Zenro**, per the development handoff on 23 October 2026.

```sh
python3 agent-workspace-plan/tools/check_plan.py
```

The checker validates plan links and dependencies; it does not run product tests.
The first [offline fake-provider fixture](fixtures/fake-provider/README.md) now has
executable subprocess self-tests; these do not establish application acceptance.
The original 31-file package is preserved unchanged in commit `004c10f`.
Its `MANIFEST.json` describes that import, not subsequent working revisions.
