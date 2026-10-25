**NO-GO.** Reviewed both requested first-parent diffs against `ENGINEERING.md` and `AGENTS.md`.

1. **P1 · pi — detached tools survive cleanup.** [group.rs:31](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/group.rs:31). Pi 1.4.0 launches shell tools in separate process groups. Killing pi’s group after a crash or watchdog timeout leaves those tools running, potentially modifying files during the next turn. A harmless process probe confirmed survival. **Fix:** supervise and persist ownership of detached tool groups; include them in cleanup and crash tests.

2. **P1 · pi — reference guard bypass through file URLs.** [reference_path.rs:26](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/reference_path.rs:26). With `/work/refs` protected, `file:///work/%72efs/a.ts` passes Zenro’s check because it retains `%72`; pi decodes it and writes `/work/refs/a.ts`. `file://localhost/...` also resolves differently. **Fix:** match pi’s URL decoding and authority handling before canonicalization, rejecting unsupported forms.

3. **P1 · pi — executed turns become “never started.”** [verdict.rs:17](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/verdict.rs:17). First turns with references receive a `Reference (read-only): …` prefix, but recovery supplies the original receipt text. Exact matching fails even when history contains the completed execution. Recovery falsely declares `NotStarted`; retrying can duplicate effects. **Fix:** persist the exact dispatched prompt and return `Unknown` when native input transformations prevent reliable correlation.

4. **P1 · web — mend can delete subsequent reply content.** [markdown-mend.ts:89](/Users/zainzafar/projects/fun/zenro/apps/web/src/markdown/markdown-mend.ts:89), [markdown-mend-inline.ts:137](/Users/zainzafar/projects/fun/zenro/apps/web/src/markdown/markdown-mend-inline.ts:137). A list containing tilde-fenced code with literal `[doc](broken`, followed by its closing fence and a warning paragraph, loses everything after `[doc]`. The whole list is scanned as inline Markdown. **Fix:** repair only the unfinished inline leaf and shield fenced code.

5. **P2 · web — completed Markdown is permanently rewritten.** [markdown-parse.ts:190](/Users/zainzafar/projects/fun/zenro/apps/web/src/markdown/markdown-parse.ts:190). Repair runs for historical and finished replies too. Reproduced: `Log [INFO]` becomes `Log INFO`; valid `Title\n=` becomes a paragraph. **Fix:** carry streaming state through parsing/cache keys and parse the original source without repair at completion.

6. **P2 · web — quadratic repair work per parse.** [markdown-mend-marks.ts:27](/Users/zainzafar/projects/fun/zenro/apps/web/src/markdown/markdown-mend-marks.ts:27). Put `"**a ".repeat(n) + "x_ ".repeat(n)` inside a tilde-fenced list. Each unmatched underscore searches the accumulated star stack. At 56 KB, repair alone took approximately 300 ms versus 2 ms for the underlying parser. **Fix:** use delimiter-specific stacks and bounded leaf scans.

7. **P2 · pi — output backpressure disables cancellation.** [drive.rs:177](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/drive.rs:177). Keep the event receiver alive but stalled: once its 256-slot buffer fills, `emit()` waits inside the stdout branch. Interrupt, escalation and adapter shutdown are no longer polled. **Fix:** keep cancellation and escalation responsive while awaiting event capacity.

8. **P2 · pi — expired dialogs disable the watchdog indefinitely.** [drive.rs:126](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/drive.rs:126). Pi can time out an extension dialog locally, but Zenro retains its pending entry. A subsequent silent provider stall then has no silence timeout. **Fix:** track dialog timeout deadlines, expire pending entries and resume the watchdog.

9. **P2 · pi — EOF discards an authoritative settlement.** [drive.rs:135](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/drive.rs:135). An extension-triggered shutdown after `agent_settled` can close stdout before session stats arrive. The adapter reports “agent exited mid-turn,” discarding the recorded successful result and usage. **Fix:** EOF while settling must call `finish(None)`.

10. **P2 · pi — usage can undercount while claiming completeness.** [normalize.rs:32](/Users/zainzafar/projects/fun/zenro/crates/adapter-pi/src/normalize.rs:32). Native tool-result messages can carry billed usage. They are ignored, although session stats include them. A non-null assistant-only run total prevents the server deriving the missing delta. **Fix:** account for usage-bearing tool messages once, or derive reliable session deltas.

11. **P2 · web — tail rendering accepts invalid closing fences.** [markdown-tail-code.ts:30](/Users/zainzafar/projects/fun/zenro/apps/web/src/markdown/markdown-tail-code.ts:30). A four-backtick block incorrectly closes on a three-backtick tail; a backtick block also closes on `~~~`. Following code becomes prose. **Fix:** retain opening-fence character, length and explicit closure state.

12. **P2 · web — credential masking leaves recognizable secrets.** [error-secrets.ts:14](/Users/zainzafar/projects/fun/zenro/apps/web/src/errors/error-secrets.ts:14). Reproduced: later cookies survive `Cookie: theme=dark; session=<hex-secret>`; `password=123456` remains untouched; quoted passwords leak words after the first space. **Fix:** mask complete header/quoted values and exempt explicit count fields instead of every numeric value.

13. **P3 · web — token-count errors lose useful values.** [error-secrets.ts:11](/Users/zainzafar/projects/fun/zenro/apps/web/src/errors/error-secrets.ts:11). `max_tokens: NaN` becomes `max_tokens: [hidden]`, concealing the configuration defect. **Fix:** distinguish credential identifiers from token-count fields.

No concrete v10 migration defect found; the in-memory patch/rollback probe passed. Pi source confirms missing guard replies block writes.

**Confidence: 97%**, based on direct probes and installed pi 1.4.0 source. All 44 focused web tests passed. Cargo, full-suite and live-agent checks were not run.

🟢 Review complete; checkout unchanged.

