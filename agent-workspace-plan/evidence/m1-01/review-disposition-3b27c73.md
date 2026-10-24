# Disposition: Sol static P2 on 3b27c73 (open preflight could recover a hot journal)

**Attribution.** The finding comes from Sol's read-only static review of source
commit `3b27c73c99c0eac833db6a96672e8b82830bbde1` on clean `phase/m1` (stacked
on `27d8f912ac3b7b4adee1eb6e6d51ff8a84858d38`). The parent coordinator relayed
it to the builder in summary; no external review file was supplied, read or
archived. This disposition was written by native Claude builder session
`eb931c41-fef0-4d5c-b5cb-e4b30fc2fb37`, which is not Sol.

**Finding (as relayed).** `crates/intake/src/store/init.rs:18` opened an
existing database `READ_WRITE` before validating ownership and version. If a
hot rollback journal is present, SQLite can roll it back while merely
inspecting, which mutates a database that is then refused. The test
fingerprint helper also opened the database writable. Sol reasoned about this
statically; it was **not reproduced at runtime** by Sol, the coordinator or
the builder.

**Disposition: accepted and fixed in source. Written only, uncompiled.**

## Changed code

- `src/store/init.rs` (`validate_existing`):
  - The existing-file preflight now opens with `SQLITE_OPEN_READ_ONLY |
    SQLITE_OPEN_NO_MUTEX`, with no `READ_WRITE` and no `CREATE`.
  - If opening or inspecting fails, `Store::open` refuses with
    `IntakeError::Invalid("cannot safely inspect existing database read-only
    …")`. That includes SQLite reporting a hot journal it may not roll back on
    a read-only handle (`SQLITE_READONLY_ROLLBACK`, by static reading of
    SQLite's documented behavior, not observed).
  - There is no writable retry and no immutable or nolock URI. No journal is
    deleted, and no failure is suppressed.
  - Metadata refusals (foreign, newer schema, other environment) are
    unchanged.
  - `initialize` still re-checks the metadata under its `BEGIN IMMEDIATE` lock.

## Changed or added tests (written first; never compiled or executed)

- `tests/open_guard.rs`: the `fingerprint` helper now opens
  `SQLITE_OPEN_READ_ONLY` and is documented as valid only for clean fixtures.
  The existing newer-schema, foreign, other-environment and fresh-database
  tests remain.
- `tests/hot_journal.rs` (new):
  - `hot_rollback_journal_is_refused_byte_for_byte`. A child copy of the test
    binary, selected by a test-only environment variable, builds a fixture in
    a temporary directory:
    - It creates a synthetic rollback-journal-mode database with 200 rows of
      3000 bytes.
    - It sets `cache_size=2`, runs `BEGIN IMMEDIATE` and an `UPDATE` to force
      dirty pages to spill, then calls `process::exit(0)` without dropping
      the `Connection`.
  - The parent checks the fixture using raw bytes only:
    - the `-journal` file exists and is longer than 512 bytes;
    - its header starts with the rollback-journal magic `d9d505f920a163d7`;
    - the database file is non-empty.
  - The parent then calls `Store::open`, requires an `Invalid` refusal that
    mentions inspection, and checks that every file in the directory is
    byte-for-byte unchanged. No SQL observer touches the hot fixture.
  - `unreadable_non_sqlite_file_is_refused_byte_for_byte`: an 8 KiB non-SQLite
    file is refused and left unchanged.
- No production test hooks or new dependencies were added.

## Status and limits

- Nothing compiled or ran. The build/test cache approval is still pending, so
  the fixture's preconditions are also unverified.
- The claim that a read-only handle refuses instead of recovering comes from
  SQLite behavior read statically and is confirmed only when this test runs.
- For WAL-mode files, a read-only connection may still create or use SQLite's
  transient `-shm` index. The database and `-wal` contents are not written,
  but sidecar existence is not asserted unchanged for WAL fixtures (only
  rollback mode is fixtured here).
- No acceptance is claimed. T06/T07/T08/T28/T45 stay `not_run`. The M0/M0-05,
  Linux, native and auth gates and the cache-approval gate remain open.
