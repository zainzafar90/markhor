**NO-GO for `e61b997`: folder isolation is not guaranteed.** I reviewed the first-parent diff, both specs, T3 at `e9d61252`, and Zeron at `4443e6b`, read-only.

`main` advanced to `f825b8c` during the review. The findings below remain pinned to `e61b997`; the subsequently accepted lost-session policy is identified in finding 22.

1. **[P1] Claude can list and import another folder’s history.**  
   [session-list.rs:83](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/session-list.rs:83), [session-read.rs:15](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/session-read.rs:15).  
   Claude’s directory encoding collides: `/work/a-b` and `/work/a/b` both become `-work-a-b`. If the first 32 KiB contains no complete record with `cwd`—for example, a summary followed by a large image prompt—both folder checks accept the missing value. Import then reads the other folder’s messages. Import by ID searches all project directories, making the same omission dangerous without an encoding collision.  
   **Fix:** Require a verified canonical recorded folder before listing a usable row or importing. Unknown ownership must fail closed.

2. **[P2] Codex imports history from one native ID but resumes another.**  
   [session-list.rs:154](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/session-list.rs:154), [session-read.rs:26](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/session-read.rs:26).  
   A copied or renamed rollout whose filename ends in UUID A but whose `session_meta.payload.id` is B displays B’s history and persists A. Sending then resumes A, which can fail or open unrelated history. The metadata ID is parsed but never validated or used.  
   **Fix:** Establish one authoritative native ID from metadata and reject filename/request mismatches. T3 explicitly obtains Codex’s resumable ID from transcript metadata.

3. **[P2] Import can duplicate a Codex chat during its first startup.**  
   [import-write.rs:65](/Users/zainzafar/projects/fun/zenro/crates/server/src/import/import-write.rs:65), [store-schema-import.rs:11](/Users/zainzafar/projects/fun/zenro/crates/server/src/store/store-schema-import.rs:11).  
   Codex can write its first prompt under native ID S before the original Zenro chat durably records S. Import sees no owner and creates another chat. The original run subsequently records S too; uniqueness protects only `imported_sessions`, allowing both chats to resume S. The adapter queues `SessionStarted` and proceeds without awaiting that database write.  
   **Fix:** Give every native session a durable, exclusive owner shared by normal startup and import. Test their interleaving.

4. **[P2] UUID casing bypasses deduplication on macOS.**  
   [session-store.rs:88](/Users/zainzafar/projects/fun/zenro/crates/contract/src/session-store.rs:88), [import-session.rs:18](/Users/zainzafar/projects/fun/zenro/crates/server/src/import/import-session.rs:18), [import-write.rs:41](/Users/zainzafar/projects/fun/zenro/crates/server/src/import/import-write.rs:41).  
   Validation accepts uppercase UUIDs, but lookup and uniqueness compare the original strings. On a case-insensitive filesystem, an API request using uppercase finds the same Claude file while creating another database identity. I verified case-insensitive lookup here and reproduced two equivalent UUID imports in SQLite. The paste UI lowercases IDs; the server boundary does not.  
   **Fix:** Parse and normalize UUIDs before lookup, file access, comparison, and storage.

5. **[P2] Tail imports read the entire file, and timed-out readers survive.**  
   [Claude session-read.rs:29](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/session-read.rs:29), [Codex session-read.rs:37](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/session-read.rs:37), [import-source.rs:49](/Users/zainzafar/projects/fun/zenro/crates/server/src/import/import-source.rs:49).  
   Both readers scan from byte zero to EOF, including every byte of oversized lines. A multi-GB or continuously growing transcript has no total read budget. After ten seconds, dropping the `spawn_blocking` handle leaves the reader running; retries can accumulate more readers.  
   **Fix:** Read bounded head/tail windows, impose byte/record/deadline limits, and add bounded admission with cooperative cancellation. Retain admission permits until workers actually exit.

