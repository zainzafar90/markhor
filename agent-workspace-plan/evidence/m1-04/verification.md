# Verification of the committed browser slice

The local coordinator archived these previously captured outputs after the
parent authorized documentation/evidence maintenance. No application command,
authentication retry, policy change or browser test was replayed for this packet.

Source: `3109acae946846e09d2d850bc0918445797e807f`, based on
`85e902859fe2e4e01fda82ea8bfdcbb33ae48c41`. All 44 changed browser/core
source, test and example files match the independently audited manifest:
`6f9780bc033bce8ae54d523a72ae2e112a9c92265b8502bd57c1a96a272ac7a1`.

[source-files.sha256](source-files.sha256) was reconstructed from committed Git
objects and compared with the working files. Entries are sorted
`SHA256`, two spaces, repository-relative path, LF. Documentation is excluded.

Native Claude Code 2.1.309, session
`eb931c41-fef0-4d5c-b5cb-e4b30fc2fb37`, performed the implementation and checks.
The exact commands, source-log line numbers, native success fields, timestamps
and output hashes are in [check-results.json](check-results.json). The
stdout/stderr files under `checks/` retain the captured output bytes.

| Check | Captured result | Result time, 2026-10-23 UTC |
|---|---|---|
| TypeScript noEmit | Native success, no output | 21:04:27.365Z |
| oxlint | Native success, no warnings/errors reported | 21:04:28.667Z |
| oxfmt check | All 40 matched files formatted | 21:04:30.071Z |
| Node tests | **34 passed, 0 failed/cancelled/skipped/todo** | 21:04:31.361Z |
| Rust fmt + check | Both commands succeeded; `FMT_OK` marker reached | 21:05:39.576Z |
| Direct Vite build | Built in 70 ms, 92 modules; 15 third-party React Query directive warnings | 21:06:14.075Z |
| Direct Clippy all-targets, -D warnings | Finished successfully | 21:06:14.947Z |
| Direct Rust tests | **49 passed**, zero failed/ignored/filtered | 21:06:20.449Z |

Node per-file counts: crosstab 4, environment 4, fingerprint 2, storage 9,
submission 9, target-queue 6. Rust's 17 summaries contain 14 nonzero groups:
1/2/3/5/1/2/4/4/4/7/4/5/2/5, totalling 49.

```sh
NODE_DISABLE_COMPILE_CACHE=1 /Users/zainzafar/.hermes/node/bin/node --test apps/web/tests/*.test.mjs
CARGO_HOME=/tmp/markhor-m1-builder/cargo-home cargo test --manifest-path crates/intake/Cargo.toml -q 2>/dev/null
```

The native tool records report `is_error:false`, `interrupted:false`;
numeric exit codes are not separately serialized. The Rust command suppresses
stderr but preserves Cargo's status. Earlier Vite/Clippy/Rust pipelines did not
establish direct process status; the later direct commands above are the
evidence. The fmt command uses `&&`, so its final marker requires both fmt and
fmt-check to succeed.

Node stdout SHA-256:
`14b5752d0736d4f5c82d22243bb34192794191676014a0b886a586616e2a6bd5`.
Rust stdout SHA-256:
`21eba3769b19a8c1b330d3d97a23dfd84b844877ced863de38b8bb1e6bd0efd1`.

## Enclosing turn and failures

The enclosing retention wrapper exited 0, but the native turn ended
`error_during_execution`, `is_error:true`, after the coordinator interrupted it.
Individual completed check results above remain evidence; the whole turn is not
labelled successful. Exact terminal data and invocation are under `native/`.

One optional compound source inspection was denied and never executed
(tool `toolu_01Ei9o3djxLvWX8Y2ex8Lk4d`). Its grep portion required approval
unavailable in that native session. The inspection was abandoned, with no retry
or alternate trimming inspection. Its exact command and denial are preserved in
`check-results.json`; it is not a current implementation blocker.

Earlier history remains: the first Node startup aborted on stdout metadata
access, the authorized folder grant made the single retry succeed, the initial
30-test pass later grew to 33 then 34, and an earlier Rust fingerprint-vector
placeholder failed before being pinned to actual Rust output. None is relabelled
as a final pass.

## Consistency checks and boundaries

The coordinator ran the plan checker and Git whitespace check after checkpoint
`3109aca`: both passed. The plan checker validated 30 requirements, 53 scenarios,
25 tickets and 3 adapters; it is not application or live-provider acceptance.
No new application tests were run for this documentation update.
The documentation whitespace check excludes the exact Vite stdout capture,
whose original warning output includes trailing spaces. Raw output bytes and
hashes are preserved; no repository whitespace settings were changed.

Only earlier bounded intake (`c8fcff3`) and CORS (`85e9028`) are accepted.
Sol reviewed this browser/environment-binding/fixture slice and holds acceptance
for one P2 in persisted accepted-receipt validation. The finding is static,
not independently runtime-reproduced or fixed in this documentation update.
See [review](review-3109aca.md) and [disposition](review-disposition-3109aca.md).
See [browser-qa.md](browser-qa.md) for actual UI observations and unverified
mobile, physical-device, native-dispatch and broader milestone gates.
