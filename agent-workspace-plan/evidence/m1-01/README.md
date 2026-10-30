# M1-01 durable intake

> **Current (2026-10-23 UTC):** the bounded durable intake is **accepted**
> after Sol's review of `c8fcff3` ([review-c8fcff3.md](review-c8fcff3.md)).
> The bounded CORS backend is **accepted** after Sol's review of `85e9028`
> ([review-85e9028.md](review-85e9028.md); evidence
> [cors-backend.md](cors-backend.md)). This is not M1, M0, M0-05, Linux or
> native-ownership completion. The browser slice is tracked under
> `evidence/m1-04/`.
>
> **Earlier banner (historical):** this was the first real verification, run from
> starting `phase/m1` HEAD `24bb835` (intake source `8a0421d`). The tested
> working tree also had one uncommitted Clippy-only type-alias fix in a test
> helper, which the coordinator commits after handoff.
> - `cargo test`: exit 0, **37 passed, 0 failed** across 9 integration
>   binaries.
> - Clippy `--all-targets -D warnings`: exit 0.
> - fmt `--check`: exit 0.
> - Plan checker: passed.
>
> Two temporary user-approved policy changes were needed: the canonical
> cache-path write allowance, and read access to the tempfile fixture
> directories. Details, including the failed and interrupted attempts, are in
> [verified-build-24bb835.md](verified-build-24bb835.md). At that time Sol
> review was pending; it has since been completed (see above). The
> "uncompiled" text below is preserved history.

## Historical source checkpoint (was UNCOMPILED, UNTESTED)

Branch `phase/m1`, base `27d8f912ac3b7b4adee1eb6e6d51ff8a84858d38` (reviewed
phase/m0 handoff, selected by the coordinator; phase/m0 preserved). Built under
D31 (Claude builds, Sol reviews, coordinator assigns) and D32 below.

**Status: review-ready source only (`8a0421d`).** `cargo test` was attempted
twice, and both attempts failed before compiling during dependency caching:
- Pass 1 used `~/.cargo`.
- Pass 5 was the user-approved temporary-cache command, which exited 101 on an
  EPERM with an unresolved root cause. The build is stopped pending a
  parent/user disposition.

Nothing in `crates/intake` has compiled, and none of its 37 tests has executed
or passed. Clippy has not run. Nothing here is red/green evidence, and
T06/T07/T08/T28/T45 remain `not_run`. Provenance for the initial passes, which
is historical, is in [native-builder.json](native-builder.json). The current
build state is in [build-attempt-8a0421d.md](build-attempt-8a0421d.md).

## Native builder provenance

- Native Claude Code 2.1.309, session `eb931c41-fef0-4d5c-b5cb-e4b30fc2fb37`,
  model `claude-opus-5-5`, existing native claude.ai login (no API key; auth,
  model and billing unchanged).
- Coordinator invocation: `--print --output-format stream-json --verbose
  --safe-mode --restricted --permission-mode dontAsk --permission-prompts none
  --tools Read,Glob,Grep,Edit,Write,Bash --settings <temporary policy>
  --setting-sources '' --strict-mcp-config --mcp-config '{"mcpServers":{}}'
  --disable-slash-commands --no-chrome`. Per the coordinator, the effective
  permission mode was hardened to `default` because of a subprocess environment
  scrub. Temporary policy: scoped repository writes and test commands, strict
  native shell sandbox, no unsandboxed fallback, crates.io download domains only.
  Native logs, invocation and policy are kept outside the repository under
  `/tmp/markhor-m1-builder` and were not copied here.
- Passes, all in the same session:
  1. Initial build. Coordinator SIGINT after the cache denial; the native result
     was `error_during_execution`/`is_error:true`. Wrapper exit 0 was not task
     success.
  2. Code-only continuation (`--resume`, with cargo test/check/clippy/
     generate-lockfile disallowed): fixed Sol's three P2s. Native result
     `success`, but source only, with no compile or test acceptance.
  3. Code-only pass: an accurate split of the statement-abort and
     real-COMMIT-failure tests, the `http_boundary.rs` split, and evidence
     wording. The coordinator committed it as `3b27c73`.
  4. Source correction for Sol's static P2 on `3b27c73`: the open preflight is
     now read-only and refuses a hot journal. See
     [review-disposition-3b27c73.md](review-disposition-3b27c73.md). Its native
     result is observed by the coordinator and not recorded here. The
     coordinator committed it as `8a0421d`.
  5. User-approved temporary-cache build on `8a0421d`. The exact `cargo test`
     ran once and **exited 101 before compiling**, because the sandbox denied
     creating the registry cache directory inside the approved CARGO_HOME. Zero
     tests executed, and it was not retried. See
     [build-attempt-8a0421d.md](build-attempt-8a0421d.md).

## Commands actually run, with results

