# M0-01 acceptance and blocker disposition

2026-10-23 UTC; R01/R02/R03/R27/R28. Exact ticket definition:
“Record permitted routes, sources, versions, licenses and unresolved gates; no
invented compatibility.” The research deliverable is ready for coordinator review;
ticket `status=blocked`, `implementation_status=in_progress`. It is not `done`.
No M0 milestone gate is satisfied by this packet alone.

| Scenario | Actual exercise | Disposition |
|---|---|---|
| T01 Auth/version evidence | Official research; actual Mac versions/help; source/schema/license pins. No permitted login probe or target-host execution. | **blocked**; partial evidence, full acceptance not passed |
| T50 Fresh-agent handoff | Actual read-only agent with `fork_turns=none`, repository + handoff, observed setup HEAD `8f7a031...`. | **passed** process scenario at that checkpoint; [report](fresh-agent-readback.md) |
| T51 Scope/dependency audit | Current diff and tracked-file inventory show docs/spec/evidence only; no app/dependency/hosting adoption. M0 is not proposed for integration. | **not_run** for the full milestone scenario; bounded scope audit recorded below |

All other 50 scenarios remain `not_run`; all 45 native capabilities remain
`live_tested=false`, runtime result `unknown`. No plan-check pass is reused as
runtime or full T01/T51 acceptance evidence.

## Bounded scope audit (not a milestone integration gate)

The starting repository tracked only README and .gitignore. The first commit
preserved 31 original package files, 30/30 manifest hashes. Later changes are
root instruction discovery, naming/status reconciliation, research evidence and
explicit capability/gate records. No application dependency manifest, lockfile,
provider implementation, Pi runtime, inference loop, auxiliary SaaS, public
listener, host, workflow platform or IDE was added. Architecture defaults and
requirements are preserved. Source packages were read in temporary storage and
not installed or executed. The user selected installed OpenCode **v2.0.32**;
no downgrade or install is authorized. See D23.

## Gates still pending

| Gate / owner | Exact action and target blocked | Reason / disposition | Unlock condition |
|---|---|---|---|
| B-HOST / user + coordinator | Run T01 target inventory and M0-02 probes on Linux ARM64 | No host is authorized or established; **pending**, not attempted/denied/uncertain | User supplies/authorizes target access; no purchase implied |
| B-CLAUDE / coordinator + user | Select native CLI or SDK route for Markhor and validate own supported login | Native CLI subscription candidate documented; SDK subscription approval/cost route unestablished; **pending** | Review exact integration + supported billing; separately authorize any login/live use |
| B-CODEX / coordinator + user | Select permitted remote native app-server authentication route | Legacy hosted scope restricted; SIWC VM/native candidate has registration and lifecycle conditions; **pending** | Resolve applicability and approved route without credential copying or API switch |
| B-OPENCODE / coordinator | Validate selected 2.0.32 runtime HTTP/event/approval/resume behavior | v2 source schema inspected; experimental protocol, legacy docs mismatch; **pending** | Authorized isolated target-host probes and explicit provider usage budget |
| B-AUTH / user | Inspect/validate provider auth, entitlement and DeepSeek billing on target | Credential/config/status inspection, live prompts and billing changes excluded here; **not attempted** | Separate supported-flow authorization; never infer entitlement from binary presence |
| B-LIFECYCLE / coordinator | Execute M0-02 native sessions/cancel/approval/resume/reconciliation | Outside this bounded ticket; no live provider runs; **not_run** | Review checkpoint plus auth/host/usage gates |
| B-DEPS / coordinator | Validate native modules, browser tooling and images for real projects on ARM64 | No target host or selected project dependency manifests; **pending** | Select representative actual projects and authorized host; no Mac substitution |
| B-RELEASE / coordinator | Adopt pinned Codex/OpenCode surfaces for production | Current app-server docs call command/WS experimental; OpenCode v2 schema experimental; **pending** | Probe evidence and documented release-risk decision before production |

No requested operation remains with an uncertain mutation outcome. Default
sandbox failures for Git metadata writes, native incidental log/PATH writes and
network DNS are recorded in [commands](commands-and-checks.md). Authorized local
Git/public-read escalation succeeded; temporary XDG paths resolved version reads.
No automatic approval review rejected a requested action.

## Next small task

Parent reviews this packet and D23 before advancing. Resolve the exact Claude
CLI-versus-SDK permitted route and Codex personal remote auth applicability from
sources; record any required user/provider decision. Once host/auth/usage gates
are authorized, prepare the single bounded M0-02 probe brief using OpenCode
2.0.32 and the pinned schema. Do not run that ticket from this delegation.
Fake-harness/UI work remains a possible independent follow-up only when assigned.

## Safe parallel follow-up decision for the coordinator

M0-03's deterministic fake harness can be built/tested without provider auth or a
Linux ARM64 host, using temporary fixture state and no external side effects.
The coordinator must first accept the source-evidence portion of M0-01 as enough
for that dependency, or record a scoped dependency exception; M0-01/T01 and all
live/ARM64 gates must remain blocked. Start with controllable acknowledgements,
approvals, termination/unknown outcomes and a counted simulated side effect.
Fixture tests do not by themselves pass full app T06/T14/T19. No M0-03 code was
started, and the backlog dependency is unchanged.
