# Delivery roadmap

Milestones are ordered by evidence and dependency, not promised calendar dates. The backlog has bounded tickets with requirement/test links. No ticket is marked complete in this planning package.

## M0 — Integration and design proof

Pin current sources/provider versions and record auth/billing routes. Probe the native session lifecycle on the target ARM64 environment. Define a deterministic fake harness with delayed acknowledgements, approvals, failures and controllable side effects. Generate seeded long-history fixtures. Establish the proposed contracts and capture a first visual shell against them.

**Gate:** no undocumented assumption about authentication, required native capabilities or session resumption is silently treated as proven. Required blockers are explicit. The fake harness and performance fixture are ready for subsequent work. Freeze the initial ADR baseline after evidence; do not spend weeks comparing complete apps.

## M1 — One native session, two clients

Build durable command acceptance, event journal/projections and the separate gateway/supervisor/runner lifecycle. Implement the first approved Claude path. Show the same session in desktop and phone layouts. Support one prompt, streamed text/tool activity, approvals, cancellation and correct native terminal evidence.

**Gate:** client close, SSH loss and API restart do not spawn duplicates or kill the remote run. A provider failure is visible. Accepted commands remain queryable. Recent-history reads are bounded. The first live native integration has redacted evidence.

## M2 — Queue, ownership, recovery and long-chat correctness

Implement queue revisions/config snapshots, two-device races, single-owner process containment, dispatch-unknown handling, snapshot/tail replay, stale approval rejection and recovery actions. Finish the long-chat hot path and search over the seeded fixtures.

**Gate:** concurrency and crash-window tests pass under the fake harness; selected live tests confirm adapter behavior. Host reboot and interrupted side effects are not mislabeled. UI memory/history loading is bounded. Queue draining does not depend on visiting a tab.

## M3 — Complete the three-harness set

Add the Codex app-server and OpenCode server adapters behind the same tested contract. Preserve native capabilities; do not force unsupported steer/fork operations into a fake common API. Record real auth, permissions, model and resumption behavior. Support five mixed active sessions under measured load.

**Gate:** each adapter has an explicit capability/version record and passes its required live smoke suite. A crash in one failure domain leaves unrelated sessions controllable. No hidden change in provider billing or login behavior.

## M4 — Daily workspace and artifacts

Add projects, optional worktrees, safe standalone scratch chats, file/diff inspection, lightweight artifacts and a useful phone review experience. Preserve the intended T3/Codex-inspired UI quality as these surfaces become real. Add a basic terminal only when its lifecycle cannot bypass ownership controls.

**Gate:** Zain can perform a normal multi-project work cycle, inspect changes and handle approvals from either device. Dirty worktrees survive cleanup. Artifacts have provenance and are isolated from control APIs. Projectless chats do not inherit another project's access accidentally.

## M5 — One bounded review workflow

Implement user-triggered Claude implementation → Codex review → explicit fix → verify. Use immutable review inputs, separate review execution ownership, linked results, bounded retries, cancellation propagation and budgets. Native subagent activity is shown only where observable.

**Gate:** a reviewer crash does not lose the implementation session; stale review results are identified; closing clients cannot duplicate a review; no infinite retry/delegation loop. Do not build a workflow canvas.

## M6 — Operational release and local exception

Complete backup/restore, safe upgrades, resource/disk controls, diagnostics and security tests. Add the local Mac environment through the same host contract; verify process lifecycle and offline behavior separately. A Tauri wrapper is optional packaging after the web/PWA daily-driver gates, not a reason to defer mobile.

**Gate:** five-project soak, real reboot, isolated restore, protocol/version mismatch tests and user acceptance pass. Mobile and desktop stay consistent. Local-only native tasks are possible and clearly distinguished from remote work. Release notes list remaining limitations.

## Workstream discipline

One integrator owns contracts and state-machine changes. A UI implementer can work against the fake harness while the runtime path develops. Independent reviewers inspect concurrency/recovery/security changes. Do not start five implementers on the same contracts or worktree simply because five agent subscriptions are available.

Safe parallel work: fixture generation, UI primitives, source/auth investigation, independent test design. Unsafe parallel work: competing queue reducers, database migrations or provider ownership rules without an agreed contract revision.

## Stop and redesign conditions

Block feature expansion if required authentication is not permitted/affordable, native approvals cannot be surfaced safely, owner replacement cannot exclude old execution, or long-history benchmarks fail from unbounded loading. Record the failure and a focused alternative. Do not hide it behind a new frontend or an automatic retry button.

## First useful deliverable

Not “all seven apps combined.” One real conversation, two devices, an ordered durable queue, independently owned execution, honest interruption handling and a representative long-history benchmark. This proves the product's foundation before orchestration and artifacts multiply state.