6. **[P2] The 5,000-file caps do not bound discovery memory or work.**  
   [session-dirs.rs:44](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/session-dirs.rs:44), [session-walk.rs:17](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/session-walk.rs:17).  
   Claude collects and stats all matching files before sorting and truncating. Codex materializes whole directories before applying its cap; directory traversal itself has no operation budget. A large directory therefore defeats the advertised limit before the first page is returned, and pagination repeats discovery.  
   **Fix:** Enforce enumeration and memory budgets during traversal, using bounded selection. T3 separately budgets discovery operations, metadata bytes, and records.

7. **[P2] A delayed GET overwrites a newer streamed to-do list indefinitely.**  
   [use-todo-list.ts:23](/Users/zainzafar/projects/fun/zenro/apps/web/src/todo/use-todo-list.ts:23), [use-todo-list.ts:43](/Users/zainzafar/projects/fun/zenro/apps/web/src/todo/use-todo-list.ts:43).  
   Sequence protection applies only to streamed updates. A GET started earlier can finish afterward and replace the newer cache value. With infinite stale time, the old list remains until another update or explicit invalidation. I reproduced cached sequence 20 being replaced by delayed sequence 10 using the installed query library.  
   **Fix:** Apply sequence ordering to both GET results and stream updates, or cancel the outstanding fetch before applying the stream update.

8. **[P2] Imported Claude tasks are missing when the first operation is TaskUpdate.**  
   [todo-tasks.rs:68](/Users/zainzafar/projects/fun/zenro/crates/server/src/todo/todo-tasks.rs:68), [import-write.rs:118](/Users/zainzafar/projects/fun/zenro/crates/server/src/import/import-write.rs:118).  
   Import stores text but does not initialize the shared task map. If the terminal already created tasks 1–3, a successful update of task 2 is discarded because task 2 is absent locally. A subsequent create shows only the new task, presenting an incomplete list.  
   **Fix:** Bootstrap the native task map before applying incremental events. T3’s first-event persisted-task read specifically handles this case.

9. **[P2] An empty native Claude TaskList leaves stale tasks visible.**  
   [todo-tasks.rs:131](/Users/zainzafar/projects/fun/zenro/crates/server/src/todo/todo-tasks.rs:131).  
   Claude’s `No tasks found` response produces zero parsed rows but returns `None`, so the previous list survives. The structured `tool_use_result` is also discarded by the adapter and cannot supply `{tasks: []}`.  
   **Fix:** Recognize the native empty response, preferably preserving and associating structured results with their matching tool calls.

10. **[P2] The 4 MiB line skip discards valid image-prompt text.**  
    [session-lines.rs:82](/Users/zainzafar/projects/fun/zenro/crates/contract/src/session-lines.rs:82), [session-read.rs:53](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/session-read.rs:53).  
    Claude stores text and image data in the same user record. An image taking that record over 4 MiB causes the whole record to disappear. A single-prompt session then fails as `Empty`; a longer session silently loses its first prompt.  
    **Fix:** Selectively retain text while skipping large image fields, with a retained-text cap. T3’s selective transcript reader preserves selected fields without materializing those payloads.

11. **[P2] Mixed-version Codex sessions lose older history.**  
    [session-read.rs:44](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/session-read.rs:44), [session-list.rs:139](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/session-list.rs:139).  
    Once any event-format user message exists, import chooses the entire event window and discards all item-only history. Resuming an older session with a newer CLI therefore loses its original prompt and earlier turns; listing can also derive the title from a later prompt.  
    **Fix:** Combine records chronologically and remove duplicate representations per turn, as T3 does, instead of choosing one format for the whole session.

12. **[P2] Codex’s creation-order cutoff hides recently resumed sessions and defeats ID lookup.**  
    [session-walk.rs:38](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/session-walk.rs:38), [session-read.rs:11](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/session-read.rs:11).  
    An old session resumed today remains under its original date path. After 5,000 newer-created files exist, discovery excludes it before sorting modification times. Entering its known ID also fails because exact lookup uses the same truncated set.  
    **Fix:** Separate exact-ID lookup from listing limits and select listing candidates by actual activity.

13. **[P2] Claude sessions created through another symlink alias disappear.**  
    [session-dirs.rs:35](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/session-dirs.rs:35).  
    A project registered at `/repo` cannot discover sessions stored under the encoding of `/alias → /repo`. Discovery rejects that directory name before reading its recorded folder, so canonical folder comparison never runs. The existing test covers the reverse direction only.  
    **Fix:** Discover recorded-folder identities through bounded metadata reads or an alias index, then compare canonical paths.

