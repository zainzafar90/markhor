**NO-GO.** Reviewed `main` at `c1a2d21`, including both first-parent merge diffs and `4d2b650`. Seven original reproducers are fixed; six findings remain partial. There are also new regressions.

1. **P1 — Cleanup can signal unrelated process groups.** [group.rs:81](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/group.rs:81), [tool_groups.rs:42](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/tool_groups.rs:42).

   Pi’s numeric PGID is signalled unconditionally, including immediately after `child.wait()` reaps its leader at [drive.rs:91](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/drive.rs:91). Once the original group disappears, that ID can be reused.

   Detached groups have another hole: an absent leader means “ours” forever. An owned group can disappear, its PGID be reused by an unrelated group, and that replacement leader exit while leaving members. Cleanup then signals those unrelated members.

   **Fix:** retire expired ownership; never treat an absent leader as ownership proof or signal pi’s original PGID after reap. Keep ownership valid through the final signal. A process-table snapshot alone cannot eliminate the check-to-signal race. These scenarios are source-traced; real PID reuse was not exercised.

2. **P1 — Detached-tool cleanup still misses short-lived parents and server crashes.** [drive.rs:11](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/drive.rs:11), [tool_groups.rs:30](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/tool_groups.rs:30), [process-record.rs:15](/Users/zainzafar/projects/fun/zenro/crates/server/src/process/process-record.rs:15).

   A shell can detach a writer and exit between 200 ms scans. Its orphaned group is never recorded. Recorded tool groups are also memory-only; restart cleanup retains only pi’s group. Both limitations are explicitly admitted at [PROTOCOL.md:60](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/PROTOCOL.md:60), so original finding 1 is not closed.

   Additionally, `or_insert_with` permanently retains the first identity for a PGID. If a later **owned** tool reuses it, verification rejects the new tool and leaves it running.

   **Fix:** supervise detached groups across their complete lifetime and persist restart ownership. Replace obsolete identities only when a new owned generation is positively established. The current long-running fixtures do not cover these transitions.

