# What to keep from the first attempt

The old code is gone from the tree (still in git history before commit `035011b`). These lessons still apply.

## Keep (ideas, not code)

- **Command intake contract** (`crates/intake`): the client picks the command ID. Resolve
  identity before checking kind or revision. Hash only the submitted intent. Keep
  the receipt immutable and the status mutable. Never acknowledge before commit.
- **Queue-next is an append.** Don't require an exact revision match; save that for edits.
- **Steer, queue-next and interrupt are three different commands.** Never let one fall back to another.
- **SQLite:** check an existing database before any write. `IF NOT EXISTS` DDL and
  `PRAGMA journal_mode` both change the file. Inspect with a read-only handle.
- **Processes:** a group leader can exit while its children keep running, so clean up
  the whole process group. EPERM means "unverified", not "gone".
- **Native identity comes from the harness's stdout only**, never from logs or debug output.
- **Unknown outcome is its own state.** After an uncertain dispatch, show it; never auto-resend.
- **Long chats:** page the history *and* virtualize the blocks. Measure bytes loaded, not just DOM size.
- **Fake provider with crash barriers** (`fixtures/fake-provider`): a good way to test
  receive vs persist vs terminal without live prompts.

## Drop

- Browser-side durability (`apps/web/src/intake/pending-store.ts` and friends). The
  server owns the queue; the client needs drafts and a retry with the same ID, nothing more.
- Per-fix evidence files, hashes and re-review loops for single-user loopback edge cases.
