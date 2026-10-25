**NO-GO for shipping `44a9981`.** The main risks are lost stashed text, eviction races, and insufficient control over probe processes. The reviewed code remains identical after main’s documentation-only follow-up. No files changed.

Findings are ranked most severe first.

1. **P1 — A lost restore response permanently loses the stashed text.**  
   [draft-stash.rs:141](/Users/zainzafar/projects/fun/zenro/crates/server/src/composer/draft-stash.rs:141), [stash-routes.rs:64](/Users/zainzafar/projects/fun/zenro/crates/server/src/http/stash-routes.rs:64)  
   `DELETE … RETURNING` commits before the response reaches the browser. If the connection drops afterward, the browser receives no text, the stash is empty, and retrying returns “already restored.” This reproduced with the actual SQL in an in-memory database.  
   **Fix:** Give restore a durable request ID and replayable result. Retain the text until the winning client acknowledges durable receipt; other devices must still lose the claim.

2. **P1 — Concurrent devices can delete a different draft from the one the user approved dropping.**  
   [draft-stash.rs:117](/Users/zainzafar/projects/fun/zenro/crates/server/src/composer/draft-stash.rs:117), [use-composer-stash.ts:43](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/stash/use-composer-stash.ts:43)  
   Both devices display oldest entry A. Device B saves and evicts A; device A then saves and evicts B, despite having shown A’s preview. Mod+S also saves immediately when the list is still unknown, allowing eviction without advance notice. Both paths violate the cancellation requirement.  
   **Fix:** Send the expected eviction ID or stash revision. Reject changed capacity with a conflict and require confirmation of the actual victim.

3. **P1 — The file-count cap does not bound listing memory or work.**  
   [folder-files-list.rs:26](/Users/zainzafar/projects/fun/zenro/crates/server/src/files/folder-files-list.rs:26), [git-command.rs:109](/Users/zainzafar/projects/fun/zenro/crates/server/src/git/git-command.rs:109)  
   This is a pre-existing issue now reused by `@`: Git’s entire output is captured, converted, split into owned strings, sorted and deduplicated before truncation to 25,000 files. Long paths or large repositories can consume substantial memory before the cap applies. The fallback also collects whole directories.  
   **Fix:** Stream entries with byte, entry and traversal bounds; stop and reap enumeration once the bounded result is available.

