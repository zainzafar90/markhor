# M0-03 P2 regression closure

2026-10-23 UTC, branch `feat/m0-03-fake-provider`, starting HEAD
`53310c8ad465198d15f33fdad373c2a4fe0ef41e`.
The coordinator's independent review reproduced the first ten self-tests and four
additional JSON subprocess probes. It found no runtime bug, but requested these
regression protections before the next controller slice.

1. Pending approval identity now comes from complete stdout JSON events. The
   helper checks event type, advertised command/run identity, request identity
   and later approval resolution consistency. Stderr is used only to coordinate
   barrier timing, never to obtain application-like request identity.
2. `release approval` while a request is pending must exit 2, leave counter 0 and
   produce no effect result or completion. This is now an executable test.
3. Dropped-ack plain and approval flows now run through successful termination.
   Tests parse every event, assert exact event sequences, command/run/request
   consistency and counter 1, and reject any late `fake.ack`.

No provider source changed. The first ten tests remain; two additional tests
cover the bypass and completed dropped-ack variants, for twelve total subprocess
self-tests. Full T06/T14/T19 remain not_run; T01 remains blocked.

## Commands and dependency provenance

`cargo test --offline --manifest-path fixtures/fake-provider/Cargo.toml`,
format check and Clippy all-targets with `-D warnings` passed: 12 tests, 0 failed.
`serde_json = 1.0.151` is pinned as a test dependency for full JSON parsing.
The local source cache lacked Cargo archives; the first offline attempt failed
before tests on missing itoa/memchr archives. `cargo fetch --locked --manifest-path
fixtures/fake-provider/Cargo.toml` downloaded only the locked crates.io packages,
then checks ran offline. No unrecognized source, provider or account was accessed.
Cargo.lock records package versions, registry identities and checksums. The
provider executable itself still uses only Rust's standard library.

The supplied [prior review probes](prior-review-probes.json) were preserved from
`/tmp/markhor-m0-03-review.awtRAi/extra-probes.json`; they are attributed reviewer
fixture results, not newly executed full application acceptance.

Supplied probe file SHA-256: `7fc86c8f0730155e58639abef10f918bb21f4b7486da52395fdba59e5e431ade`.
