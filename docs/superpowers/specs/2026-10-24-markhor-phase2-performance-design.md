# Markhor phase 2: rendering and performance foundation

Status: **approved to build** (roadmap phase 2, 2026-10-24). Every *call* here is the integrator's.

## Why

Replies show raw Markdown today, and the speed numbers we have are narrow (one paint measurement, server-side
reads). Phase 2 makes replies readable, keeps rendering off the main thread, and measures what you actually feel
end to end: opening and scrolling huge chats, and five sessions streaming at once.

## Rendering pipeline (`apps/web`)

1. **The worker parses.** A Web Worker turns Markdown into a small serializable render tree:
   - parsing uses `mdast-util-from-markdown` with GFM (tables, task lists, strikethrough, autolinks);
   - code blocks are highlighted there with `lowlight`, limited to a common-language subset to keep the bundle small;
   - the tree is plain JSON, sent to the main thread.
2. **React draws the tree as elements.** **Never** `dangerouslySetInnerHTML`.
3. **First paint never waits on the worker.** A new or changed block renders as plain text right away, then swaps
   in the parsed tree when it arrives. Tree swaps must not move the scroll anchor.
4. **Cache.** Parsed trees are kept in a bounded LRU (about 16 MiB) keyed by content hash, so scrolling back,
   switching chats and reloads of the same page don't re-parse.
5. **Streaming.** Only the active block re-parses, throttled to one parse per 50 ms, and the newest result wins.
   Older blocks never re-render.

**Safety, enforced by tests:**
- raw HTML in Markdown shows as text;
- links are only `http`, `https` or `mailto`, open with `rel="noopener noreferrer"` and `target="_blank"`;
- **remote images are never loaded**: they show as a link labelled with their alt text (privacy);
- code blocks over 400 lines collapse behind "Show all";
- each code block has a Copy button;
- tool output stays monospace and unparsed.

## Benchmarks (`tools/bench`, rerunnable with `pnpm bench`)

Real `markhor serve` with the fake agent, driven by Playwright Chromium (a version at least two weeks old) on this
Mac. Each run writes JSON plus `docs/perf/<date>-<label>.md`.

| Scenario | What runs | Gate |
|---|---|---|
| S1 Open a huge chat | 50,000 messages, Markdown- and code-heavy; open cold and warm | warm switch p95 ≤ 100 ms; first page ≤ 100 blocks and ≤ 256 KiB |
| S2 Scroll | A scripted scroll through 2,000 rendered blocks | ≥ 55 FPS average; no long task > 50 ms in steady state |
| S3 Five sessions | 5 conversations streaming Markdown and code at 80 tokens/s for 5 minutes, 2 browser clients | viewed chat event → paint p95 ≤ 50 ms; server RSS ≤ 250 MiB; per-client heap ≤ 250 MiB, growth ≤ 16 MiB cache cap + 15% |
| S4 Switch and reconnect | 100 switch and reconnect cycles during S3 | heap ≤ 250 MiB, growth after warm-up ≤ 16 MiB cache cap + 15% |
| S5 Catch-up | One client offline 60 s during S3 | bytes fetched on reconnect proportional to missed events, not the whole chat |

**Inputs:**
- a seeded 50k fixture via a dev-only example binary in `crates/server/examples/` (never shipped);
- a fake-agent directive `[fake:stream=<seconds>@<tokens per s>]` that streams realistic seeded Markdown with code
  fences, lists and tables.

A gate that fails is reported with its number. It is never relaxed to pass.

**Gate change, 2026-10-24.** The first memory gate ("≤ 15% growth") measured the designed 16 MiB parse cache filling
a 4 MiB starting heap (4.0 → 7.6 MiB read as +87%), not a leak. It now matches the original budget: at most
250 MiB per tab, and growth bounded by the cache cap plus 15%. Anything beyond that means unbounded retention.
Raw before/after numbers stay in every report.
