# M0-03 separate-controller checkpoint

2026-10-23 UTC; branch `feat/m0-03-fake-provider`. D24/D25 authorize offline
fixture work only. This does not complete M0-01, M0-03 or application acceptance.

## Deliverables and revision

- Regression closure committed first at
  `29d2f5a8970b90f6b4ab07d8256bff8e388a029e`: stdout approval identity,
  rejected approval bypass and complete dropped-ack plain/approval flows.
  [Regression evidence](regressions.md) records the twelve-test checkpoint.
- Separate `markhor-fixture-controller` executable, versioned fixture state,
  receive/persist controls and eight new subprocess tests. Find its checkpoint
  with `git log -1 --format=%H -- fixtures/fake-provider/src/controller`.
- [Protocol and limits](../../../fixtures/fake-provider/controller-fixture.md),
  [actual process smoke](controller-smoke.json) and [provider evidence](../m0-03/README.md).

Provider source is unchanged. No upstream mechanism was borrowed. The controller
uses the same locked crates.io dependency set fetched for the regression commit:
serde 1.0.229 / serde_json 1.0.151 exact pins. This is fixture infrastructure.

## Observed behavior

Tests launch provider and controller as sibling processes, retaining provider
pipes across actual controller OS kill/wait. Only complete provider stdout JSON
is relayed as native evidence. Stderr coordinates fault timing; it never supplies
native identity or execution outcome to the controller. The controller never opens
the provider counter or spawns/restarts a provider.

Dispatch intent is synced before outbound submit is eligible. Event receive changes
pending memory only until explicit persistence writes/syncs. On restart, any
unfinished intent is durably marked unknown before ready, retaining only previously
persisted evidence. Repeated restarts emit no commands; restored `send` is rejected.
Receipt is not completion. Only durable terminal evidence survives as terminal.
A new controller can consume later actual stdout from the surviving provider
and finish without another invocation.

The smoke kills the controller before versus after receipt persistence. The
provider survives, increments the external counter once while the controller is
absent, and withholds its result. Across two restarts in each variant: outcome is
durably unknown, outbound commands are empty, count remains 1. The original submit
is recorded separately. This proves no automatic resend in these fixture cases,
not exactly-once external effects.

## Checks actually run

macOS 26.5.1 / Darwin 25.5.0 arm64; Rust/Cargo 1.99.0; seed 42 for controller
scenarios. Local Mac evidence is not Linux ARM64 validation.

```sh
cargo test --offline --manifest-path fixtures/fake-provider/Cargo.toml
cargo fmt --manifest-path fixtures/fake-provider/Cargo.toml -- --check
cargo clippy --offline --manifest-path fixtures/fake-provider/Cargo.toml --all-targets -- -D warnings
```

All passed: 19 fixture tests plus 1 repeatability test, 0 failed/ignored. Both binary
unit-test targets have 0 tests. Format/Clippy exited 0 without warning suppressions.
Eight controller tests cover:

1. Synced intent before send; independent death; restored sends rejected.
2. Receipt received versus persisted; two unknown restarts; no resend/count 1.
3. Terminal received versus persisted; success only from durable completion.
4. Effect received versus persisted; no terminal means unknown/count 1.
5. Reconnect to surviving provider; later stdout completes without reinvocation.
6. Diagnostic/wrong command/wrong run events cannot advance durable state.
7. Approval resolution must match the persisted stdout request.
8. Concurrent controller rejection; corrupt/empty/torn state is never reset.

The correctly targeted first controller test failed against the executable stub
(`controller not implemented`), then passed. An earlier unqualified `--exact`
filter selected zero tests and is not evidence. Subprocess reads/exits have
three-second deadlines; negative observations use 80 ms, with complete outbound
stream exhaustion checked on normal controller exit.

A Python stdlib subprocess/queue smoke invoked built executables, relayed stdout,
killed/waited the controller independently, inspected durable state/count and
checked empty restart command streams through EOF. Both variants passed. Timestamp,
identities and raw states are in `controller-smoke.json`. The Rust tests are the
committed executable reproduction of these boundaries.

Independent read-only review found no actionable bugs in state/storage/identity
validation or regression fixes and independently reproduced all 20 tests, format,
Clippy and whitespace checks. No reviewer files were changed. Final plan/JSON/link/
line-count/whitespace results are recorded in status.

## Acceptance disposition and limits

T06/T14/T19 remain **not_run** for full application scenarios. These are fixture
self-tests; no production command service, queue, runner journal, native adapter
or ownership/containment system exists. M0-03 remains in progress awaiting review.
M0-01/T01 and all live auth/host gates remain blocked.

One intent, maximum five raw events, 64 KiB persisted-file read bound, synthetic
schema. Duplicate/out-of-order native replay is rejected, not reconciled. Binding
generations, concurrent approval decisions, native reconnection and recovery UI
are absent. The counter is a test oracle, never controller outcome evidence.

Fixture JSON rewrites are in place; controlled receive/persist barriers do not
prove arbitrary-syscall/power-loss atomicity. Corrupt state fails closed without
reset/resend (FIXTURE-01). Proposed application SQLite is unchanged. Rust 1.89 is
the declared minimum; only installed 1.99 was tested.

No live prompts, credentials, auth/security/billing changes, remote hosts, pushes
or deployment. No denied or uncertain mutation is outstanding. After review, the
next proposed small task is a test-only reconnect replay contract for duplicate/
out-of-order events and stale-generation callbacks without provider redispatch.
That follow-on is not implemented here.

Rollback: revert this controller checkpoint to retain the separately committed
regression protections; also revert `29d2f5a` to return to the prior provider
fixture. Test stores/counters are temporary; no native store migrated.