14. **[P2] Filesystem calls still block async workers outside the timeout.**  
    [import-source.rs:19](/Users/zainzafar/projects/fun/zenro/crates/server/src/import/import-source.rs:19), [import-status.rs:76](/Users/zainzafar/projects/fun/zenro/crates/server/src/import/import-status.rs:76).  
    Project canonicalization runs synchronously on the async list/import paths before `with_sessions`. Status polling likewise performs synchronous metadata access after its database await. A slow or stalled mount blocks Tokio workers without the advertised read timeout.  
    **Fix:** Move path resolution and status metadata access into bounded blocking work, including their deadlines.

15. **[P2] Import suppresses the terminal-active warning.**  
    [import-status.rs:31](/Users/zainzafar/projects/fun/zenro/crates/server/src/import/import-status.rs:31), [import-status.rs:48](/Users/zainzafar/projects/fun/zenro/crates/server/src/import/import-status.rs:48).  
    The predicate requires native mtime to be over five seconds after general chat activity. Import sets chat activity to now, so a terminal that wrote one second before import immediately reads inactive. Unrelated journal activity can suppress later warnings too.  
    **Fix:** Track actual native writes or an appropriate native-write baseline, rather than general chat activity.

16. **[P2] Terminal activity is not checked before each send, and dismissal persists across later activity.**  
    [use-import-status.ts:25](/Users/zainzafar/projects/fun/zenro/apps/web/src/import/use-import-status.ts:25), [import-banner.tsx:28](/Users/zainzafar/projects/fun/zenro/apps/web/src/import/import-banner.tsx:28).  
    A terminal can become active between polls and the next send proceeds without a fresh check. Once “Continue anyway” is clicked, the warning stays hidden for that mounted chat even after a different period of terminal activity.  
    **Fix:** Refresh activity before sending and scope dismissal to the particular send or observed activity revision.

17. **[P2] A late import reply overrides newer navigation.**  
    [use-session-import.ts:43](/Users/zainzafar/projects/fun/zenro/apps/web/src/import/use-session-import.ts:43), [import-session-dialog.tsx:33](/Users/zainzafar/projects/fun/zenro/apps/web/src/import/import-session-dialog.tsx:33).  
    Start an import, close the dialog, and open another chat or dialog. The old request still invokes `onImported`, closes the current dialog, and selects its old chat. There is no active-request or mounted-target check.  
    **Fix:** Guard navigation with a request generation and active dialog/project identity. T3’s `composerThreadImport` checks whether its target is still active after loading.

18. **[P2] A stray file in Codex’s date tree breaks the entire list.**  
    [session-walk.rs:38](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/session-walk.rs:38).  
    Every entry at the year/month levels is treated as a directory. A `.DS_Store` or another regular file causes `NotADirectory` to propagate, failing listing and ID lookup for all sessions.  
    **Fix:** Validate entry types and date-directory shapes before descending, isolating individual entry errors.

19. **[P2] Ordinary tool results reload full input blobs for to-do detection.**  
    [todo-record.rs:74](/Users/zainzafar/projects/fun/zenro/crates/server/src/todo/todo-record.rs:74).  
    Every successful Write/Bash/MCP result loads its complete stored input into a Rust string, then discards it after checking the tool name. Large unrelated inputs are therefore reread and allocated inside the serialized SQLite write transaction.  
    **Fix:** Restrict the SQL lookup to incremental task tools before selecting blob content. TaskList does not need its input.

20. **[P2] Each imported message can start another conversation-list request.**  
    [session-host.tsx:73](/Users/zainzafar/projects/fun/zenro/apps/web/src/app/session-host.tsx:73), [env-invalidation.ts:42](/Users/zainzafar/projects/fun/zenro/apps/web/src/environments/env-invalidation.ts:42).  
    Every `conversation.message_imported` event invalidates the conversation list. With cached data and an active observer, repeated invalidations restart fetching; the HTTP layer does not consume query cancellation. My focused probe started 201 requests for 201 import-message events.  
    **Fix:** Exclude message-import events from list invalidation and invalidate once per completed import, or coalesce the import batch.