| Command | Result |
|---|---|
| `git status` / `git log` (in the first compound shell) | Ran; failed with exit 128 because the sandbox denied `~/.gitconfig` and the xcrun cache |
| `python3 - <<EOF` (spec extraction) | Denied by policy before execution; used Grep instead |
| `git -C <repo> status --short` | Denied before execution |
| `cargo --version; rustc --version; echo $CARGO_HOME` | Denied before execution (unverifiable variable) |
| `cargo generate-lockfile --manifest-path crates/intake/Cargo.toml` | Denied before execution |
| `cargo test --manifest-path crates/intake/Cargo.toml 2>&1 \| tail -80` | Invoked; **failed before compilation**. It resolved 75 packages into `Cargo.lock`, then failed downloading `atomic-waker 1.1.2`: the sandbox denied writing `~/.cargo/registry/cache`, because the shell used `~/.cargo` rather than the intended CARGO_HOME. The `\| tail` pipeline masked Cargo's exit code, so shell exit 0 was **not** a passing build. Zero tests ran |
| `CARGO_HOME=/tmp/markhor-m1-builder/cargo-home cargo test --manifest-path …` | Historical (pass 1): denied before execution because approval was then pending. Not retried in that pass. The user later approved, and the command ran in pass 5 (exit 101) |
| `cargo fmt --manifest-path crates/intake/Cargo.toml` (several runs) | Ran; reformatted sources |
| `cargo fmt --manifest-path crates/intake/Cargo.toml --check` | Final run after all edits: exit 0, no diff |
| `cargo fmt … --check; echo "fmt-check exit=$?"` | Compound command denied before execution; reran as the plain command above |
| `wc -l` over crate sources and tests | Pass 2: all `src` modules ≤186 lines; `http_boundary.rs` was 223 (split in pass 3) |
| `python3 agent-workspace-plan/tools/check_plan.py` | PASSED: 30 requirements, 53 scenarios, 25 tickets, 3 adapters. Plan consistency only |

Pass 3 final checks (fmt, fmt `--check`, line counts, plan checker) are listed
in STATUS. Git commit was not attempted again; the coordinator stages and
commits.

**Rule for the approved build:** run every build command directly, with no
output pipeline, so Cargo's exact exit code is captured:
- `cargo test --manifest-path crates/intake/Cargo.toml`
- `cargo clippy --manifest-path crates/intake/Cargo.toml --all-targets -- -D warnings`
- `cargo fmt --manifest-path crates/intake/Cargo.toml --check`

## What was built (`crates/intake`)

Rust 2024, Tokio, axum 0.8.9, rusqlite 0.37.0 (bundled SQLite) and sha2, with
the lockfile committed.

- `store/`: SQLite in WAL mode with `synchronous=FULL` and one connection per
  operation, so concurrent callers contend on real SQLite locks.
  - Acceptance is one `BEGIN IMMEDIATE` transaction. In order, it resolves the
    ID and fingerprint, rejects unsupported kinds, validates the observed
    revision, freezes the snapshot, appends the journal event, writes the
    immutable receipt and the queue row, bumps the revision, updates the
    projection, then commits.
  - Triggers make `events` append-only and `commands` (the receipts) immutable.
  - Mutable status lives in `queue_items`.
- `store/init.rs`: an existing file is validated through a **read-only**
  connection before any DDL or pragma. Foreign, newer-schema,
  other-environment, unreadable or hot-journal files are refused unchanged,
  with no writable retry. Initialization is one atomic transaction.
- `store/projection.rs`: the rebuildable `queue_view` keeps a watermark.
  - When the watermark is stale, only the tail is replayed.
  - A missing, incompatible-version, different-generation or ahead-of-journal
    projection gets a full rebuild.
  - Reads never return rows beyond the watermark.
- `http/`: loopback-only binding (non-loopback is refused) and bearer-token
  principals supplied by the caller (SHA-256 in memory, nothing persisted).
  - Origin allow-list, 64 KiB body limit, JSON-only, strict schema.
  - A submitted `device_id` must match the authenticated device or is rejected
    with 403. It never authorizes.
  - Store calls run on the blocking pool.
  - Status codes: 201 accepted, 200 replay, 409 `command_id_conflict` or
    `resync_required`, 422 unsupported, 503 `persistence_failed` with
    `acknowledged:false`.
- `main.rs`: `serve` (loopback only, owner-only `0600` token file, Ctrl-C
  shutdown) and `create-conversation`. No server was started by this builder.

## Contracts resolved in code (D32; PROTOCOL §10)

These are listed in `docs/PROTOCOL.md` §10. Summary:
- Command IDs are environment-local for the single owner.
- The fingerprint is SHA-256 over `[markhor.submit.v1, conversation_id, kind,
  exact text, model override|null, policy override|null]`, recomputed by the
  server before defaults are resolved.
- Identity resolves first.
  - The same fingerprint replays the frozen receipt, including from another
    owner device, with the first origin preserved.
  - A different fingerprint (text, settings, kind or conversation) is a 409
    conflict, and the original is preserved.
- Queue-next accepts any observed revision up to the current one. A revision
  from the future means `resync_required`.
- Strict revision equality is reserved for conditional mutations, currently
  only the library-level `update_defaults`.
- Rejections are not durable and do not bind the ID.
- A persistence failure gets no acknowledgement; the client resubmits with the
  same ID.