4. **P1 — Opening a composer can execute Claude startup hooks without sending a prompt.**  
   [command-list.rs:20](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/command-list.rs:20), [use-composer-menu.ts:99](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/menu/use-composer-menu.ts:99)  
   Mounting the composer launches a normal `claude -p` initialization without suppressing hooks. With configured `SessionStart` hooks, discovery can therefore run setup scripts or start services merely from opening chats. Claude documents startup hooks independently of user-prompt submission. This is a source/documentation inference; no live Claude probe was run. [Claude hook lifecycle](https://code.claude.com/docs/en/hooks#sessionstart)  
   **Fix:** Suppress hooks for the discovery invocation without editing native configuration, as [Zeron’s discovery launcher does](/Users/zainzafar/explore/comet/crates/harness/src/claude/mod.rs:451).

5. **P1 — The catalog bounds cached slots, not concurrent probe processes.**  
   [agent-command-catalog.rs:69](/Users/zainzafar/projects/fun/zenro/crates/server/src/composer/agent-command-catalog.rs:69), [slot eviction:94](/Users/zainzafar/projects/fun/zenro/crates/server/src/composer/agent-command-catalog.rs:94)  
   Different working directories probe concurrently without an admission limit. Failures establish no retry cooldown. Eviction can remove an in-flight slot while its `Arc` and process remain alive, permitting another probe for that same key. Opening many scratch chats can therefore exceed the advertised 32-slot bound in actual processes.  
   **Fix:** Bound active probes separately, retain in-flight ownership through cleanup, and cache failures briefly with backoff.

6. **P2 — Save retries stop being idempotent after an entry is consumed or evicted.**  
   [draft-stash.rs:91](/Users/zainzafar/projects/fun/zenro/crates/server/src/composer/draft-stash.rs:91), [use-draft-stash.ts:49](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/stash/use-draft-stash.ts:49)  
   Deduplication checks only live stash rows. After another device restores an entry, retrying its original save recreates it and can evict another draft. The browser’s pending save ID also disappears on unmount or reload. The server resurrection case reproduced.  
   **Fix:** Persist mutation receipts independently of live entries, and persist unresolved client save IDs until reconciled.

7. **P2 — Modified Enter bypasses an open menu and sends the prompt.**  
   [composer-keys.ts:37](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/composer-keys.ts:37), [composer-keys.ts:82](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/composer-keys.ts:82)  
   With a menu open, Ctrl+Enter, Cmd+Enter and Alt+Enter fail the menu’s `plain` check, then fall through to `"send"`. All three reproduced through `keyIntent`. This violates B17’s requirement that Enter with an open menu never sends.  
   **Fix:** Handle Enter completely within the active-menu branch, including modifiers; restrict submission separately.

8. **P2 — Claude probes are killed, but are not explicitly reaped.**  
   [command-list.rs:98](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/command-list.rs:98), [group.rs:45](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/group.rs:45)  
   Every return drops the group guard and child, but none awaits `child.wait()` or `child.kill()`. Tokio’s orphan reaper is explicitly best-effort, so “always reaped before completion” is false. Probe churn can accumulate unreaped children temporarily; permanent accumulation was not demonstrated. [Tokio cleanup guarantees](https://docs.rs/tokio/latest/tokio/process/struct.Command.html#method.kill_on_drop)  
   **Fix:** Explicitly terminate the group and await the leader, with bounded cleanup on success and failure.

9. **P2 — Pi cleanup outlasts the server deadline and permits overlapping probes.**  
   [command-list.rs:80](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/command-list.rs:80), [group.rs:87](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/group.rs:87), [probe-deadline.rs:7](/Users/zainzafar/projects/fun/zenro/crates/server/src/probe-deadline.rs:7)  
   Pi can spend four seconds reading, followed by five seconds of exit grace, two seconds of termination grace and two seconds reaping. The server stops waiting after five seconds, releases the catalog slot and can launch another process while the detached task continues. `Cleanup::Unknown` is discarded as well.  
   **Fix:** Give discovery a cleanup budget that fits its outer deadline, preserve ownership until cleanup finishes, and propagate unknown cleanup.

10. **P2 — Pi discovery closes the stderr pipe instead of draining or redirecting it.**  
    [command-list.rs:75](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/command-list.rs:75), [launch.rs:117](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/launch.rs:117)  
    `spawn_pi` creates piped stderr; destructuring it into `_` drops the reader immediately. A startup extension writing directly to stderr can receive EPIPE/SIGPIPE, turning harmless diagnostics into discovery failure.  
    **Fix:** Redirect discovery stderr to null, or drain it into a bounded, sanitized diagnostic tail.

11. **P2 — Stash changes do not synchronize to another open device.**  
    [use-draft-stash.ts:50](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/stash/use-draft-stash.ts:50), [stash-routes.rs:39](/Users/zainzafar/projects/fun/zenro/crates/server/src/http/stash-routes.rs:39)  
    Mutations invalidate only the initiating browser’s query. They journal no event, and the stash query has no polling. Device B’s open list can retain an entry restored or deleted on A indefinitely, violating the “within one sync” requirement.  
    **Fix:** Publish stash changes through synchronization and invalidate the environment’s stash query, or poll while the list is open.

12. **P2 — The stash menu breaks the mobile keyboard-preservation requirement.**  
    [stash-menu.tsx:97](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/stash/stash-menu.tsx:97), [menu.tsx:55](/Users/zainzafar/projects/fun/zenro/apps/web/src/ui/menu.tsx:55), [use-composer-stash.ts:54](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/stash/use-composer-stash.ts:54)  
    Opening the generic menu moves focus into a button, dismissing the textarea’s software keyboard. Restore refocuses only after a network await, which cannot reliably reopen iOS’s keyboard. T3’s stash surface preserves composer focus on pointer interaction.  
    **Fix:** Keep textarea focus for pointer-driven stash interactions and implement scoped keyboard navigation without stealing it. Verify on iOS.

13. **P2 — An open command/file popup does not follow keyboard-only viewport changes.**  
    [menu-follow-anchor.ts:38](/Users/zainzafar/projects/fun/zenro/apps/web/src/ui/menu-follow-anchor.ts:38), [placement.ts:81](/Users/zainzafar/projects/fun/zenro/apps/web/src/ui/placement.ts:81)  
    The popup observes window scroll/resize and measures `innerHeight`. Zenro separately moves the composer on `visualViewport` changes, which need not produce those window events. An already-open popup can remain at its old position or overlap the keyboard.  
    **Fix:** Observe anchor resizing and visual-viewport changes; place and constrain the popup within the visible viewport.

14. **P2 — File indexing and ranking block the typing render.**  
    [use-mention-rows.ts:79](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/mention/use-mention-rows.ts:79), [mention-index.ts:87](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/mention/mention-index.ts:87)  
    Both run synchronously in `useMemo`; ranking scans every derived entry on each query change. An isolated 25,000-file, ten-directory-level fixture produced 275,000 entries: index construction took about 86 ms and ranking p95 about 25 ms. These are Node timings, not browser paint measurements. B25’s debounce is absent.  
    **Fix:** Debounce and move bounded search off the typing render, preferably returning ranked rows from the server.

15. **P2 — A file listing can remain stale for the whole open chat.**  
    [use-mention-rows.ts:73](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/mention/use-mention-rows.ts:73), [use-folder-files.ts:28](/Users/zainzafar/projects/fun/zenro/apps/web/src/files/use-folder-files.ts:28)  
    After the first `@`, `asked` stays true. Closing and reopening the picker does not remount or re-enable the query, and expiration alone does not refetch it. Files created by an agent can remain absent until a chat switch or reconnect. B27’s watcher and idle eviction are also absent; the server retains up to 32 listings.  
    **Fix:** Refresh on relevant file changes and stale picker opens, with the specified idle/cap lifecycle.

16. **P2 — Cold search has no 300 ms partial-result fallback.**  
    [folder-files-list.rs:53](/Users/zainzafar/projects/fun/zenro/crates/server/src/files/folder-files-list.rs:53)  
    The first picker waits for complete Git output or the complete fallback walk. Slow storage can leave it waiting for the ten-second Git deadline, followed by traversal. B26 is already recorded as debt, but remains an acceptance gap.  
    **Fix:** Return bounded partial results with an indexing state after 300 ms and continue indexing separately.

17. **P2 — Truncation is hidden precisely when a search misses the truncated portion.**  
    [use-mention-rows.ts:56](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/mention/use-mention-rows.ts:56)  
    The zero-results branch returns before checking `load.truncated`. A real file outside the first 25,000 therefore produces “No matching files,” hiding the incomplete search. An isolated hook probe reproduced this.  
    **Fix:** Preserve the truncation warning for empty results and queries containing spaces.

18. **P2 — Picking a mention with the caret inside its token corrupts the reference.**  
    [composer-trigger.ts:91](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/trigger/composer-trigger.ts:91), [use-composer-text.ts:108](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/use-composer-text.ts:108)  
    Mention replacement ends at the caret instead of the token’s end. Picking `src/app.ts` from `@src/a|pp.ts` produces `@src/app.ts pp.ts`. This reproduced. Zeron tracks the complete token range.  
    **Fix:** Replace the complete mention token, accounting for quoted paths and selections.

19. **P2 — Space-containing paths still break picker continuity and folder drill-down.**  
    [composer-trigger.ts:87](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/trigger/composer-trigger.ts:87), [mention-index.ts:116](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/mention/mention-index.ts:116)  
    Typing `@src/a ` closes the picker even when `src/a b/` exists. Picking that folder inserts `@"src/a b/"`, but the next query retains the quote characters, so ranking finds nothing. Both cases reproduced.  
    **Fix:** Share a quote-aware path grammar between detection, insertion and ranking, and retain matching paths across spaces.

20. **P2 — Valid Markdown code spans and fences can open completion menus.**  
    [composer-trigger.ts:15](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/trigger/composer-trigger.ts:15)  
    `inCode` counts literal triple backticks and individual backticks. It misses tilde fences and double-backtick spans. A mention inside a `~~~` block reproduced as an active trigger, allowing menu keys to alter code text.  
    **Fix:** Recognize fence character/length and matching inline delimiter runs.

21. **P2 — History depends on the visible transcript window, not the chat’s sent history.**  
    [use-prompt-history.ts:23](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/history/use-prompt-history.ts:23), [use-prompt-history.ts:70](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/history/use-prompt-history.ts:70)  
    Only loaded blocks are searched. After jumping to an old search result, ArrowUp can recall an old window’s final prompt rather than the chat’s latest prompt. Devices with different loaded pages get different history. This limitation is already recorded as debt but violates B1.  
    **Fix:** Keep prompt history independent of transcript pagination, using a bounded user-message history query.

22. **P2 — Prepending messages changes the meaning of the history cursor.**  
    [prompt-history.ts:4](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/history/prompt-history.ts:4), [prompt-history.ts:34](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/history/prompt-history.ts:34)  
    The cursor stores an array index. Recalling “new” from `[old, middle, new]`, then loading an earlier prompt, makes the next backward step return “old,” skipping “middle.” This reproduced. T3 uses stable message identity.  
    **Fix:** Store the recalled block ID and resolve its current position before stepping.

23. **P2 — Editing does not permanently leave history mode.**  
    [use-prompt-history.ts:48](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/history/use-prompt-history.ts:48)  
    A different draft only makes `live` temporarily null; the stored cursor survives. Recall `hello`, type `!`, then remove it: history mode silently returns, and ArrowDown can clear the draft. The isolated hook probe reproduced this.  
    **Fix:** Clear the cursor when an edit diverges, as T3’s composer change handler does.

24. **P2 — Phone Recall bypasses the pending-question guard.**  
    [recall-button.tsx:23](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/history/recall-button.tsx:23), [use-prompt-history.ts:52](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/history/use-prompt-history.ts:52)  
    Keyboard recall checks `newestAwaiting()`, but the button calls `step()` directly. With a pending question and an empty composer, phone users can recall a prompt where desktop users cannot, violating B2.  
    **Fix:** Put shared eligibility inside the history operation and apply it to both entry points.

25. **P2 — OpenCode and Codex return incomplete catalogs as successful complete lists.**  
    [OpenCode adapter.rs:152](/Users/zainzafar/projects/fun/zenro/crates/adapter-opencode/src/adapter.rs:152), [Codex adapter.rs:177](/Users/zainzafar/projects/fun/zenro/crates/adapter-codex/src/adapter.rs:177)  
    Both return only `/compact`; OpenCode’s native commands/skills and Codex’s required `/review` are absent, with no incompleteness indication. This is acknowledged debt, but B18 remains unmet.  
    **Fix:** Implement the native discovery and invocation routes, including OpenCode’s command endpoint. Until then, explicitly report the catalog’s limitations.

26. **P2 — Claude skills are classified as commands and disappear mid-message.**  
    [command-list.rs:46](/Users/zainzafar/projects/fun/zenro/crates/adapter-claude/src/command-list.rs:46), [slash-items.ts:58](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/slash/slash-items.ts:58)  
    Every Claude catalog entry receives `AgentCommandKind::Command`. The client then removes all of them outside the message start, including entries representing skills. B15’s “skills anywhere” behavior cannot work for Claude.  
    **Fix:** Obtain native skill metadata and preserve skill identity separately from command identity, following the distinction in T3 and Zeron.

27. **P2 — Required fuzzy file matching is absent.**  
    [mention-index.ts:41](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/mention/mention-index.ts:41)  
    Matching requires contiguous substrings for every token. A shorthand such as `src/cmp/comp` cannot find `src/components/Composer.tsx`; the probe returned no rows. B22 specifies fuzzy path matching.  
    **Fix:** Add bounded subsequence matching with explicit ranking, outside the synchronous typing render.

28. **P2 — Empty folders cannot appear in the picker.**  
    [mention-index.ts:23](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/mention/mention-index.ts:23)  
    Folder entries are inferred exclusively from returned file paths. An existing empty destination folder has no descendant file from which to derive it, so it cannot be selected. This misses B23’s folder requirement.  
    **Fix:** Return explicit directory entries from the server and preserve entry kinds in the picker.

29. **P2 — The fallback file walk does not respect `.gitignore`.**  
    [folder-files-list.rs:59](/Users/zainzafar/projects/fun/zenro/crates/server/src/files/folder-files-list.rs:59), [folder-files-walk.rs:19](/Users/zainzafar/projects/fun/zenro/crates/server/src/files/folder-files-walk.rs:19)  
    In a non-Git folder, or after Git failure, only hard-coded names and dot-prefixed entries are excluded. A `.gitignore` rule for `generated/` is ignored and its files appear in `@`, contrary to B23.  
    **Fix:** Use an ignore-aware bounded directory walk.

30. **P2 — Failed command refreshes can silently display stale commands as current.**  
    [use-agent-commands.ts:33](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/slash/use-agent-commands.ts:33)  
    `query.error` is checked only when no cached reply exists. If a refresh fails after a successful read, old data remains and `reply.problem === null` produces no warning. An isolated hook probe reproduced cached commands with `note: null` despite a network error.  
    **Fix:** Handle refresh errors and loading state even when retaining cached data.

31. **P3 — Escape dismissal survives subsequent edits to the command.**  
    [use-composer-text.ts:55](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/use-composer-text.ts:55), [use-composer-text.ts:99](/Users/zainzafar/projects/fun/zenro/apps/web/src/composer/use-composer-text.ts:99)  
    Dismissal tracks only the trigger’s position and character. Type `/mod`, press Escape, then finish `/model`: completion remains suppressed until the slash itself is removed. This reproduced; T3/Zeron invalidate dismissal when the token changes.  
    **Fix:** Track the dismissed token’s range/value and reopen after a meaningful edit.

The hidden caret mirror is removed after measurement. Menu listeners, history subscriptions and inserter registrations have cleanup; the negative-result cache uses weak keys. I found no demonstrated growing leak in those paths. Schema v18 initialization/migration is transactional, and atomic stash take correctly allows one database winner—the delivery failure is finding 1. IME key guards cover `isComposing` and keyCode 229 in source.

**Verification:** 40 composer tests passed; 12 focused Rust tests passed using existing binaries. Web typecheck and composer lint/format checks passed. Targeted SQL, hook-state, trigger and ranking probes ran. Full builds, fresh Rust compilation, HTTP/migration integration tests, browser benchmarks, live CLI probes, real IME and mobile-keyboard interactions were not run.

**Confidence: 85%**, based on source tracing and targeted reproductions; native-process and mobile outcomes still need runtime verification.

🟢 Read-only review complete; shipping verdict is NO-GO.

