# Owned processes

2026-11-10. Schema spec, v64 to v65. Debt line: "Owned processes" in `docs/debt.md`.

## Tables today

Three stores hold the same fact: a process group the server started, the start marker of its leader, and who
started it. Boot reads each one, stops what it lists, and forgets each one separately.

| Store | Columns | Written by | Forgotten |
| --- | --- | --- | --- |
| `terminal_groups` (v35) | `process_group`, `start_marker` | terminal open (`terminal-registry-end.rs`) | shell end, boot sweep |
| `shared_processes` (v26, rekeyed v43) | `process_group`, `start_marker`, `harness` | shared agent server note, agent updater | updater end, boot sweep |
| `script_runs.process_group` / `start_marker` (v17) | two nullable columns on the run row | script start, while the run is `running` | run finish (kept when `unknown`), boot sweep |

`run_processes` and `warm_processes` stay as they are: they carry a run or a parked chat, not just ownership.

## The one table

```sql
CREATE TABLE owned_processes (
    process_group INTEGER NOT NULL CHECK (process_group > 1),
    start_marker TEXT NOT NULL CHECK (start_marker <> ''),
    kind TEXT NOT NULL CHECK (kind IN ('terminal', 'shared', 'script')),
    owner TEXT CHECK ((kind = 'terminal') = (owner IS NULL)),
    PRIMARY KEY (process_group, start_marker)
) WITHOUT ROWID;
```

`owner` is the shared key (`codex`, `codex update`) for `shared`, the script run id for `script`, and NULL for
`terminal`. One row per process identity: a leader is one process, so one identity has one kind.

## Migration (v65)

One idempotent step, `add_owned_processes`, used by both the migration and a fresh database:

1. `CREATE TABLE IF NOT EXISTS owned_processes`.
2. If `shared_processes` exists, copy its rows as `shared`; then script run rows with both columns set as
   `script`; then `terminal_groups` rows as `terminal`. Each insert is `ON CONFLICT DO NOTHING`, so the stricter
   kinds (`shared`, `script` confirm the whole group is gone) win a clash.
3. Drop `shared_processes` and `terminal_groups`; drop `script_runs.process_group` and `script_runs.start_marker`.

Rows with an empty start marker are not copied: an empty marker never proves ownership, so the sweep would have
refused them anyway. The step runs inside the migration transaction, so a failure keeps v64 untouched.

Undo (test helper row 65): recreate the v64 tables and columns, copy rows back by kind, drop `owned_processes`.

## One sweep

`stop_leftover_processes` reads `run_processes`, `warm_processes` and `owned_processes` (three reads were five).
Each owned row maps to a label: `terminal shell`, `shared <key> server`, `script run`. `shared` and `script` rows
stop through `stop_script_group` (members confirmed gone); `terminal` rows through `stop_leftover`. A cleared
identity is forgotten with one delete on `owned_processes` plus the existing `run_processes` delete.

The other readers move to the same table:

- `interrupted_updates` lists `shared` rows whose owner is an update key.
- A script run's finish deletes its `script` row unless the status is `unknown`, in the same write.
- `mark_unknown` keeps the row, so a later boot still owns the group.

## Crash-safety invariants (must not weaken)

1. We never signal a process group we cannot prove we started: every stop still goes through `stop_leftover`,
   which signals only while the live leader's start marker equals the stored one.
2. A row is written before the server relies on owning the group, and deleted only after the group is confirmed
   gone (`Gone`, `Reused`, `Terminated`, `Killed`). `Orphaned` or an error keeps the row for the next boot.
3. Deletes match the full identity (group and marker), so a reused group id recorded by a newer server is kept.
4. A script row is written only while its run is `running`, in one statement, so a finished run never gains one.
5. Migration copies every provable row; nothing is dropped before its rows are copied, in one transaction.
