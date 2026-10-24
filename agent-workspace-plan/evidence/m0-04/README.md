# M0-04 partial baseline checkpoint

2026-10-23 UTC; branch `feat/m0-04-history-baseline`, starting code HEAD
`2fe7b44` (M0-03 bounded review acceptance/P3 assertion). D26 separately permits
this offline history/render slice; it does not expand D24/D25 or pass M0-01/T01.
Coordinator requested immediate safe checkpoint before remaining UI verification
so native integration and reliable slow-network queuing can take priority.

## Implemented and actually observed

- Seed 4242 full F1-F3 generated; [manifest](../../../fixtures/history/manifest.json)
  records counts, bytes and hashes. F2 exactly 50,000 messages / 250,000 events.
  F3 adds four stress messages, 10k code lines, 20k diff lines, an enormous single
  line and a separate 50,000,000-byte blob. Generated bulk files are ignored.
- Full regeneration matched every count, byte size and SHA-256 hash. Two Python
  tests passed: repeatability, separate blob, bounded cursor pages, no overlap,
  allowlist/numeric rejection and complete code retrieval. Initial tests failed
  before generator/API existed; errors were preserved in the task execution log.
- Thin shared React UI with bounded pages/cache, block and intra-message line
  virtualization, explicit read-only composer, desktop/narrow-mobile layouts.
- Production bundle/type check and lint pass. Initial missing Vite CSS declarations,
  ES2023 type library and unused-import errors were fixed before browser checks.
- Browser CUA used only an isolated loopback tab, never personal tabs. User-agent
  reports Chrome 155.0.0.0; actual Mac is Apple M4 Pro, 24 GB, macOS 26.5.1,
  Darwin 25.5.0 arm64. Node 22.23.1, pnpm 10.27.0, Python 3.14.7, SQLite 3.53.4.
  Exact package pins: React/DOM 19.3.1, Vite 8.3.5, TypeScript 7.0.2,
  TanStack Query 5.104.5, Virtual 3.14.22. Browser UA is not a full build ID.

## Actual measurements (local fixture baseline only)

| Observation | Actual result / raw evidence |
|---|---|
| Cold F2, 1280x720/DPR2 | 100 loaded blocks; 9 mounted; 29,558-byte page; read 3.6 ms; first two-RAF stable sample 29 ms. [Raw](cold-f2.json) |
| Cold F3 | 100 loaded / 10 mounted; 29,400-byte page; read 4 ms; stable sample 21.2 ms. No full blob/asset requested at open. [Raw](cold-f3.json) |
| Five prepends | Anchor delta 0 px each, including two loads at the 400-block cap; 15 mounted in eviction cases. [Raw](prepend.json) |
| Code viewport boundary | At scrollTop879, lines36-49 all populated; 20 line rows mounted. [Raw](code-boundary.json) |
| Last six warmed switches | 9.8-14.6 ms, nearest-rank p50 12 ms / p95 14.6 ms; diagnostic small sample, not T25 pass. [All samples](warm-switches.json) |
| Desktop scroll | 3,001.7 ms sinusoidal trace; 361 RAF intervals; p50 8.3 ms, p95 10.2 ms, none >50 ms. RAF cadence, **not compositor FPS**. [Raw](desktop-scroll.json) |
| Narrow layout, 375x812/DPR2 | 100 loaded / 11 mounted; document width and scrollWidth375, no page overflow; both themes captured. [Raw](mobile-layout.json) |

Desktop [screenshot](desktop-dark.jpg), mobile [dark](mobile-dark.jpg) and
[light](mobile-light.jpg). Screenshots precede the final F3 exact-count label fix;
raw fixture counts and manifest were already correct. No further UI polish.
The first unmodified browser `Home` probes did not move scroll; actual native
scroll moved the viewport before eviction checks. No failed key action is counted
as an anchor/navigation pass.

Independent read-only review found two P2 gaps (constant-count window anchoring,
visible lines crossing a page boundary) and one P3 numeric overflow. All were fixed.
Reviewer confirmed source fixes and direct overflow/range arithmetic probes.
Writer then executed the browser eviction and line36-49 checks above.

## Honest remaining verification

T22/T24/T25 stay **not_run** for full acceptance. M0-04 remains in progress / safely
checkpointed. No production queue/session system or native lifecycle evidence.
Full copy/search, streaming committed-update latency, server indexed search,
physical phone/keyboard, F4-F6, 100-cycle leak test, heap/attributable memory,
compositor FPS, Lighthouse/CWV and target-VPS API budgets are unrun. Loading/error/
empty branches and mobile navigation exist but were not browser-verified before
stop. Final console audit and repeated diff/single-line expansion were not run.

Build reports upstream TanStack `use client` module-directive warnings under Vite
8/Rolldown; this is a client-only bundle, with no RSC boundary. They were not
suppressed; lint/type/build succeed. Browser-console-clean is not claimed.

No live provider prompts, credentials, billing/auth/security changes, remote host,
push or deployment occurred. Registry DNS and loopback bind failed in the default
sandbox; recognized npm fetch and loopback-only preview succeeded with authorized
escalation. No automatic approval rejection or uncertain mutation is outstanding.
Dependency install disabled lifecycle scripts. Original plan manifest is import
provenance, not a hash of evolving files. See [next native slice](../native-next.md).

Final typecheck/build/lint/format, plan checker, JSON/link/line-count and Git
whitespace checks passed after the last source edit. Generated bulk data, dist,
node_modules and bytecode were confirmed excluded from Git. Temporary fixture
servers on ports4173/4174/4175 were stopped after verifying their process commands;
only the owned fixture tab was closed and the viewport override reset.

API references consulted: [TanStack bounded infinite queries](https://tanstack.com/query/latest/docs/framework/react/guides/infinite-queries),
[Virtualizer](https://tanstack.com/virtual/latest/docs/api/virtualizer),
[Vite guide](https://vite.dev/guide/). These are API documentation, not borrowed
reference-product code or a claim of upstream runtime verification.
