# M0-03 commands and results

2026-10-23 UTC. No network/installation/provider/auth commands were run for this
fixture. Cargo uses only the standard library, with a committed lockfile and
`--offline`. Build output is ignored under `fixtures/fake-provider/target/`.

## Test-first evidence

Public seams were fixed by the authorized task: stdin control, stdout native
fixture events, stderr barrier diagnostics and externally observable counter.
The initial seeded-repeatability test was run against a minimal executable stub:

```sh
cargo test --offline --manifest-path fixtures/fake-provider/Cargo.toml --test repeatability
```

Exit 101, 0 passed / 1 failed, diagnostic `fixture not implemented`. After the
first implementation the same test passed. A second acknowledgement-loss test
initially failed on `drop_ack` (invalid command). Its next run caught a real
receipt leak: `drop_ack` still emitted `fake.ack` (7 fixture tests passed / 1 failed).
The implementation was corrected and the test passed without weakening assertions.
A later test-helper timeout edit briefly failed compilation on a missing import;
that import was corrected, then tests/Clippy reran successfully.

## Final executed commands

```sh
cargo fmt --manifest-path fixtures/fake-provider/Cargo.toml -- --check
cargo test --offline --manifest-path fixtures/fake-provider/Cargo.toml
cargo clippy --offline --manifest-path fixtures/fake-provider/Cargo.toml --all-targets -- -D warnings
python3 agent-workspace-plan/tools/check_plan.py
git diff --check
```

Final Rust self-test output: 9 passed in `tests/fixture.rs`, 1 passed in
`tests/repeatability.rs`, 0 failed, 0 ignored; the binary has no unit-test functions.
Formatter and Clippy exited 0 with no warning suppressions. Tests exercise:

1. Exact event/diagnostic/count repeatability at seeds 0 and 42, different seed IDs.
2. Dropped acknowledgement continuing to a durable but unreported effect.
3. Actual exit 86 at all five release barriers, expected counts and no completion.
4. OS kill, restart without work, deliberate resend producing count 2.
5. Explicit approval gating before effect.
6. Denied, wrong and already-resolved same-process approvals causing no effect.
7. Invalid/reordered controls failing closed.
8. Exclusive counter ownership and automatic lock release after actual death.
9. Corrupt/empty/overflowed counter preserved without success.
10. Busy input EOF/quit never relabeled successful.

Subprocess event/diagnostic receive deadlines are three seconds; negative event
observations use 80 ms. Exit polling has a three-second deadline and kills/waits
on timeout. Polling sleeps only bound process-exit observation; barrier release
controls fault scheduling. Fixture-owned counter directories are temporary.

## Raw executable smoke

Python `subprocess.run` invoked the built binary with `--seed 42 --counter
<TemporaryDirectory>/counter`, each script from `fixture-checks.json`, stdin text,
captured stdout/stderr and a five-second timeout. `json.loads` validated all
stdout lines; assertions checked string identity fields, event types, exit status
and the counter read independently after child exit. Both checks passed.

- [Plain stdout](plain-seed42.jsonl), [plain barriers](plain-seed42.barriers.txt).
- [Dropped-ack stdout](ack-gap-seed42.jsonl) is intentionally an empty tracked file;
  [barriers](ack-gap-seed42.barriers.txt) end after the synced effect, exit 86/count 1.

Independent review was read-only and included a separate counter/process review.
No reviewed reference tests were executed; these commands run Markhor's new fixture
self-tests only. Full T06/T14/T19 remain `not_run`; T01 remains blocked.
