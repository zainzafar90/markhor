# Markhor repository entry point

Read these before working:
1. [ENGINEERING.md](ENGINEERING.md): code rules. They override everything else.
2. [README.md](README.md): what exists and how to run and check it.
3. [DOMAIN.md](DOMAIN.md) and [GLOSSARY.md](GLOSSARY.md): the model, the rules that must not break, and the words.
4. The contract in `crates/contract` and `docs/superpowers/specs/` (wave 1, runtime and v2). Only the integrator
   changes `crates/contract`; a piece that needs a change asks.

## Safety

- Native agents only: Claude Code, Codex, OpenCode, pi, Cursor and ACP agents. Preserve their native login, billing,
  permissions and sessions.
- Commit locally on `main` (the old plan lives on `legacy-plan`). Don't push, deploy, buy anything, read or copy
  credentials, run live agent prompts, or change auth or security settings without Zain's explicit OK.
- Never claim a check passed without running it. Say what wasn't verified.
- Anything deferred goes in [docs/debt.md](docs/debt.md) right away.

## How features are built

1. Spec first, in `docs/specs/`: behaviour, edge cases and budgets with bench gates.
2. Our own design. When T3 Code or Zeron (both MIT) already solve a self-contained piece better (a parser, an
   algorithm, edge-case logic), port it, keep our rules, and credit the source file in a licence header plus
   `THIRD_PARTY_NOTICES.md` or the crate's `NOTICE.md`. For adapters, read their adapter code first for corner cases.
3. A performance pass against the budgets (`tools/bench`), then a cost pass: CPU, memory, disk and agent tokens.
4. After merge, an independent review. Findings go to `docs/debt.md`.

When reviewing delegated code, diff the test assertions: none deleted or weakened. Also check that constraint
comments survive, no error is dropped with `.ok()` or `let _ =`, there are no bool-flag parameters, no runtime
`CREATE TABLE`, and each module sits in its domain.

## Schema changes

Only through migrations: a step in `crates/server/src/store/store-migrate*.rs`, the fresh create in
`store-open-ddl.rs`, an undo helper in `crates/server/tests/support/test-schema-undo-*.rs` chained into the undo
chain, a `crates/server/tests/store-migration-vNN.rs` test, and every latest-version assert bumped (grep `, NN)` and
`(NN, true)`). If two branches add a version, whoever lands second renumbers.

## Gotchas

- Share one `CARGO_TARGET_DIR` across worktrees and set `CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0`: each
  worktree's own `target/` takes 6 to 13 GB.
- `cargo test` stops at the first failing test binary. Use `--no-fail-fast`, or the counts lie.
- After big test runs, check for leftover fake agents: `ps -axo ppid,command | awk '$1==1 && /fake-/'`.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV'`. zsh does not word-split `$VAR`.
