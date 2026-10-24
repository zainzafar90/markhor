# Deterministic fake provider (M0-03, first slice)

Offline Rust provider fixture, not a model loop or production adapter. The provider
executable uses only stdlib. Tests and the [controller fixture](controller-fixture.md)
use pinned serde/serde_json for complete JSON parsing. No
credentials, provider calls, shell commands, or reference implementation reuse.
The proposed Rust runtime remains unchanged; this synchronous test process needs
no Tokio dependency. Requires Rust 1.89+ for standard file locks.

```sh
cargo test --offline --manifest-path fixtures/fake-provider/Cargo.toml
cargo fmt --manifest-path fixtures/fake-provider/Cargo.toml -- --check
cargo clippy --offline --manifest-path fixtures/fake-provider/Cargo.toml --all-targets -- -D warnings
```

Run the binary with ordered arguments:

```sh
cargo run --offline --manifest-path fixtures/fake-provider/Cargo.toml -- --seed 42 --counter /tmp/your-test-directory/counter
```

Supply a disposable, caller-owned directory that already exists. The counter is
an explicit fixture output file, not a provider or application store. One process
holds its OS file lock for its lifetime. Existing counts are preserved; malformed
or overflowing data fails closed. Process exit/kill releases that fixture lock.
This does not establish production session ownership or descendant containment.

## Control protocol v1

One whitespace-delimited control per stdin line. IDs/seeds are unsigned decimal
u64 values. Only one turn may be active. Extra tokens, incorrect barriers and
invalid/resolved approval IDs cause exit 2 without terminal success. Busy EOF or
`quit` also exits 2. Idle EOF or `quit` exits 0. `crash` exits abruptly with 86.

| Input | Meaning |
|---|---|
| `submit 7 plain` | Create an in-memory turn and stop before native acceptance |
| `submit 7 approval` | Same, requiring an explicit approval before the effect |
| `release before_accept` | Accept in memory, stop before publishing acknowledgement |
| `release before_ack` | Publish acknowledgement; stop at approval or before effect |
| `drop_ack` | Omit acknowledgement permanently and continue to approval/before effect |
| `approve <request-id>` | Resolve the pending request, then stop before effect |
| `deny <request-id>` | Emit denied resolution/terminal outcome, with no effect |
| `release before_effect` | Increment and sync the external counter; withhold result |
| `release after_effect` | Publish effect result, stop before terminal event |
| `release before_terminal` | Emit succeeded terminal event; return to idle |
| `crash` / `quit` | Abrupt fault / idle graceful shutdown |

Barriers never advance automatically. `release approval` is rejected; a decision
is required. Repeated submits while busy are rejected, not queued or steered.
The fixture deliberately does not deduplicate commands: a deliberate resend can
repeat an effect, exposing rather than masking a future application's retry bug.

## Separate observation channels

**stdout:** flushed JSONL raw event types: `fake.ack`, `fake.approval_requested`,
`fake.approval_resolved`, `fake.side_effect_result`, `fake.completed`.
Events include command/run IDs as decimal strings; approval events include a
string request ID. This avoids losing u64 identity in JavaScript consumers.
These are fixture events, not Claude/Codex/OpenCode schema emulation.

**stderr:** `fixture.ready seed=42`, `fixture.barrier <name> command=... run=...
request=...`, or `fixture.error: ...`. These are controller diagnostics. They are
not native receipts and must never be used as the application's evidence that a
native command was accepted or completed. A `before_ack` diagnostic exposes the
fault setup only to tests; stdout can remain empty while an effect later occurs.

Example successful plain script:

```text
submit 7 plain
release before_accept
release before_ack
release before_effect
release after_effect
release before_terminal
quit
```

Seeded IDs and event/barrier ordering are byte-repeatable for the same seed and
script, including seed 0. No wall clock, random sleeps, PID or file path enters
semantic events. A new process with the same seed restarts its ID sequence; the
fixture has no persisted native session or cross-generation approval protection.

## What the self-tests prove

Real subprocesses pause until release; acknowledgement can be delayed/dropped;
approvals gate the effect; process crash/kill can leave an externally inspectable
count with no result/completion; restart alone does no work. Count increment is
written and `sync_all` completes before the post-effect barrier. This is evidence
for controlled **process-crash** boundaries, not power-loss durability. In-place
counter writes can be interrupted between barriers; corrupt data is rejected.
Tests use receive/exit deadlines for liveness, not timing to schedule faults.

No gateway, durable app command receipt, queue, journal, reconciliation policy,
full reboot, resource containment, live provider or Linux ARM64 host is tested.
T06/T14/T19 remain `not_run` until application acceptance exists. See
[checkpoint evidence](../../agent-workspace-plan/evidence/m0-03/README.md).

The separate [test-only controller](controller-fixture.md) now exercises independent
controller death and receive-versus-persist gaps without owning provider lifetime.
