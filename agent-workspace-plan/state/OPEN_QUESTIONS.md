# Open gates — not a request to restart product discovery

## Must resolve in M0

**Q01 — Claude integration/auth.** Which documented personal-use route preserves required permissions, sessions, skills and supported billing? Verify official rules and the installed version. Do not assume an SDK can consume an existing subscription. A blocked route must be surfaced before paid use.

**Q02 — Native capability versions.** Which exact Claude, Codex and OpenCode releases are tested on the target ARM64 host? Pin event schemas and unsupported capabilities. Sol is a model choice, not a fourth harness.

**Q03 — Execution environment.** Which authorized server/repository/environment can the implementation agent access? No host is claimed provisioned. Do not ask the user to repeat workload or Mac specifications already in the brief.

**Q04 — Reliable native reconciliation.** Which adapter can query whether a turn was accepted after an acknowledgement gap? What remains unknowable? Mark the gap explicitly; never fill it with speculative retries.

**Q05 — Required dependency support.** Check native Node modules, browser automation and Docker images for the actual projects rather than assuming Apple Silicon equals Linux ARM64 compatibility.

## Resolve before daily-driver release

**Q06 — Backup target and retention.** Select an authorized off-host destination and native-store snapshot procedure. Secret backup/re-auth policy must be explicit.

**Q07 — Local Mac hosting.** Test launchd/process containment and mobile reachability; no automatic local/remote filesystem sync.

**Q08 — Privacy/retention.** Confirm private transcript retention and artifact cleanup policy. Do not delete original history solely to optimize speed.

**Q09 — Packaging.** Browser/PWA is the first client. A Tauri wrapper is optional after tests; native renderer only with evidence.

## Does not block the core

Final product name, logo, theme variants, public distribution, native mobile app and broad integration catalog. None is permission to add Pi, change the native-harness boundary or delay the queue/recovery work.

## M0-01 checkpoint — 23 October 2026

The full blocker/action/owner disposition is in `evidence/m0-01/acceptance.md`.

- Q01: unmodified Claude CLI own-login is a documented candidate; SDK subscription
  embedding remains unestablished. No route or billing change is selected.
- Q02: Mac inventory pins Claude 2.1.309, Codex 0.164.0 and OpenCode 2.0.32.
  D23 selects installed OpenCode 2.0.32 and its matching v2 source/schema; no
  downgrade or new installation. None is tested on Linux ARM64.
- Q03: Markhor repository and local Mac access are established; no authorized
  Linux ARM64 host exists. Host purchase/provisioning remains outside authority.
- Q04: source-level query/replay possibilities are inventoried; they do not prove
  acknowledgement-gap reconciliation. OpenCode v2 generic events are volatile;
  its experimental session log documents durable replay. Live probes not run.
- Q05: no representative project manifests/target host were supplied for actual
  native-module/browser/Docker ARM64 validation. Mac compatibility is no substitute.
- Codex auth: legacy hosted app-server auth restrictions and SIWC self-hosted VM
  route applicability need coordinator review; no registration/token handling or
  device-auth security-setting change is authorized by this checkpoint.


D24 permits the first offline M0-03 fixture slice despite those pending gates.
Its self-tests need no live credentials/host, and do not resolve Q01-Q05 or pass
T01/T06/T14/T19. The dependency disposition is recorded in the backlog and
`evidence/m0-03/README.md`; implementation remains bounded to the test fixture.

D25's separate-controller slice also leaves Q01-Q05 unresolved. Its durable
unknown/no-resend evidence is local synthetic-process evidence only; native
reconciliation, entitlement and Linux ARM64 gates remain pending.

D26 separately permitted the offline M0-04 baseline. D27 now authorizes bounded
local native probes using existing permitted login, with synthetic prompts in an
isolated directory. No such probe has run at this checkpoint. No observed CLI auth
failure exists; Claude SDK embedding and Codex remote-hosted auth questions must
not be conflated with using the unmodified local CLI. Linux gates remain pending.

M0-02 local CLI observation: installed Codex 0.164.0 reported existing ChatGPT login
and completed one isolated no-tool turn with real stdout thread/terminal events.
No local CLI auth failure blocked this probe; SDK/remote-hosted auth questions do
not negate the observed local result. Public app-server controls and Linux remain
untested. The CLI omitted a turn ID from stdout; diagnostics cannot fill that gap.

M0-02 app-server checkpoint: the one fresh Mac turn has an unknown outcome after
cleanup/capture failure; OS killpg probe returned EPERM. Native store recovery
shows a turn start but no terminal, and original PID/PGID were lost. No retry.
See appserver-checkpoint.md; current code's journal fix is synthetically tested
only. Quarantine that identity. Native CLI success does not pass public T03.

M1-01 (phase/m1, D32) resolves only the intake contracts, in code (PROTOCOL
§10). On 2026-10-23 UTC the intake tests passed locally (37/37) and Clippy
passed; Sol review is pending. Q01-Q05, the full M0-05 freeze, and the native
and Linux gates remain open.

D31 changes build roles/process, not evidence: Claude builds, Sol reviews and the
coordinator assigns the next phase base. Resolve append revision/receipt/payload
identity contracts with the first durable-intake code/tests; full M0/Linux gates
remain open. Existing-login Claude review succeeded via CLI, not SDK embedding.


## Previous local checkpoint — 2026-10-23 UTC

Bounded intake `c8fcff3` and CORS `85e9028` have since passed Sol review and
received bounded acceptance. Browser intake source `3109aca` has 34 Node /
49 Rust passes and recorded desktop UI evidence. Sol holds browser acceptance for
one P2 in persisted accepted-receipt validation; no repair was made here.

The final native Claude documentation-only continuation failed immediately
with `authentication_failed` / "Not logged in" before invoking any tools.
The user was informed to restore the existing permitted login. No auth retry,
credential read, billing change or policy change follows from this failure.
See `evidence/m1-04/native-blocker.md`. This practical local blocker is distinct
from unresolved SDK/remote-host/Linux entitlement questions Q01-Q05.

## Current local checkpoint — receipt repair, 2026-10-23 UTC

The user confirmed authentication restored. Read-only metadata with the same
native CLI/environment returned `loggedIn:true` in the approved normal macOS
context and `false` in the restricted outer executor. No config-location override
was present; the underlying access mechanism is not established. The existing
native builder session ran the bounded repair successfully without an auth or
policy change. Earlier authentication failure evidence remains historical.

INTAKE-06 now has malformed/missing/mismatched receipt and invalid-state
regressions, 62/62 Node passes and unchanged Rust inputs with captured 49/49
passes. Acceptance remains held pending Sol re-review; no full M1-04/M0/M1 or
Q01-Q05 claim follows. See `evidence/m1-04/repair-intake-06.md`.


The subsequent Sol review of `60e9875` closed receipt/state recovery but found
added settings could alter a retried body. The bounded native follow-up passes
64 Node/49 Rust and all checks; focused desktop browser smoke now passes while Sol final re-review
remains pending (`evidence/m1-04/body-binding-repair.md`). No new auth question,
policy grant or native dispatch follows from this fix.