3. **P1 — Path normalization still differs from pi and can bypass references.** [reference_path.rs:22](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/reference_path.rs:22), [reference_url.rs:19](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/reference_url.rs:19).

   With `/home/u/refs` protected, `~//refs/a.ts` is checked as `/refs/a.ts`: Rust’s `home.join("/refs/a.ts")` discards `home`. Installed pi uses Node’s `path.join`, producing `/home/u/refs/a.ts`. The guard allows a protected write. This is inherited.

   The new URL decoder also lacks WHATWG file-path normalization. For example, installed Node resolves `file:///c:/../refs/a.ts` to `/c:/refs/a.ts`; Zenro’s decoding followed by lexical collapse checks `/refs/a.ts`. A protected root at the former path is bypassed.

   **Fix:** match pi’s normalization exactly, or reject unsupported spellings. Add parity cases for repeated tilde slashes and drive-like file URLs alongside the existing percent-decoding tests. Node documents the relevant [fileURLToPath conversion](https://nodejs.org/api/url.html#urlfileurltopathurl-options).

4. **P1 — A dangling final symlink permits creation inside a reference.** [reference.rs:81](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/reference.rs:81).

   Suppose `/work/alias` points to `/protected/refs/new.ts`, whose parent exists but whose file does not. Canonicalizing `alias` fails; the guard canonicalizes `/work` instead and reconstructs `/work/alias`, permitting it. Native `writeFile` follows the symlink and creates the protected target.

   **Fix:** resolve symlink components, including dangling final links, with cycle limits and explicit inspection failures. Existing tests only cover symlinks whose targets already exist. This inherited bypass was confirmed by tracing both implementations.

5. **P1 — Recovery can attach the previous turn’s completion to the current command.** [verdict.rs:33](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/verdict.rs:33), [reconcile.rs:20](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/reconcile.rs:20).

   A previous `"go"` completed one second before dispatch. The current receipt is also `"go"`, but an extension rewrites it to `"continue go"` and execution remains unfinished. The five-second slack includes the previous match. Although `unmatched_since` is true, the singleton-match branch ignores it and returns the previous answer as `Completed`.

   **Fix:** ambiguous newer prompts must force `Unknown`; clock slack must not turn an earlier command into affirmative completion evidence. Persist exact dispatched input and stronger native correlation. `4d2b650` covers unmatched-only history, not this resumed-session collision. This is an inherited correlation defect left unresolved.

6. **P2 — Quoted cookies still leak.** [error-secrets.ts:9](/Users/zainzafar/projects/fun/zenro/apps/web/src/errors/error-secrets.ts:9).

   Reproduced:

   ```text
   Cookie: theme="dark"; session=9f8e7d6c5b4a3f2e
   → Cookie: [hidden]"dark"; session=9f8e7d6c5b4a3f2e

   Set-Cookie: session="a1b2c3"; HttpOnly
   → Set-Cookie: [hidden]"a1b2c3"; HttpOnly
   ```

   The header pass stops at a quote and removes the key needed by later masking passes.

   **Fix:** distinguish raw headers from serialized quoted fields and consume the complete header value, including quoted cookies.

7. **P2 — The new count exemption exposes explicit credentials.** [error-secrets.ts:17](/Users/zainzafar/projects/fun/zenro/apps/web/src/errors/error-secrets.ts:17), [error-secrets.ts:54](/Users/zainzafar/projects/fun/zenro/apps/web/src/errors/error-secrets.ts:54).

   Reproduced unchanged: `access_tokens="secret-value"`, `secret_token_limit="secret-value"` and `password_tokens="secret-value"`. The parent implementation masked these values. Unanchored count substrings override even `secret` and `password`.

   **Fix:** recognize explicit count-field names; never let a count exemption override unequivocal credential markers.

8. **P2 — New process inspection can block cancellation and cleanup.** [drive.rs:36](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/drive.rs:36), [process_table.rs:34](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/process_table.rs:34), [group.rs:68](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/group.rs:68).

   The select branch awaits the process scan to completion. On macOS, that runs blocking `ps.output()` without a deadline. TERM/KILL cleanup invokes the same operation synchronously. If inspection stalls, interrupt, escalation and shutdown stop progressing.

   **Fix:** independently schedule bounded inspection and select its result; cancellation and signalling must not await an unbounded scan. This also violates [ENGINEERING.md:67](/Users/zainzafar/projects/fun/zenro/ENGINEERING.md:67). A hung-`ps` scenario was not executed.

9. **P2 — Dialog expiry disagrees with native timeout semantics.** [dialog.rs:74](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/dialog.rs:74).

   Pi treats `timeout: 0` as no timer; Zenro expires it immediately, resumes the watchdog and can kill a legitimate waiting turn. Conversely, fractional or negative numeric timeouts resolve natively but fail `as_u64()`, leaving Zenro pending indefinitely.

   **Fix:** normalize timeout numbers according to pi/Node semantics, including zero. Isolated execution of pi’s actual dialog function confirmed these differences.

10. **P2 — Fence normalization deletes literal code and closes invalid fences.** [markdown-fence.ts:6](/Users/zainzafar/projects/fun/zenro/apps/web/src/markdown/markdown-fence.ts:6).

    `bare()` strips arbitrary `>` characters and indentation without tracking the enclosing container.

    Reproduced: streaming `"~~~\nkeep\n> ~~"` deletes the literal `> ~~` line. A parsed prefix `"```\nfoo\n"` plus tail `"> ```\nbar"` drops `> ````, then renders `bar` as prose. Full parsing keeps both inside code.

    **Fix:** remove only the actual container prefix and enforce permitted remaining indentation. Arbitrary `>` stripping is new; excessive-indentation acceptance is inherited.

11. **P2 — Valid link titles produce invented punctuation.** [markdown-mend-marks.ts:126](/Users/zainzafar/projects/fun/zenro/apps/web/src/markdown/markdown-mend-marks.ts:126).

    Reproduced: streaming `[docs](https://x "title [literal")` renders the valid link followed by visible `]()`. A title containing `*literal` appends `*`. Whitespace makes `urlEnd()` reject the valid link, then scanning interprets its title as unfinished inline content.

    **Fix:** shield completed link/image spans using the existing parse, or recognize optional titles while preserving bounded scanning. This is a new regression.

12. **P3 — Empty closed fences absorb following prose.** [markdown-tail-code.ts:62](/Users/zainzafar/projects/fun/zenro/apps/web/src/markdown/markdown-tail-code.ts:62).

    Reproduced: parsed `"```\n```"` plus tail `"\nafter"` becomes code containing `after`. Explicit closure is ignored when the code block is empty.

    **Fix:** honor `fence.closed` regardless of content. This is inherited.

13. **P3 — New Rust files still violate documented naming/comment rules.** [lib.rs:8](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/lib.rs:8), [tool_groups.rs:37](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/tool_groups.rs:37).

    New files such as `drive_state.rs`, `process_table.rs` and `reference_url.rs` conflict with mandated kebab-case filenames; the cited comment exceeds eight words.

    **Fix:** use domain filenames with explicit module paths and shorten the comment, following [ENGINEERING.md:28](/Users/zainzafar/projects/fun/zenro/ENGINEERING.md:28) and [ENGINEERING.md:45](/Users/zainzafar/projects/fun/zenro/ENGINEERING.md:45). No reviewed scoped file exceeded 200 lines.

The original findings map as follows:

| Original | Assessment |
|---|---|
| 1 | **Partial:** detached cleanup remains incomplete and unsafe under reuse. |
| 2 | **Partial:** reported `%72`/localhost cases fixed; other path-parity and symlink bypasses remain. |
| 3 | **Partial:** reference prefixes match; recovery correlation remains unsafe. |
| 4 | Reported list/fenced-code deletion **fixed**; separate regressions above. |
| 5 | **Fixed:** final source reparses without mend; streaming mode reaches cache/protocol/client. |
| 6 | Original quadratic search **fixed**; adversarial Node probes scale near-linearly. Cross-engine linearity unproven. |
| 7 | Reported event-channel deadlock **fixed**; new process-scan blockage remains. |
| 8 | **Partial:** positive integer expiry works; native timeout edge semantics differ. |
| 9 | **Fixed:** EOF during settling preserves settlement through `finish(None)`. |
| 10 | **Fixed:** usage-bearing tool messages count; repeated `turn_end` payloads do not. |
| 11 | **Partial:** character/length matching fixed; container and empty-closure handling remain wrong. |
| 12 | **Partial:** numeric/ordinary quoted passwords fixed; cookies still leak. |
| 13 | **Fixed:** `max_tokens: NaN` remains readable. |

**Verification:** 98 focused web tests passed. Typecheck, Oxfmt and `cargo fmt --all --check` passed. Oxlint exited successfully with an unrelated warning at `src/ui/menu.tsx:107`. Seven directly rerun tests from an existing pi test executable passed; that is not a fresh Rust build.

Fresh Cargo tests/clippy, server crash tests, production build, browser checks and live-agent execution were not run. The read-only sandbox prevents required build/temp writes.

**Confidence: 97%** in the NO-GO verdict, based on executable web reproducers, native pi parity probes and source-traced ownership/recovery failures.

🟢 Review complete; checkout unchanged.

