# Zenro M1-01 final bounded review

Repository: `/Users/zainzafar/projects/fun/zenro`, `phase/m1`.
Reviewed committed HEAD: `c8fcff3929323c2850087fd78915b11492e288c1`.
Prior reviewed checkpoint: `3b27c73c99c0eac833db6a96672e8b82830bbde1`.
Working tree was clean; 37 captured file hashes match the commit.

**Verdict: recommend acceptance of this bounded durable-intake slice. No
remaining P1/P2 or other code blocker found.** This does not complete the whole
M1-01 ticket's broader gates, M1, M0 or the native application.

## Closed findings and final source

The earlier P2 is closed in `src/store/init.rs:22-38`: the preflight uses
`SQLITE_OPEN_READ_ONLY`, maps failed inspection to refusal and has no writable
retry. `tests/open_guard.rs:19` also inspects clean fixtures read-only.
`tests/hot_journal.rs:71-100` creates a hot rollback journal in a child that
exits without connection cleanup, checks the nonzero journal magic/size and
compares all fixture directory bytes around refusal without a SQL observer.
The captured successful run shows both hot-journal tests passed. This verifies
the corrected behavior; it is not a recorded execution of the old buggy code.
WAL shared-memory sidecar behavior remains the explicitly documented limit.

Prior changed-kind identity ordering, committed-then-lost receipt replay and
separate statement-abort/COMMIT-failure tests remain fixed. Transaction,
canonical fingerprint, immutable receipt, queue ordering, commit-before-reply,
projection and minimal authenticated HTTP paths are unchanged from the prior
review except the open guard. No new concrete defect was found.

The complete crate diff from `8a0421d739bc050553996a6aea5564a8f7bd389f`
to final HEAD is only the `SchemaObject`/`DbFingerprint` test-helper aliases.
Applying the captured native Edit to that starting file reconstructs the exact
final committed `open_guard.rs` hash, with no assertion or behavior change.
The final native test run follows this edit. The reverted temporary-directory
workaround is absent from final source and its reversal is present in the
captured Edit sequence.

## Evidence verification performed

Independently read the committed evidence and the selected raw native capture
under `/tmp/zenro-m1-builder`; did not run Cargo or any tests.

All three documented artifact hashes match:

- `invocation-fixture-read-build.json`:
  `1e3610a27bfd61eecb9293225aa97b91c5574006535e27248aa54ce09c30c209`
- `stdout-fixture-read-build.jsonl`:
  `9815dc9a6780a7a0cfc1f563993ace55a08b0f8d3577e973309b36854a429581`
- `completion-fixture-read-build.json`:
  `06878e8e41cf1b5a826ef486c3389602c2654dac3519aaa9b1a6392e63e68cc2`

The capture contains direct commands without a result-masking pipeline:

- Two successful Cargo test runs, including the final source after the alias
  edit: **37 passed, zero failed/ignored/filtered**, nine integration binaries.
  Per-binary counts are 2/4/4/4/7/4/5/2/5, matching the 37 source test definitions.
- Clippy first reports the genuine type-complexity failure; the subsequent
  `--all-targets -- -D warnings` command succeeds after the alias edit.
- Format and format-check tool results succeed with no output.
- Plan checker succeeds, reporting 30 requirements, 53 scenarios, 25 tickets
  and three adapters. This is consistency validation only.
- Native terminal result is `success`, `is_error:false`,
  `permission_denials:[]`; wrapper completion records exit 0, 158.96 seconds.

The recorded xcrun/linker warning output is present and nonfatal. Earlier
blocked, failed and interrupted attempts are not counted as passes. The final
capture confirms the workaround reversal; this review did not independently
inspect Sandbox.kext logs used to describe the interrupted attempt. Its counts
and outcome remain unknown, as documented.

`captured-command-summary.json` records the selected commands, result flags,
output hashes and compact result lines. `tested-source-match.json` records
the exact helper reconstruction; `reviewed-manifest.json` records committed
file hashes. No source or policy edit, build/test/SQL execution, alternate
cache route, provider invocation or new research was performed by this reviewer.
An independent read-only `git diff --check 27d8f912 c8fcff3` returned exit 0
with no output for the complete phase diff.

## Nonblocking documentation correction

P3: `agent-workspace-plan/docs/PROTOCOL.md:96` still labels section 10
"tests not yet run". Update that heading to local intake verification and this
scoped review. The current evidence/status correctly reports the passes, so
this stale heading is not an acceptance blocker.

## Accepted scope and next task

Accept local durable intake: server-side submitted-intent identity, concurrent
dedup/order, frozen configuration/receipt, durable SQLite acceptance before
reply, failed statement/COMMIT no-ack behavior, queue projection recovery and
loopback auth/validation.

Full T08/T45, native dispatch/ownership/reconciliation, browser clients and
replay, Linux ARM64, native auth compatibility and M0/M0-05 gates remain open.
No exactly-once external-effect claim follows from these tests.

Next smallest useful implementation: **INTAKE-02 as an M1-04-enabling browser
transport slice**. Implement an explicit CORS policy matching the existing
origin allow-list, covering Authorization/Content-Type preflight and headers
on success/error responses. Verify allowed/disallowed origins and real browser
send/retry/query preserving the same command ID across a lost response. Keep
commands visibly queued; this does not pass the full two-device/native slice.
Runner lifetimes and ownership remain a separately bounded M1-02 assignment.
