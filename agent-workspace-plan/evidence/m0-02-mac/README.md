# M0-02 local Mac Codex exploratory result

2026-10-23 UTC, `phase/m0`; one explicitly authorized native prompt, no resend.
Live dispatch used the worktree atop9519c97. Exact executed harness source was
committed afterward, unchanged from dispatch, as commit
`c64759b59850e78972c541ac317c579ccccb3675`, built on workflow commit 9519c97 and
base0aa1c01. [Provenance and source hashes](provenance.json). Later edits tighten diagnostic projection; they did **not** rerun the
live prompt. See [phase topology](../phase-branches.md).

## Concrete result

**Passed this one local CLI probe:** installed Codex 0.164.0, native login status
reported ChatGPT, fixed harmless no-tool prompt, fresh empty isolated cwd.

| Evidence | Actual observation |
|---|---|
| Native thread ID | `01a1698c-8b9f-7d42-ad54-1b56c91af2cc` |
| Native turn ID in stdout | Not emitted; unavailable, not synthesized from stderr |
| Native item ID | `item_0` |
| Structured sequence | thread.started → turn.started → item.completed(agent_message) → turn.completed |
| Exact reply | `MARKHOR_OK` |
| Native exit / duration | 0 /10,131.266ms |
| Tool / parse observations | No tool items;0 malformed JSON records |
| Cwd | `/tmp/markhor-native-probe.mje0dmu5`; empty before and after |
| Owned process group | PID/PGID91437; group cleanup verified by harness |
| Native invocations / retries | 1 /0 wrapper retries |
| Native usage | input 31,904; output 7; cached/cache-write/reasoning-output0, as reported by CLI |

Actual command:

```sh
python3 integration/native-probe/codex-probe.py --run-live --out agent-workspace-plan/evidence/m0-02-mac/codex-attempt-01
```

The harness launched `codex exec --json --skip-git-repo-check --cd <isolated cwd>`
with exactly: `Reply with exactly MARKHOR_OK. Do not use tools or read/write files.`
No stdin content, Markhor/private project files, model/auth/billing/security override
or credential material was supplied. Native global config/instructions/plugins/MCP
metadata were inherited. Thus **not** an empty-context/token-cost measurement.
No provider or model was selected by the wrapper, and no billing switch occurred;
actual invoicing/entitlement breadth are not independently established by success.

## Preserved evidence and privacy

[Intent](codex-attempt-01/attempt.json), [preflight](codex-attempt-01/preflight.json),
[synced dispatch](codex-attempt-01/dispatch.json),
[native JSON projection](codex-attempt-01/events.redacted.jsonl),
[result](codex-attempt-01/result.json). Login status exited0; only the classification
is retained, not its raw output. No credential/config store was opened by harness.
The unchanged native program uses its own normal login/session files internally.

Stdout was347 bytes with the four native events above. Native stderr was101,591
bytes, including extensive normal global/plugin/account diagnostics. The executed
harness initially retained only the first 100 redacted lines; those incidental
strings were removed before any evidence commit. Only byte/capture-policy metadata
remains. Stderr was not exhaustively retained/audited for errors; terminal success
comes from stdout. No stdout error/turn.failed event was observed. Do not infer
app state or authoritative turn IDs from diagnostic logs.

Current harness now discards incidental diagnostics at capture time, retains only
bounded redacted errors and prints a compact summary. The raw native JSON fields
are structurally projected (with `omitted_fields`), not claimed byte-identical.
Native identifiers and exact synthetic reply are retained as requested.

## Verification, acceptance and limits

Python3.14.7, macOS26.5.1/Darwin25.5.0 arm64, M4 Pro/24GB; Codex 0.164.0.
Actual version/help commands exited0 (sandbox metadata commands warned about
optional PATH aliases). Live run used authorized escalation for normal native
network/session-store access; no failed/denied live launch preceded it.

Six synthetic harness tests passed before execution and were independently
reproduced. Review found and verified a cleanup fix for descendants after leader
exit and rejection of out-of-order terminal events. Two post-run tests cover the
stricter diagnostic projection/exclusive attempt guard: **eight tests passed**.
Python compilation, package checker, JSON/link/line-count and whitespace checks
were run for final checkpoint. No live provider test was repeated for verification.

M0-02 remains blocked on full dependencies / implementation in progress.
**T03 stays not_run**: no external app-server handshake, exact turn-ID control,
resume, steer, cancellation, permission/question or reconnect test was performed.
M0-01/T01 and Linux ARM64/actual-project gates remain blocked. Other native
providers and all 45 full adapter capability results remain unpassed/unknown.
CLI's internally logged app-server activity does not establish the planned public
adapter contract. Process-group observation is not verified detached-descendant
containment or production single ownership. Native internal request retry count
is not established by the wrapper's single invocation. No exactly-once claim.

## Next existing-plan step

Coordinator review, then the next bounded M0-02 **Mac Codex app-server** slice:
initialize/initialized, start one thread and harmless turn with current permitted
login, capture stdout thread/turn IDs and terminal outcome. Only after that add
explicit resume/cancel/targeted-steer cases separately. Keep the app-server's
local/remote auth scopes and Mac/Linux results distinct. No new feature branch:
continue `phase/m0`. M0-05 contract freeze still precedes M1-01 durable idempotent
intake; ordered queue/one-owner/restart/slow-link proofs retain existing tickets.
No UI work, push, deployment, host purchase, login change or API switch is implied.

Final independent read-only review reproduced all eight self-tests, checked the
four event/result identities and post-run redaction, and found no blocking privacy
or acceptance overclaim. Its stale-status note was resolved in the writer's
concurrent STATUS update. The reviewer ran no live provider or credential/config
operation. Final source compilation and package/JSON/link/whitespace checks passed.

## Later app-server checkpoint

See [appserver-checkpoint.md](appserver-checkpoint.md): one authorized attempt at
c24f1ed reached a real thread/turn but ended unknown after cleanup/capture failure.
No retry, retained terminal stdout or full T03 pass.21 synthetic tests now pass.
The earlier CLI evidence above is unchanged and remains a separate observation.
