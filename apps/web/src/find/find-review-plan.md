# Find P1 correction plan

Scope: findings 1–6 in `docs/research/2026-10-25-find-minimap-review-codex.md`.
Keep changes in find and transcript navigation, including their transport and reader cancellation boundaries.
No network services, live agents, credentials, commits, branch changes, new dependencies or contract changes.

- [x] 1. Reproduce superseded fetch/retry and SQLite work; cancel requests and bound active reads.
      Test find through the fake HTTP transport and real temporary SQLite store.
- [x] 2. Reproduce out-of-order jump completion; fence reveal by current query and target.
      Distinguish applied, superseded, failed and authoritatively missing loads.
- [x] 3. Reproduce byte-budget truncation before the target; page to the target before publishing.
      Test the real transcript store with bounded pages, including missing and failed cases.
- [x] 4. Reproduce an initially mounted find-target tool staying closed; initialize its expansion.
      Test the component's expansion hook through React rendering and stepping away.
- [x] 5. Reproduce count-only notifications restarting finished centering; remember handled targets.
      Test scroll effects after successful centering, new navigation and streaming updates.
- [x] 6. Reproduce zero-to-one streamed matches and disappearing current occurrences; rebase selection.
      Test counts and Enter navigation without automatic scrolling during recount.
- [x] Review every diff; keep files at most 200 lines and comments within repository rules.
- [x] Run Rust formatting, workspace Clippy and workspace tests offline with debug/incremental disabled.
- [x] Run web typecheck, lint, format check, tests and production build.
- [x] Record check counts, residual device/runtime checks and S13/S14 evidence.

Budgets stay as specified: 100 blocks / 256 KiB per page, first find response below 64 KiB,
50k-message S13 latency and streaming gates, visible-row-only painting, no per-token strip renders,
S14 400 nodes / 1 MiB heap / latency gates. No budget or benchmark changes.

## Review

All six findings reproduced before their fixes. The change adds 23 passing regressions:
19 web tests and four SQLite/HTTP reader tests. Coverage includes byte-limited pages, query
changes, out-of-order completions, initial tool expansion, centering and streaming selection.
Reader checks cover cancellation, HTTP disconnect, ten-second expiry and four-reader admission.

Final required checks:

- Rust format check and workspace Clippy with warnings denied: passed.
- Workspace tests, continued with `--no-fail-fast`: 989 passed, 25 failed, three ignored,
  across 124 targets. Nine failing targets concern process identity, crash recovery and warm
  ownership: the sandbox denies `ps`, preventing process-group recording. No failing test was
  changed or skipped. Find, timeline and history paging harness tests passed (nine tests).
- Web typecheck, lint and format check: passed.
- Web tests: 877 passed, zero failures or skips. Production build: passed, with 15 TanStack
  module-directive warnings. No dependency, lint or format rule was weakened.
- `wc -l`: 30 touched files, maximum 198 lines. Diff whitespace check: passed.

Chromium launch failed under the macOS sandbox (MachPortRendezvousServer permission denied).
No connected browser is available. Budgets and benchmark sources are unchanged.
No live agent validation is needed. The temporary dev servers were stopped.

## Remaining verification

- [ ] Rerun workspace tests where process markers and process groups are available.
- [ ] Run the release S13/S14 bench and browser interaction checks outside the browser sandbox.
- [ ] Check the find interactions on a real phone and WebKit shell.
