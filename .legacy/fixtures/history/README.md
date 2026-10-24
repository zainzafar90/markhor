# Seeded transcript fixtures

Synthetic, read-only M0-04 fixtures; not a production storage/API implementation.
Generate bulk data locally (ignored by Git):

```sh
python3 fixtures/history/generate.py --seed 4242
python3 -m unittest discover -s fixtures/history -p 'test_*.py'
pnpm --dir apps/web install --ignore-scripts --frozen-lockfile
pnpm --dir apps/web run build
python3 fixtures/history/serve.py --port 4175
```

The server binds **127.0.0.1 only**, serves the production bundle and read-only
SQLite fixture pages. No providers, credentials, native stores or private data.
Stop it after testing. It is not an authenticated application gateway.

F1: 1,000 messages / 5,000 events. F2: 50,000 messages / 250,000 events.
F3 retains F2 and adds four heavy messages / twenty events: 10,000 code lines,
20,000 diff lines, a 128,021-character single line and a separate 50,000,000-byte
output file (decimal MB). The file is referenced, never inlined in recent pages.
Unicode, incomplete fences/tools, errors, deleted artifacts and observed-compaction
markers are synthetic. Text lengths vary deterministically; no real transcript.

`manifest.json` records actual counts, bytes, seed and SHA-256 values. Full
regeneration into `/tmp/zenro-history-full-reproduction` matched all manifest
values on Python 3.14.7 / SQLite 3.53.4. Cross-version SQLite byte identity is not
promised; regenerate with recorded versions to compare file hashes. Generation
refuses to overwrite existing database/blob files; use a fresh directory.

Pages use an indexed integer block cursor (`WHERE seq < ? ORDER BY seq DESC
LIMIT 100`), never OFFSET or full-log replay. A page has <=100 blocks; blobs and
large code/diffs are metadata references. Line ranges contain <=40 lines and
<=512 characters per preview line. Full asset download deliberately retrieves
complete text; blob download streams from disk. Full-history search is absent.

Fixture-only `/fixture/page` scenarios `empty`, `error`, `loading` are selected
through the page URL query, e.g. `/?scenario=error`. These branches exist but were
not browser-verified before the coordinator requested a stop. They are not passes.

Tests cover deterministic small regeneration (including actual 50 MB blob),
bounded/non-overlapping pages, path/cursor rejection, numeric limits and full code
retrieval. Generated artifacts and Python bytecode stay ignored. The committed
manifest describes the full-size run, not the small test run.
