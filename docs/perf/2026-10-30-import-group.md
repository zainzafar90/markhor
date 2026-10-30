# Import group: stale desktop counter

The timeout was a bench bug. Base commit: `d9385e82`, Linux arm64 VPS, Playwright Chromium
156.0.8078.4. No app or Rust changes were needed.

## Evidence

The original group reproduced with its own `--group import --engine chromium` options, a fresh
temporary fake server on `127.0.0.1:0`, and temporary fixture data. At the 30-second timeout:

```json
{
  "count": "98 of 100",
  "heading": "Plan98 of 100",
  "expanded": "true",
  "rows": 3,
  "connection": "connected",
  "assistant": ["Plan written."],
  "errors": []
}
```

The screenshot showed the completed fake turn and the plan with 97 earlier rows folded.
The bench waited for exactly `98/100`, which never appears in this desktop layout.

`git log -p -- apps/web/src/todo/todo-plan-head.tsx` identifies `91fc4042`
(`feat(web): desktop chat panel, header chips, composer chips, plan card`) as the intentional
change to `n of m`. Its `todo-panel.tsx` diff routes desktop rendering through that header and
keeps the slash counter on mobile. It is an ancestor of `5735571d`, explaining the older timeout.

## Fix and regression checks

S16 now waits for exactly `98 of 100`. Its 30-second timeout, snapshot sizes, trace method and
performance gates are unchanged. The new completion regression failed before the text fix:
1 failed, 2 passed. All six final focused tests pass, including missing and intermediate counters
and rejection of incomplete row coverage. They execute the serialized page callbacks in a VM.

Checking coverage exposed a second bench setup bug. After the first warm-up, opening the 97
earlier rows left the later fold closed. The next stream started with just 3 rendered items.
A runtime check reproduced `S16 expected 100 open rows throughout, saw 3` before fixing setup.
An additional unmeasured fake warm-up now opens the later fold too. The observer tracks the
minimum row count at counter changes, and rejects a measurement unless it remains 100.

## Three runs after the final source edit

```bash
cd tools/bench
LD_LIBRARY_PATH=/tmp/markhor-import-browser-deps/root/usr/lib/aarch64-linux-gnu \
FONTCONFIG_FILE=/tmp/markhor-import-fonts.conf \
pnpm bench --quick --group import --engine chromium --label import-fixed-1
```

The next two runs used labels `import-fixed-2` and `import-fixed-3`. Each started its own temporary
server and data, completed the group, and exited 1 for the measured S16 failures. All four S15
gates passed in each run. All three runs recorded 50 counter changes and retained 100 rows.

| Run | S16 p95, target ≤ 8 ms | Worst task | S16 long tasks, target none | Load / 16 cores |
| --- | --- | --- | --- | --- |
| [1](2026-10-30-import-fixed-1.md) | 45.6 ms, fail | 46.0 ms | 1, longest 53 ms, fail | 9.00, flagged noisy |
| [2](2026-10-30-import-fixed-2.md) | 25.3 ms, fail | 27.2 ms | 1, longest 58 ms, fail | 6.80 |
| [3](2026-10-30-import-fixed-3.md) | 27.0 ms, fail | 30.2 ms | 1, longest 55 ms, fail | 5.96 |

## Checks

Web typecheck, token drift check and all 4,387 tests passed. Bench typecheck, lint and all 181
tests passed, including the six new regressions. Both changed TypeScript files passed formatting.
Optional web lint passed with one existing warning. Full formatting failed on 2 unchanged web
files and 5 unchanged bench files; those baseline findings are listed in `docs/debt.md`.

## Environment and limits

The release server and examples build passed, as did the frozen web install and production build
and frozen bench install. Both pnpm installs used `--store-dir /tmp/markhor-import-pnpm-store`
because the default store was read-only. Chromium needed host libraries and fonts extracted
under `/tmp`, with the environment above; no system packages were installed.

WebKit is installed but cannot launch due to missing host libraries. WebKit, Safari and WKWebView
were not measured. The remaining S16 timing failures are recorded in `docs/debt.md`; their cause
was not investigated here. No live server, live agent prompts or user data directories were used.
