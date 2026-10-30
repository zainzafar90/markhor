# Approved temporary-cache build attempt on 8a0421d — FAILED BEFORE COMPILATION

**Not a verified build.** This records one executed attempt. It is not a pass.

- **Authorization.** The user explicitly approved Claude running Cargo builds
  and tests with the temporary `/tmp` cache and crates.io dependencies (trusted
  conversation evidence relayed by the parent coordinator). The coordinator
  supplied a temporary per-process policy that allows that cache directory.
- **Session.** Native Claude builder `eb931c41-fef0-4d5c-b5cb-e4b30fc2fb37`,
  Claude Code 2.1.309, model `claude-opus-5-5`, existing claude.ai login.
- **Source.** Starting HEAD `8a0421d739bc050553996a6aea5564a8f7bd389f` on
  `phase/m1` (parent `3b27c73`, phase base `27d8f912`). The lockfile pins axum
  0.8.9, rusqlite 0.37.0 / libsqlite3-sys 0.35.0, tokio 1.54.1, tower 0.5.3,
  sha2 0.10.9, serde 1.0.229, serde_json 1.0.154 and tempfile 3.27.0.

## Command, run once, directly with no pipeline

```sh
CARGO_HOME=/tmp/markhor-m1-builder/cargo-home cargo test --manifest-path crates/intake/Cargo.toml
```

**Exit code 101.** Complete output:

```text
    Updating crates.io index
warning: failed to write cache, path: /tmp/markhor-m1-builder/cargo-home/registry/index/index.crates.io-1949cf8c6b5b557f/.cache/sh/a2/sha2, error: Operation not permitted (os error 1)
 Downloading crates ...
  Downloaded crypto-common v0.1.7
error: failed to create directory `/tmp/markhor-m1-builder/cargo-home/registry/cache/index.crates.io-1949cf8c6b5b557f`

Caused by:
  Operation not permitted (os error 1)
```

## Interpretation

- **Executed, not uncertain.** The tool permission layer let the command run.
  Cargo *attempted* to refresh the crates.io index (`Updating crates.io index`)
  and *reported* `Downloaded crypto-common v0.1.7`. It then reported EPERM
  creating its registry cache directory. Whether anything was persisted to the
  cache is **unproved**; the coordinator's later check (below) found no cache
  directory at all.
- Exit code 101. Nothing compiled, **0 tests executed**, and Clippy is
  `not_run`. The crate contains 37 `#[test]` attributes, but none of them ran;
  that is not a pass count.
- Per instructions, the operation was stopped after this one attempt. It was
  not retried, and no alternate route was tried: no other cache path, no
  `$TMPDIR` cache, no bare cargo, no `~/.cargo`.

## Root cause: unresolved

- The coordinator's read-only filesystem metadata checks, after the attempt,
  observed:
  - `/tmp` resolves to `/private/tmp`.
  - The run directory `/tmp/markhor-m1-builder` exists (uid 501, mode 755).
  - `/tmp/markhor-m1-builder/cargo-home` and every descendant **do not exist**.
- No writes, probes, SQL or test retry were performed.
- These facts do not establish why the sandbox denied the writes.
- A builder hypothesis, unverified, is that the sandbox write allowance names
  `/tmp/…` while it enforces the resolved `/private/tmp/…` path. It is only a
  hypothesis; nothing shows that allowing the canonical path would fix it.

Checks that need no cache, run afterwards with no source changes:
- `cargo fmt --manifest-path crates/intake/Cargo.toml --check`: exit 0, no diff.
- `python3 agent-workspace-plan/tools/check_plan.py`: PASSED (30/53/25/3). This
  checks plan consistency only.

## Current state: STOPPED pending parent/user disposition

The build is stopped. No policy or path change and no other execution attempt
may happen until the parent or user decides how to proceed. The earlier
approval covered this one attempt; it does not authorize any other route,
cache location or retry. INTAKE-01 stays open, and the source remains
`8a0421d`.
