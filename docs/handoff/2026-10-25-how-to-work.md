# Handoff 1 of 2: how to work on Markhor with Zain

2026-10-25. Written by the orchestrating Claude (Opus 5.5) for whoever picks this up. Read this file, then
[the state file](2026-10-25-state.md), then `AGENTS.md` and `ENGINEERING.md`. The auto-memory in
`~/.claude/projects/-Users-zainzafar-projects-fun-markhor/memory/` holds the same rules in short form.

## What Markhor is

A personal, fast, reliable control plane and chat UI around native coding agents: Claude Code, Codex, OpenCode
and pi. One Rust server (`crates/server`, axum, SQLite in WAL mode, an append-only journal) per machine, one
adapter crate per agent (`crates/adapter-{claude,codex,opencode,pi,fake}`), a shared contract
(`crates/contract`), a React web app (`apps/web`), a Tauri 2 desktop shell (`apps/desktop`, outside the cargo
workspace) and a bench (`tools/bench`). It runs on Zain's VPS (Hetzner, Tailscale host `markhor`, the hub) and
his Mac; he uses it from desktop and phone. The goal is T3 Code and Zeron (zeron.sh, GPUI) feature parity
"minus the bloat", faster and with less memory. Reference checkouts, read-only: `~/explore/t3code`,
`~/explore/comet` (Zeron). `deesign` in `~/explore` is a different project; never touch other folders there.

## How Zain wants answers

- Yes/no first, plain simple English, answer then stop. Risks in one line. Extra findings as one offer line.
- They/them for anyone whose pronouns are unknown.
- He reads on his phone often (Remote Control): short tables beat long prose.
- He dislikes "slop" UI; take Zeron's feel (motion, details), not its design language.
- He wants product "meat" over more security hardening.
- Verify competitor claims in their source before saying "we have X they don't".

## Code rules (checked on every change)

- `AGENTS.md` and `ENGINEERING.md` win. 200 lines max per file, every file type. Kebab-case file names that
  carry the domain, Rust modules wired with `#[path]`. No utils/helpers/common modules.
- No `unwrap`/`expect` outside tests, no `any` or casts, explicit errors, no `let _ =`/`.ok()` dropping errors
  that matter, never turn a failure into a default.
- Comments only when removing them would let someone break a rule: `/* */`, lowercase, no full stop,
  8 words or fewer. Keep existing comments unless their code is gone.
- Tests first and seen failing; test names state the reason. Never weaken or delete an existing assertion.
- Schema changes only through migrations: `store-migrate.rs` step, fresh create in `store-open.rs`, an undo
  helper in `crates/server/tests/support` chained into the undo chain, a `store-migration-vNN.rs` test, and
  every latest-version assert bumped in every shape (grep `, NN)` and `(NN, true)` too). Main is at v24.
- `crates/contract` is the integrator's (the orchestrator). Builders may add to it additively with fixtures.
- pnpm. Commits end with the attribution line; Sonnet-built work has its own marker (see the state file).

## The pipeline for every feature (Zain's rule)

1. Spec first per wave (`docs/specs/`): behaviour only, T3 and Zeron sources cited file:line, edge cases,
   budgets with bench gates, their bugs to avoid. Zain answers open questions; record them in the index.
2. Our own design. Port self-contained pieces (parsers, algorithms, edge-case logic) from whichever of T3 or Zeron does it better, both MIT: credit the source file in the PR and keep our rules (Zain, 2026-10-26).
3. Performance pass against the budgets (new gate in `tools/bench`, run with `pnpm bench --quick --group …`).
4. Cost pass (CPU, memory, disk, agent tokens).
5. Re-read their code for gaps.
6. After merge, a Codex `gpt-6.1-sol` max-effort review in the background, focused on leaks, wasted work and
   real bugs. Findings go to `docs/debt.md` (counts, one line per P1, P1 = "fix before deploy").
7. Agent support exception: for adapters, read T3's and Zeron's adapter code FIRST for corner cases.
8. Each phase ends with a review + simplify pass over that phase's code.

## Who does what

- Claude builds features. Right now builders run on **Sonnet 5.5** to save Zain's quota (state file).
- Codex Sol does fixes and reviews, on its own branch, time-boxed (too big → stays in debt). Command shape:
  `codex exec -m gpt-6.1-sol -c model_reasoning_effort=max -s workspace-write
  -c sandbox_workspace_write.network_access=true -C <worktree> -o <report.md> "<brief>"` with env
  `CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true`. Reviews use `-s read-only`.
  Shared rules for Sol briefs: `…/scratchpad/sol-rules.txt` (session scratchpad; recreate from this list).
- Every Sol change gets a Claude quality review before merge. Sol's habits seen so far: deletes constraint
  comments, Capitalised comments with full stops, runtime `CREATE TABLE`, modules in the wrong domain, process
  files in the repo, bool-flag parameters, silent `.ok()`, logging content, removing a liveness check, and
  deleting crash-test assertions so tests pass vacuously. The reviewer must diff test assertions.
- Sol's sandbox denies `ps`, so ~25 process and kill -9 tests fail there; always rerun outside the sandbox
  with `--no-fail-fast`. Sol runs do not notify; poll for the report file with a background `until` loop.
- Do not use the Workflow tool unless Zain asks for one; use parallel `Agent` calls.

## Standing permissions and limits

- Push `main` when it is green after a set of work lands (no force-push, no other branches, no deploys).
- Live agent prompts only with Zain's OK each time (he approved the live checks and the wave 3 fork probes).
- No auth/security changes, no changes to his VPS or Mac setup, never read or copy credentials.
- Downloads need his OK. Playwright WebKit 27.2 is installed (`~/Library/Caches/ms-playwright/webkit-2370`).
- Clean worktrees, branches and stale builds as soon as their work merges, without asking; never one in use.

## Gotchas that cost time today

- Disk fills fast: each worktree's `target/` is 6–13 GB. Use `CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0`,
  delete `target/debug/incremental`, keep 4–5 builders at most, watch `df -h ~`.
- `cargo test` stops at the first failing test binary; use `--no-fail-fast` or counts lie.
- A background shell does not keep your `cd`; pass absolute paths. zsh does not word-split `$VAR` (use arrays
  in a bash script, or `xargs`). macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV'`.
- Crash tests used to leave `fake-*.sh` agents running (PPID 1, ignore SIGTERM); fixed today, but check
  `ps -axo ppid,command | awk '$1==1 && /fake-/'` after big runs.
- Several agents share `tools/bench` and `apps/web`; give each lane its own files (the wave 3 index has a
  lane table) and merge main into branches before hand-back. Schema numbers collide: whoever lands second
  renumbers.
- OpenCode's default model is refused upstream (Go model privacy setting) and pi reports a bad API key on
  this Mac: live checks for those two need Zain to fix his accounts first.