## Tests written (uncompiled; zero executed)

The tests in `tests/identity.rs`, `ordering.rs`, `projection.rs`,
`open_guard.rs`, `hot_journal.rs`, `persistence_failure.rs`, `http_boundary.rs` (validation),
`http_durability.rs` and `http_identity.rs` all use real on-disk SQLite.
Support code is in `tests/support/{mod,faults,http}.rs`. They cover:
- 16-thread identical-ID race and a 10-round Mac/phone race from the same
  revision.
- Changed text, settings, kind or conversation conflicts; another device
  replaying the same intent.
- Frozen snapshot across default changes and reopen.
- Two distinct persistence-failure points, at the store and over HTTP 503:
  - **Statement abort:** a `BEFORE INSERT ON queue_items RAISE(ABORT)` after
    the event and receipt inserts. This proves statement and transaction
    rollback only; `tx.commit()` is never reached. These tests were previously
    misnamed "failed commit".
  - **Real COMMIT failure** (new): a test-only `DEFERRABLE INITIALLY DEFERRED`
    foreign key, with an `AFTER INSERT ON queue_items` trigger inserting an
    orphan child row. Every production statement succeeds; `tx.commit()` fails.
  - Both assert a Persistence error or 503 with `acknowledged:false`, no
    receipt, and unchanged commands, queue, events, conversation revision and
    projection. After the fault is removed, a same-ID retry is a fresh
    acceptance. There are no production hooks.
- T28 stale, incompatible, ahead and missing projection.
- Refusal to open with no mutation (`sqlite_schema`, journal mode and all rows
  compared).
- HTTP auth, origin, schema, size and media-type validation; spoofed
  `device_id`.
- A reply lost after a proven 201 commit (a test-only outer layer), followed by
  a 200 replay with an equal receipt.
- Dropped-connection non-duplication; concurrent HTTP clients; restart
  replay; 503 without acknowledgement; non-loopback bind refused.

## Sol review fixes (regression tests written first, not run)

Items 1-3 are Sol's P2 findings, fixed in pass 2. Item 4 is a further Sol
correction, fixed in pass 3.

1. **Open guard.** `Store::open` previously ran DDL before rejecting a database.
   Validation now happens before any write (`open_guard.rs`).
2. **Identity before kind.** An accepted ID retried as steer or interrupt is now
   a 409 conflict, not a 422. A new unsupported ID is still a 422 and is never
   queued. A cross-device identical retry replays with the first origin.
3. **Lost-reply test.** It now proves the original 201 commit before the retry
   and requires a 200 replay with an exactly equal receipt. The weaker
   dropped-socket test only asserts non-duplication.
4. **Failure-point naming.** The statement-abort tests no longer claim to test
   a COMMIT failure. A real deferred-FK COMMIT-failure test was added at the
   store and HTTP layers. `http_boundary.rs` was split with no behavior change.

## Limits and remaining gates (not passed)

- **Current build blocker:**
  - The user approved the temporary-cache build, and the exact command ran
    once on `8a0421d`. It exited 101 before compiling, with an OS filesystem
    EPERM creating Cargo's registry cache directory inside the requested
    CARGO_HOME.
  - The root cause is unresolved, and the build is stopped pending a
    parent/user disposition ([build-attempt-8a0421d.md](build-attempt-8a0421d.md)).
  - 0 compiled, 0 tests executed (37 `#[test]` attributes exist, none ran),
    Clippy not run.
  - Compile fixes are still likely; the source was reviewed by hand only. One
    assertion (the COMMIT-failure message contains `FOREIGN KEY`) depends on
    rusqlite's error text.
- The original source was written before its tests. No red/green sequence is
  claimed.
- No CORS preflight. Only raw or same-origin clients work, so cross-origin
  Vite/mobile browser use is pending. This is **not** a usable two-browser slice.
- `update_defaults` is library-only and not journaled. Before multi-device
  settings use it needs events plus revision, binding and capability checks.
  Queued snapshots remain immutable regardless.
- Model and policy overrides are only syntax-checked. Native integration must
  validate and restrict them against capabilities and live security before any
  dispatch.
- Steer and interrupt are explicitly unsupported. There is no dispatch, owner
  claiming, native adapter or provider call. Unknown-outcome, no-automatic-resend
  and single-owner contracts are untouched for later tickets.
- T45 here covers only an intake statement abort and a COMMIT failure, both
  written and neither run. Full T45 (disk full, and safe failure while a
  provider is running) stays `not_run`. T08 here covers only intake ordering; there is no
  active native turn. T28 covers only the queue projection.
- Single-owner, loopback, in-memory tokens: no device enrolment, revocation
  persistence, TLS or public exposure.
- The M0/M0-05 freeze, Linux ARM64, live/native auth and ownership gates remain
  INCOMPLETE. Journal bookkeeping cannot prove exactly-once external effects.

## Rollback

Delete `crates/intake/` and revert the documentation and state edits from this
checkpoint. No other code depends on the crate; no migrations ran on real data.
