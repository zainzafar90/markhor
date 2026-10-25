**NO-GO.** The merge has resource-bound failures, a browser-freezing regex path, incorrect completeness reporting, and unmet S26 gates.

Reviewed `git diff 745cd46^1 745cd46` against the supplied spec. The reviewed implementation remains unchanged on current main. **Confidence: 95%** in the findings below; runtime validation limits are listed at the end. No files changed.

1. **P1 — The stdout cap does not bound Git’s memory or worker concurrency.**  
   [project-search-run.rs:15](/Users/zainzafar/projects/fun/zenro/crates/server/src/project-search/project-search-run.rs:15), [project-search-args.rs:5](/Users/zainzafar/projects/fun/zenro/crates/server/src/project-search/project-search-args.rs:5).  
   A search admits arbitrary-sized files. Git loads each file into memory and buffers threaded output before Zenro’s capped reader receives it. A large generated file can therefore consume hundreds of MiB before the 2 MiB cutoff helps. Sixteen searches are admitted, each with Git’s default CPU-count workers or configured `grep.threads`. The semaphore bounds search processes, not their aggregate memory or threads. This follows [Git 2.50.1’s file loader](https://github.com/git/git/blob/v2.50.1/grep.c#L1833) and [threaded buffering](https://github.com/git/git/blob/v2.50.1/builtin/grep.c#L186).  
   **Fix:** enforce an explicit worker budget and bounded input-file handling, using the spec’s optional streaming `rg` fallback if necessary. Measure the whole process tree’s memory.

2. **P1 — Regex highlighting can freeze the browser outside every server timeout.**  
   [project-search-highlight.ts:21](/Users/zainzafar/projects/fun/zenro/apps/web/src/project-search/project-search-highlight.ts:21), [project-search-highlight.ts:38](/Users/zainzafar/projects/fun/zenro/apps/web/src/project-search/project-search-highlight.ts:38), [project-search-dialog.tsx:166](/Users/zainzafar/projects/fun/zenro/apps/web/src/project-search/project-search-dialog.tsx:166).  
   React synchronously executes the user’s regex against every preview. Searching for `(a+)+$` against a preview containing a long run of `a` followed by `!` causes catastrophic backtracking. It can happen immediately against retained results while editing the next query. `MAX_SPANS` only stops storing spans; its `continue` keeps matching. An independent JavaScript probe already took **154 ms for 25 characters**. The server’s five-second timeout cannot interrupt browser rendering. [V8 documents this failure mode](https://v8.dev/blog/non-backtracking-regexp).  
   **Fix:** return match ranges from the server, or isolate highlighting in a terminable worker with a deadline. Preserve the query/options belonging to each result set.

3. **P2 — The required 100k-file performance gate is failing.**  
   [project-search-run.rs:87](/Users/zainzafar/projects/fun/zenro/crates/server/src/project-search/project-search-run.rs:87), [2026-10-26-project-search.md:14](/Users/zainzafar/projects/fun/zenro/docs/perf/2026-10-26-project-search.md:14).  
   The committed benchmark reports common-query p95 **2,258.6 ms** against 400 ms and rare-query p95 **3,758.2 ms** against 250 ms. These are recorded measurements, not a fresh rerun. Every query starts Git, and `--untracked` uses a directory-discovery pass before searching; rare queries then scan the candidate contents. [Git’s directory-search implementation](https://github.com/git/git/blob/v2.50.1/builtin/grep.c#L727) confirms that discovery sequence.  
   **Fix:** benchmark the spec’s optional `rg` fallback with equivalent scope, cancellation and limits, then rerun the actual paint gates.

4. **P2 — The 256 KiB response cap is bypassable through JSON escaping.**  
   [project-search-parse.rs:113](/Users/zainzafar/projects/fun/zenro/crates/server/src/project-search/project-search-parse.rs:113), [project-search-routes.rs:30](/Users/zainzafar/projects/fun/zenro/crates/server/src/http/project-search-routes.rs:30).  
   The collector charges raw string bytes plus an estimated overhead. JSON expands quotes, backslashes and control characters, and file/envelope overhead is incompletely counted. A constructed, permitted set of 500 previews containing `X` plus 299 `U+0001` characters costs **162,175 estimated bytes** but serializes to **909,331 bytes**. It also stays below the raw-output cap.  
   **Fix:** account for actual JSON-escaped sizes, including the full envelope, or enforce a bounded serializer and trim results before returning them.

5. **P2 — Blocking setup and child waiting sit outside the five-second deadline.**  
   [git-capped.rs:56](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-capped.rs:56), [git-capped.rs:73](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-capped.rs:73), [git-capped.rs:87](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-capped.rs:87), [git-command.rs:82](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-command.rs:82).  
   Search calls the existing synchronous `dir.is_dir()` directly on a Tokio worker before starting the timer. A stalled filesystem can block that worker indefinitely. Path canonicalization also precedes the timer. After both pipes close, `child.wait()` is untimed; timeout cleanup’s `reap()` is untimed too. Thus five seconds is only a stream-reading deadline.  
   **Fix:** remove or offload synchronous filesystem setup, use one absolute deadline covering validation through child exit, and retain ownership of any child that requires asynchronous cleanup.

6. **P2 — Inherited Git configuration breaks searching and returned paths.**  
   [project-search-args.rs:5](/Users/zainzafar/projects/fun/zenro/crates/server/src/project-search/project-search-args.rs:5).  
   Read-only probes confirmed both cases:
   - `submodule.recurse=true` makes the command fail with `--untracked not supported with --recurse-submodules`.
   - `grep.fullName=true` returns repository-root-relative paths when the chat folder is a subdirectory. The viewer then resolves the wrong path beneath the chat folder.

   **Fix:** explicitly pass `--no-recurse-submodules` and `--no-full-name`. Both overrides were checked with read-only Git commands.

7. **P2 — Search and highlighting use incompatible matching rules.**  
   [project-search-args.rs:25](/Users/zainzafar/projects/fun/zenro/crates/server/src/project-search/project-search-args.rs:25), [git-command.rs:71](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-command.rs:71), [project-search-highlight.ts:17](/Users/zainzafar/projects/fun/zenro/apps/web/src/project-search/project-search-highlight.ts:17).  
   Git uses POSIX extended regexes under `LC_ALL=C`; the browser uses JavaScript regexes and `\b`. A probe confirmed that `[[:digit:]]{3}` matches `256` in Git but produces no JavaScript highlight. Another confirmed that case-insensitive `É` misses existing `é`, while lowercase `é` finds it. Highlights also use the currently typed options rather than the options that produced retained results.  
   **Fix:** define consistent case/word/regex semantics, preserve result-query options, and derive highlight ranges from the authoritative matcher.

8. **P2 — Matches beyond 64 KiB produce previews without the match.**  
   [git-capped-lines.rs:29](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-capped-lines.rs:29), [project-search-parse.rs:61](/Users/zainzafar/projects/fun/zenro/crates/server/src/project-search/project-search-parse.rs:61).  
   The reader retains only each record’s first 64 KiB. If Git reports a match at column 70,001, its text has already been discarded before `display_text` tries to cut around that column. The resulting hit contains unrelated prefix text and can still be reported complete.  
   **Fix:** retain a bounded window around the reported match while consuming the line, or explicitly report unsupported/truncated previews.

9. **P2 — Newlines in filenames corrupt result paths.**  
   [git-capped-lines.rs:22](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-capped-lines.rs:22), [project-search-parse.rs:25](/Users/zainzafar/projects/fun/zenro/crates/server/src/project-search/project-search-parse.rs:25).  
   Git’s NUL-separated filename can legally contain a newline, but the reader splits on newlines first. A file named `actual\nother.txt` becomes a result for `other.txt`. Clicking it can open another file or fail. The in-memory framing check reproduced this corruption.  
   **Fix:** parse the NUL-delimited header fields before recognizing the content newline, then validate returned relative paths.

10. **P2 — The 200-match Git limit silently produces false totals.**  
    [project-search-args.rs:12](/Users/zainzafar/projects/fun/zenro/crates/server/src/project-search/project-search-args.rs:12), [project-search-parse.rs:98](/Users/zainzafar/projects/fun/zenro/crates/server/src/project-search/project-search-parse.rs:98), [project-search-run.rs:100](/Users/zainzafar/projects/fun/zenro/crates/server/src/project-search/project-search-run.rs:100).  
    A file with 1,000 matching lines returns 20 displayed hits and `more=180`, with both `capped=false` and `partial=false`. Git’s successful exit conceals the remaining matches.  
    **Fix:** fetch a sentinel match beyond the per-file limit and report truncation/lower-bound counts explicitly.

11. **P2 — An empty partial search is presented as a definitive negative.**  
    [project-search-model.ts:92](/Users/zainzafar/projects/fun/zenro/apps/web/src/project-search/project-search-model.ts:92).  
    When timeout or byte truncation happens before a complete record is collected, the server returns `partial=true` with no files. The UI displays “No matches” without the partial warning because it handles the empty result before inspecting completeness.  
    **Fix:** prioritize `partial` when constructing empty-state copy and explain that the search stopped before completion.

12. **P2 — Reaching exactly 2 MiB does not stop Git.**  
    [git-capped.rs:155](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-capped.rs:155), [git-capped.rs:165](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-capped.rs:165).  
    The kill condition is `take < count`, so it requires output beyond the limit. If Git emits exactly 2 MiB and continues scanning silently, Zenro awaits another read and lets it run until timeout. Processed output remains bounded, but the promised stop-at-cap behavior fails.  
    **Fix:** stop when `total >= max_bytes`, without requiring another byte.

13. **P2 — S26 can falsely certify cancellation and does not measure the required UI gate.**  
    [scenario-project-search.ts:85](/Users/zainzafar/projects/fun/zenro/tools/bench/src/scenario-project-search.ts:85), [scenario-project-search.ts:107](/Users/zainzafar/projects/fun/zenro/tools/bench/src/scenario-project-search.ts:107), [bench-project-search.ts:30](/Users/zainzafar/projects/fun/zenro/tools/bench/src/bench-project-search.ts:30).  
    Cancellation happens 15 ms after starting `fetch`, without proving Git started. Every `pgrep` error becomes zero survivors, and only immediate children are counted. The same server-only results are assigned to browser lanes; no browser typing, debounce, highlighting or first paint is measured. “Cold” follows freshly written files without cache eviction. The common-query bucket also mixes broad common queries with file-specific queries.  
    **Fix:** wait for an observed child before cancelling, fail observation errors, inspect the process group, and add separate browser, warm/cold, broad/rare and peer-proxy cancellation checks.

14. **P3 — Six cached entries do not provide a byte bound for saved searches.**  
    [project-search-store.ts:137](/Users/zainzafar/projects/fun/zenro/apps/web/src/project-search/project-search-store.ts:137), [use-project-search.ts:32](/Users/zainzafar/projects/fun/zenro/apps/web/src/project-search/use-project-search.ts:32), [project-search-saved.ts:17](/Users/zainzafar/projects/fun/zenro/apps/web/src/project-search/project-search-saved.ts:17).  
    Raw input is published and saved before validation rejects it. Pasting a large invalid query, or an enormous `in:` token followed by a short query, retains that string in the cache. Repeating across six chats retains six large inputs despite the entry-count limit.  
    **Fix:** bound raw input and filter lengths before caching, and evict by bytes as well as entry count.

The ordinary injection boundary is sound in the inspected flow: there is no shell; the query follows `-e`; flags come from booleans; paths follow `--`; `in:` becomes a literal pathspec after relative-path and canonical-containment checks. A read-only probe searched `$(touch pwned)` literally. I found no straightforward command-injection or stable-filesystem `in:` escape.

Cancellation also has a real owner: [Running::drop](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-capped.rs:40) signals the process group, and timeout/cap paths kill then reap. I found no ordinary future-drop path that deliberately leaves Git running. The deadline and verification weaknesses above prevent a stronger cleanup guarantee.

Memory accounting from the source is:

- **Per active server search:** a 16 KiB read buffer, up to 64 KiB retained record prefix, 4 KiB retained stderr, the collector’s 240,000-byte payload estimate, plus temporary copies, allocations and JSON serialization. Git’s memory is additional and unbounded by these numbers.
- **Per normal cached result set:** at most 500 displayed hits and approximately 240,000 budgeted payload bytes, plus object/array/string overhead. Six such payloads total roughly **1.37 MiB in UTF-8**, or up to roughly **2.75 MiB of UTF-16 string storage**, before overhead. These are calculated payload figures, not measured heap ceilings; finding 14 covers unbounded saved input.

The reference checkouts show how search work is reused:

- **T3, `e9d61252`:** content searches select a dedicated [content index](/Users/zainzafar/explore/t3code/apps/server/src/workspace/WorkspaceEntries.ts:279). Its native finder enables content indexing, disables mmap warm-up, and is retained through a [15-minute idle TTL](/Users/zainzafar/explore/t3code/apps/server/src/workspace/WorkspaceSearchIndex.ts:554). Searches use cursor pagination, per-file limits and a [250 ms supplied budget](/Users/zainzafar/explore/t3code/apps/server/src/workspace/WorkspaceSearchIndex.ts:479). The 25,000 constant caps listing output; it is **not an index-memory ceiling**. Native grep is called synchronously through `Effect.try`.
- **Zeron, `4443e6b`:** reuses a watched path index per canonical root, with [seven live indexes, 15-minute idle eviction and a 16 MiB content cache per index](/Users/zainzafar/explore/comet/crates/engine/src/workspace_search.rs:33). It disables content indexing and mmap warm-up, performs native grep over indexed candidates, and explicitly enforces a [two-second budget even before matches](/Users/zainzafar/explore/comet/crates/engine/src/workspace_search.rs:342). [Blocking work runs off Tokio workers](/Users/zainzafar/explore/comet/crates/engine/src/workspace_files.rs:483). Its recorded paths-only measurements cover **27.7k files**, with content medians of **1.1–21 ms** and total RSS reaching **91.7 MB** after queries. The 16 MiB cache is only one component of that memory. [Measurement source](/Users/zainzafar/explore/comet/docs/performance-workspace-search.md:125).
- **`fff-search` 0.11:** exposes file-size limits, cancellation, match ranges and continuation. Its native page limit is soft: finishing a file can exceed it by `max_matches_per_file − 1`; callers must enforce their response cap. Its timeout enforcement before the first match defaults off, which Zeron explicitly overrides. [Pinned source](https://github.com/dmtrKovalenko/fff/blob/v0.11.0/crates/fff-core/src/grep/types.rs#L94).

Neither inspected reference establishes a fresh 100k-file result here. Their architectural advantage is amortized discovery and retained native state, with explicit memory, watcher and eviction costs.

Verification included source tracing, read-only Git probes, independent JSON/framing calculations and a bounded JavaScript regex probe. Cargo/web suites, browser interaction tests, fresh S26 runs, process-tree RSS, timeout/orphan reproductions, symlink-race tests and peer-proxy cancellation were **not run** in this read-only environment.

🟢 Read-only review complete; merge remains NO-GO.
