# GPUI spike: numbers, license audit, decision

Date: 2026-10-24. Spec: `docs/superpowers/specs/2026-10-24-markhor-phase3-desktop-ux-design.md` section 6.

## Verdict

**Do not build the GPUI desktop client.** It misses both triggers in the decision rule:

- Cold start is not 3x faster. Client-only time (spawn to first paint, minus the page fetch) is 149 ms for GPUI and
  92 ms for the web page. GPUI is slower here.
- The web does not drop frames. Headed Chromium scrolls at a steady 120 fps with 0.0% late frames. GPUI scrolls at
  118 fps with 1.6% late frames.

GPUI's one clear win is memory: about 90 MiB resident against about 346 MiB for the Chromium process tree. That is not
in the decision rule and does not change the call. The phone keeps the web UI either way.

## Setup

- Apple M4 Pro, 24 GiB, macOS 26.5.1, built-in 120 Hz Liquid Retina XDR display.
- GPUI from `zed-industries/zed` tag `v1.23.2` (`gpui` 0.2.2), release build, stripped binary 7.7 MB.
- One `markhor serve --harness fake` on the 50k-message seed fixture, shared by both clients. Same token, same API.
- The spike renders the newest 100 blocks as Markdown with code, scrolls, switches between two chats and streams.
- Scripts: `spikes/gpui-client/measure/spike-measure.py` (runs), `spike-report.py` (summary),
  `web-compare.ts` (web side, reuses `tools/bench`), `spike-licenses.py` (license tally).
- Raw results: `2026-10-24-gpui-audit-results.json` beside this file. Summary command:
  `python3 spikes/gpui-client/measure/spike-report.py docs/research/2026-10-24-gpui-audit-results.json 120`.
- Frame stats skip the first 30 frames. Switch stats skip the first 10 switches.

## Results (median across runs; p95 across runs in brackets)

| Measure | GPUI spike | Web (Chromium) | Runs |
| --- | --- | --- | --- |
| Cold open, warm server: spawn or nav to first paint | 648 ms [3152] | 147 ms [2078] | 7 |
| Same, minus newest-page fetch (client only) | 149 ms [198] | 92 ms [172] | 7 |
| Newest-page fetch inside that cold open | 472 ms [2995] | 56 ms [1906] | 7 |
| Cold open, fresh server per run: spawn to first paint | 304 ms [7561] | not run | 5 |
| GPUI window open (main to window) | 58 ms | n/a | 7 |
| Warm switch p95 per run | 10.3 ms [16.4] | see note | 5 |
| Scroll fps | 118.4 | 120.0 | 5 |
| Scroll frame p95 / p99 / max | 10.0 / 15.9 / 17.2 ms | 10.2 / 10.4 / 10.5 ms | 5 |
| Scroll late frames (over 1.5x budget) | 1.6% | 0.0% | 5 |
| Stream fps (one chat, 60 s at 80 events/s) | 118.9 | not run | 5 |
| Stream frame p95 / p99 | 9.0 / 12.4 ms | not run | 5 |
| Stream event to paint p50 / p95 | 12.8 / 16.5 ms | see note | 5 |
| Resident memory, max | 92 MiB scroll, 89 MiB stream | 346 MiB browser tree, 3.1 MiB JS heap | 5 / 7 |

Notes:

- Web cold open is a new page in an already-running Chromium. Browser launch is not counted. GPUI cold open includes
  process spawn, so the client-only row is the fair comparison.
- GPUI scroll covered about 660,000 px over 2,200 loaded blocks per run. Web scroll loaded 2,100 blocks.
- The web side of switch and stream was not re-run in this harness. The phase 3 bench on the same machine gives web
  warm switch p95 6.7 ms (S7) and event to paint p95 16.1 / 19.9 ms for two clients (S3). GPUI does not beat either
  clearly.
- Fetch times swing widely (80 ms to 3 s) on the first reads from cold pooled readers. That is server-side and hits
  both clients.

### Slow newest page: already fixed

The slow cold-open fetches come from the `queued_below` slow-page bug in the server's newest-page query. It was fixed in
`7c39b38` ("newest page finds queued messages from the queued index"): the phase 3 bench S6 cold open without snapshot
went from 2043 ms to 58 ms. This branch does not contain `7c39b38`, so the fetch rows and the fresh-server cold
numbers above predate the fix. The client-only rows are not affected, and they decide the cold-start question.

## License audit

### GPUI and its dependency tree

- GPUI and the Zed crates it pulls in (`gpui`, `gpui_platform`, `gpui_macos`, `sum_tree`, `refineable`, `scheduler`,
  `collections`, `http_client`, `zlog`, `ztracing` and the rest from the Zed repo): **Apache-2.0**. Shipping needs the
  Apache-2.0 license text and any upstream NOTICE.
- The macOS build graph has 417 packages. Almost all are MIT, Apache-2.0, or dual MIT/Apache-2.0. The others: Unicode-3.0
  (18, ICU), BSD-3-Clause (8), BSD-2-Clause (4), Zlib (2), ISC (1), bzip2-1.0.6 (1), BSL-1.0 and CC0 options.
- Copyleft: two MPL-2.0 crates.
  - `cbindgen` 0.28.0: build-time tool only, not linked into the binary. No obligation for shipped code.
  - `option-ext` 0.2.0: linked (via `dirs-sys`). MPL-2.0 is file-level copyleft: fine to ship unmodified, with its source
    made available; changes to its files would have to be shared.
- No GPL, LGPL or AGPL anywhere in the graph.

### Zeron-derived crates in deesign

deesign (`~/explore/deesign`) carries its `crates/*` from Zeron, MIT, Copyright (c) 2026 Wing (`LICENSE`,
`NOTICE.md`). Candidates a GPUI client would reuse:

| Crate | Use | License | Obligation |
| --- | --- | --- | --- |
| `zeron-markdown` | block Markdown model with append-incremental reparse | MIT | keep copyright and MIT text |
| `zeron-syntax` | tree-sitter highlighting | MIT | as above, plus the tree-sitter grammar notices in deesign's `THIRD_PARTY_NOTICES.md` (all MIT or MIT-compatible) |
| `zeron-theme` | palettes | MIT | as above, plus the VS Code, Catppuccin and Tokyo Night MIT notices it lists |
| `zeron-harness` | Claude and Codex control requests | MIT | already adapted into markhor's adapters, see `crates/adapter-*/NOTICE.md` |

deesign's editor layer also uses the `zeronsh/gpui-component` fork (`gpui-base`, Apache-2.0), `mermaid-rs-renderer`
(MIT) and Ropey (MIT). Each would need its notice if reused.

Markhor already follows the right pattern: each crate that adapts Zeron code carries a `NOTICE.md` naming the source files
and the MIT text. Any further reuse would do the same. Nothing found blocks reuse.

The spike itself reuses no Zeron code and is `UNLICENSED`, unpublished, and excluded from the main workspace.
