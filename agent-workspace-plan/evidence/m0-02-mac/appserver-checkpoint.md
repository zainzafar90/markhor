# App-server partial checkpoint — no acceptance pass

2026-10-23 UTC, phase/m0. Source at dispatch:
`c24f1ede9f2cd20e0e51ba7ed5784d7667d460a6`.

One authorized native process was invoked:

```sh
python3 integration/native-probe/appserver-probe.py --run-live --out agent-workspace-plan/evidence/m0-02-mac/appserver-attempt-01
```

Shell escalation succeeded; native preflight reported Codex 0.164.0 and existing
ChatGPT login. No auth/global-config/security/model/billing changes or private repository
payload. Process cwd was fresh/empty `/tmp/markhor-appserver-probe.6tyj1g_7`; it
remained empty. Per-thread project_doc_max_bytes0 suppressed repository discovery
only; inherited global/skills/MCP context was not proven absent or measured.

The initialize, thread/start and turn/start pre-send intents were fsynced. The
turn intent proves the correlated stdout thread response supplied native thread
ID `01a1699f-2b6b-77b0-a28f-133619973e35`. The fixed synthetic no-tool prompt was
sent once; no retry. Its request outcome is **unknown**.

The harness exited1. During cleanup, wait(timeout=3) timed out; stop_group then
raised PermissionError errno 1 at os.killpg(pgid,0). This is an observed OS group
probe error, not an automatic-approval-review rejection or native auth denial.
The exception bypassed final serialization, losing the original active-flow stop
reason, stdout event capture, native exit status and PID/PGID. We cannot assert
which protocol event caused the earlier shutdown or that the native turn failed.

Read-only recovery inspected only the native rollout uniquely matching the
journaled thread ID; no credential store or unrelated native session was read.
It matched the scratch cwd/version and contained task_started, settings/user item
records, native turn ID `01a1699f-2ba6-7923-b72c-bb82c4df928e`, and **no terminal
record**. This is store-recovery evidence, not captured stdout turn-ID evidence,
not a supported app-server read/resume test, and not proof the provider never ran.
Projected records are in `recovery-store-inspection.json`; original instructions/
context and raw session content were not copied.

Read-only lsof first filtered native codex cwd matches, then all-process cwd
matches: both had no match for this scratch directory. The latter exited0 and
is retained in `process-inspection.json`. No process signal was retried. Because
the original PGID was not persisted and descendants can detach/change cwd, owned
tree termination is **unverified**. Quarantine this thread/turn: no automatic
resume, replay or queue eligibility. No native subprocess is intentionally left
running by this task; absence of detached descendants is not claimed.

`result.recovered.json` is explicitly reconstructed from the exception/journals/
read-only inspection. There is no invented result.json or events.redacted.jsonl
for the lost capture. See provenance.json for exact executed-source hashes.

The narrow post-run fix fsyncs projected observation before cleanup and treats
cleanup OSError/TimeoutExpired as unknown, retaining error metadata. The reviewer
checked it statically; no further native invocation was made.21 offline tests
pass, including cleanup denial with/without a terminal and unchanged one-turn
intent, no resend, correlated response/notification IDs and exact request order.
The fix is synthetically tested, not live-validated.

Actual checks: unittest discovery (21 tests,4.375s before final fallback), plan
checker 30/53/25/3, git diff --check. Final checkpoint rerun:21 tests passed in 4.352s, checker passed and diff clean.
Pre-live19 tests passed; one initial malformed-test fixture was corrected as
recorded in appserver-source.md. No upstream tests, native retries or billing
measurements. Native terminal/exit/usage/global-context size remain unavailable.

Full T03 remains not_run: this is partial local Mac startup evidence, with no
retained terminal stdout, read/resume/steer/cancel, permission or slow-link queue
proof. M0-01/T01 and Linux ARM64 gates remain blocked; no host was provisioned.
The earlier CLI success remains separate, as does the tools-disabled Claude review.

The user changed roles at this checkpoint: Claude builds; Sol reviews; coordinator
assigns. Stop probe/scaffolding expansion and hand over the clean local branch.
See BASIC_REQUIREMENTS.md and native-claude-review/contract-questions.md for the
small intake contract/test packet supporting the first real vertical slice.