21. **[P2] The expanded phone panel exceeds the visible-height budget.**  
    [todo-panel.css:84](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/todo-panel.css:84).  
    The body alone gets `40dvh`, with the header added afterward. It also ignores the app’s keyboard-adjusted `--app-height`. For an 812 px layout viewport with 420 px visible above the keyboard, the expanded panel can consume about 365 px before the composer and header.  
    **Fix:** Cap the entire panel against the keyboard-adjusted visible height, with its body shrinking and scrolling inside that cap.

22. **[P2, subsequently accepted policy] Missing imported sessions resume under a new ID.**  
    [import-write.rs:147](/Users/zainzafar/projects/fun/zenro/crates/server/src/import/import-write.rs:147), [Claude session-lost.rs:49](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/session-lost.rs:49), [Codex resume-lost.rs:70](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/resume-lost.rs:70).  
    At the reviewed commit, deleting the native session triggers ordinary fresh-start fallback, with a context-lost notice. The next prompt goes to another native ID, contrary to the supplied spec’s fail-and-stay-read-only requirement.  
    **Fix against the original spec:** Propagate a resume-required policy. **Current-head disposition:** `8ade0e5` and `f825b8c` explicitly accept fresh start with an imported-history warning, so this is no longer a current-head blocker; update the behavior spec to match that decision.

23. **[P3] Codex mistakes a complete prefix line for EOF.**  
    [session-lines.rs:18](/Users/zainzafar/projects/fun/zenro/crates/contract/src/session-lines.rs:18), [session-list.rs:122](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/session-list.rs:122).  
    If the first 32 KiB ends exactly on a newline and contains only metadata/preamble, `complete` becomes true. Listing treats that as the entire file and hides the session despite a real prompt later.  
    **Fix:** Distinguish EOF from line completeness, or use the known file size for this decision.

24. **[P3] Expanded tasks never reveal their full text.**  
    [todo-panel.css:105](/Users/zainzafar/projects/fun/zenro/apps/web/src/styles/todo-panel.css:105), [todo-rows.tsx:19](/Users/zainzafar/projects/fun/zenro/apps/web/src/todo/todo-rows.tsx:19).  
    Expanded rows retain unconditional single-line ellipsis and provide no other way to read the hidden text. A long task’s distinguishing instructions remain inaccessible, contrary to the long-text edge case.  
    **Fix:** Wrap retained task text in expanded rows or provide an accessible full-text disclosure.

25. **[P3] “In Zenro” badges perform repeated full conversation-table scans.**  
    [import-list.rs:61](/Users/zainzafar/projects/fun/zenro/crates/server/src/import/import-list.rs:61), [import-list.rs:89](/Users/zainzafar/projects/fun/zenro/crates/server/src/import/import-list.rs:89).  
    Up to 50 rows each run an unindexed lookup across native/resume IDs. SQLite confirmed `SCAN conversations`; fifty misses over 5,000 chats took about 12 ms in the focused probe. This is avoidable scaling cost, not proof that today’s 300 ms budget fails.  
    **Fix:** Index both lookup paths and batch the page’s ownership lookup.

I found no additional parent-list replacement defect in the examined filters: Claude child TodoWrite, Codex other-thread plans, and OpenCode child tools are excluded. Shared Claude task operations pass through. Import writes and to-do projections are transactional and have replay paths. No additional persistent per-chat listener leak was established; abandoned scan workers are the confirmed resource-retention problem.

Verification: **27 focused web tests passed**, along with TypeScript checking, Oxlint, focused formatting, and `git diff --check`. Cache-race, request-fanout, UUID/deduplication, and SQLite probes also ran. Rust suites, builds, browser/mobile checks, live-agent resumes, and performance gates were not run; stale Rust binaries were not counted as verification. No files were changed by me.

**Confidence: 95%** in the review’s concrete findings; live-agent and device behavior remains unverified.

🟢 Read-only review complete; folder isolation blocks approval.

