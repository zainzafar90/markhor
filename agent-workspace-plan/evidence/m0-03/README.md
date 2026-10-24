# M0-03 first offline fixture checkpoint

Date: 2026-10-23 UTC. Branch: `feat/m0-03-fake-provider`.
Starting HEAD: `50a5855e8ab55e3d3873373caae9691598a9cb79`.
Code: `fixtures/fake-provider/`; locate this checkpoint's exact commit with
`git log -1 --format=%H -- fixtures/fake-provider`.

## Narrow dependency disposition (D24)

The coordinator reviewed M0-01 and explicitly accepted its source/version packet
for **offline M0-03 work only**. A deterministic fake provider does not depend on
live credentials, permitted subscription/API usage or a Linux ARM64 host. M0-01
remains blocked/in progress, T01 remains blocked and all provider runtime evidence
remains unknown. The original backlog dependency is preserved with this recorded
scoped disposition. This is not a scope/architecture change or M0 acceptance.

## Delivered behavior

A dependency-free Rust subprocess with seeded IDs, a line-based control protocol,
raw JSONL provider events on stdout and separate barrier diagnostics on stderr.
The controller explicitly releases before-accept, before-ack, before-effect,
after-effect and before-terminal barriers. Approval uses an exact pending request
ID; acknowledgement may be delayed or permanently dropped. No barrier uses a
random delay or advances automatically. One active turn is supported.

The simulated effect increments an explicitly supplied, external-to-process
counter file. The fixture locks it for its lifetime and syncs the increment
before reporting the post-effect barrier. Abrupt exit 86 or actual process kill
can leave count 1 without an acknowledgement/result/completion. Restart alone
preserves count and does no work. Deliberate resubmission can increment again,
so fixture deduplication does not hide a future controller's blind-retry bug.

The fixture follows the existing Rust direction with synchronous stdlib I/O;
there is no async runtime need in this slice, production control plane, new model
loop, native adapter, paid dependency or borrowed reference implementation.

## Verification actually run

Environment: macOS 26.5.1 / Darwin 25.5.0 arm64; rustc 1.99.0
`(b940084d7 2026-09-28)`, cargo 1.99.0 `(5f94df478 2026-08-27)`.
Declared Rust minimum is 1.89; that minimum toolchain was not separately tested.

- `cargo test --offline --manifest-path fixtures/fake-provider/Cargo.toml`:
  **10 subprocess integration self-tests passed**, 0 failed. No ignored tests.
- `cargo fmt --manifest-path fixtures/fake-provider/Cargo.toml -- --check`: passed.
- `cargo clippy --offline --manifest-path fixtures/fake-provider/Cargo.toml --all-targets -- -D warnings`: passed.
- Python subprocess/JSON smoke: successful plain run emits three valid JSON events
  with string IDs and count 1; dropped-ack run exits 86, emits no stdout events and
  leaves count 1. Raw traces and [results](fixture-checks.json) are preserved.
- Plan consistency, Git whitespace and status/link checks are recorded in
  [commands-and-results.md](commands-and-results.md).
- Independent read-only provider/parser/counter review found no actionable bugs.
  Reviewer reran the earlier nine-test set and Clippy; the writer ran the final
  ten-test set after adding EOF coverage and bounded subprocess exit deadlines.

## Fixture tests versus application scenarios

| Application scenario | Fixture preparation now available | Full acceptance |
|---|---|---|
| T06 repeated command identity | Repeatable IDs and explicit duplicate-effect resend expose future deduplication errors | `not_run`; no durable app command/receipt/queue or concurrent submit implementation |
| T14 native-send acknowledgement gap | Paused/dropped native receipt with actual abrupt process death | `not_run`; no app runner receipt persistence, dispatch_unknown or reconciliation |
| T19 uncertain external side effect | Sync-complete external counter, result withheld, actual kill and restart | `not_run`; no application recovery/intervention policy |

M0-03 remains in progress, first slice ready for coordinator review. No full
T06/T14/T19 scenario is passed from these self-tests. No live, ARM64, reboot,
performance, production ownership or app recovery gate was run.

## Limits and next small task

Counter writes are in-place. Tests cover controlled pre/post-sync process crashes,
not arbitrary-write-window atomicity, full-disk faults or power-loss durability.
Malformed existing state fails closed rather than being reset. This is a local
fixture store, not SQLite or a production recovery design.

Diagnostics contain privileged fault-setup information and must not be fed to an
app as native acceptance/terminal evidence. Each process restarts seeded IDs and
in-memory state; it has no persisted native session or cross-generation approval
recovery. The file lock protects this counter only, not a provider process tree.

Next bounded task for review: a test-only driver that terminates/replaces a
separate runner/controller at receive-versus-persist barriers, exposes an explicit
unknown outcome and demonstrates no automatic resend against this fixture. Keep
full app scenarios unpassed until the corresponding application behavior exists.
No native provider or target host is needed for that offline fixture continuation.
