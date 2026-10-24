# Long-chat performance contract

All numbers below are **proposed engineering budgets**, not measurements or promises. M0 establishes the baseline on the actual target hardware and records any justified adjustment. Changes cannot silently relax the product requirement that long history remain responsive.

## 1. Separate the sources of latency

Measure local rendering, local API/storage time, network round-trip time, provider startup, model time-to-first-token and tool execution independently. A fast renderer does not make a model generate faster. A remote request from Pakistan cannot meet a budget smaller than its measured network latency. Report p50/p95 and fixture/hardware/version, not a single cherry-picked demo.

## 2. Seeded workloads

| Fixture | Contents | Purpose |
|---|---|---|
| F1 | 1,000 messages, mixed Markdown/code/tools | Normal interaction baseline |
| F2 | 50,000 messages, 250,000 events, realistic length distribution | Long-chat pagination, search, projection and memory |
| F3 | F2 plus 50 MB output blob, very long code blocks and large diffs | Lazy payloads, block virtualization and safe truncation |
| F4 | Five streaming conversations with queued controls and approvals | Concurrent ingestion and UI responsiveness |
| F5 | Two clients, high latency, intermittent disconnects and event gaps | Mobile recovery and consistent snapshots |
| F6 | Sustained run with repeated switching, search, expansion and reconnect | Memory growth, WAL growth and subscription leaks |

Fixture data is generated deterministically from a seed and contains no real private transcript. Include Unicode, partial Markdown fences, enormous single lines, incomplete tool messages, deleted artifact references, errors and native compaction markers.

## 3. Initial budgets

| Operation | Proposed gate | Measurement boundary |
|---|---|---|
| Switch to a warmed cached conversation | p95 <=100 ms | Input event to first stable visible content; no remote fetch required |
| Read recent-message API page | p95 <=100 ms | Server-side time on target VPS under declared test load |
| Initial transcript response | <=100 blocks and <=256 KiB | Heavy output and attachments referenced, not inlined |
| Render a committed text update | p95 <=50 ms | Client receipt to visible update; excludes model/network delay |
| Desktop scrolling | >=55 FPS during defined scroll trace | User Mac, fixed fixture and viewport; inspect long frames |
| Historical text search | p95 <=300 ms server-side | Indexed F2 content, declared query set; not arbitrary unindexed blobs |
| Client memory growth | <=15% after 100 switch/reconnect cycles | After warm-up and idle stabilization, using consistent profiler |
| Desktop web client footprint | target <=250 MiB attributable app memory | Budget excludes other browser tabs and native agent processes |
| Mobile footprint | target <=150 MiB attributable app memory | Use observable platform tooling; do not claim unavailable precise heap metrics |
| Runtime overhead | target <=250 MiB at five idle sessions | Core/gateway/storage only; report bridges and agents separately |
| Catch-up | proportional to missed subscribed events | No full-transcript download after a brief disconnect |

One huge message must not bypass virtualization by making the entire message a single rendered element. Virtualize display blocks within messages, collapse tool output and page large diffs. Browser find-on-page is not a substitute for server-side full-history search.

## 4. UI data path

Keep normalized message blocks keyed by stable IDs. Update only the active block. Batch visual stream updates at a bounded cadence; persist semantic chunks independently. Parse incremental Markdown in a worker or off the hot rendering path. Retain a bounded cache of parsed blocks keyed by content version/hash. Pin scroll anchors when prepending history and preserve selection when streaming.

Only subscribe to full transcript detail for viewed conversations; sidebar subscribers receive compact status/summary projections. Other sessions can stream durably on the server without forcing every client to process every token.

Use cursor pagination and indexed ranges, not deep OFFSET scans. Do not load all 50,000 rows into a client store merely because the DOM is virtualized. Evict cold conversation detail while keeping small headers and navigation state. Lazy-load artifact renderers, diff syntax highlighting and terminal code.

## 5. Storage and projection path

Maintain versioned projections with a committed event watermark. Cold startup loads projection checkpoints and a tail, not every historical event. Invalidate incompatible projections safely and expose rebuild progress rather than blocking unrelated sessions. Bound SQLite read transactions and monitor WAL size/checkpoint delays [S14].

Persisted transcripts remain complete subject to explicit retention policy. Do not delete history as a performance optimization. Search indexes are derived; rebuilding them must not block command processing indefinitely.

## 6. Performance is a release test

PRs touching transcript rendering, event reducers, storage reads, diff output or subscription ownership rerun relevant fixtures. Attach raw profiler output and summarized results to `evidence/` once implementation exists. A test failure becomes a bug or a documented budget decision, not an unmentioned regression.

GPUI versus React is not settled by preference or reputation. The default is one shared React client. Reconsider a native client only when profiling demonstrates that necessary workloads cannot meet the budgets without unacceptable compromises. Preserve the engine protocol either way.
