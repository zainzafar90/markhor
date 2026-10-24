# Engineering debt

No production application exists yet. Fixture limitations are recorded below;
planned later milestones are not falsely labeled as bugs already shipped.

For each conscious deferral record: ID; severity; affected requirement/test; location; reason; risk; owner; date; resolution condition. Never defer known duplicate execution, unsafe approvals or silent data-loss behavior as cosmetic polish.

## M0-01 evidence deferral

| ID | Severity / impact | Location / reason / risk | Owner / date / resolution |
|---|---|---|---|
| EVID-01 | Low; R27 continuity, future schema fixture reuse | `evidence/m0-01/*-pins.json`: full upstream schema/type bundles and mutable documentation bodies are not vendored. Immutable URLs, hashes and selected generator hashes are retained; source availability/network is still needed to reconstruct. This is evidence packaging debt, not an implemented adapter defect or a waived auth/ARM64 gate. | Coordinator; 2026-10-23; capture licensed, verified offline fixtures/snapshots before adapter contract freeze in M0-05 |

No known execution/approval/data-loss bug is deferred. Open auth, host and live
validation gates remain blockers in OPEN_QUESTIONS and acceptance, not debt waivers.


## M0-03 first fixture slice

No application defect or execution-safety invariant was waived. The fixture's
in-place counter is intentionally a simulated side-effect store, with only
controlled pre/post-sync process-crash evidence. Arbitrary-write-window/power-loss
atomicity, native session persistence and application reconciliation remain outside
this slice; they are explicit limitations in `evidence/m0-03/README.md`, not passed
scenarios or silent production shortcuts. No additional implementation debt is
registered. EVID-01 remains open for future contract-freeze evidence packaging.

## M0-03 separate-controller fixture

| ID | Severity / impact | Location / reason / risk | Owner / date / resolution |
|---|---|---|---|
| FIXTURE-01 | Medium fixture limitation; R14, T14/T19 | `fixtures/fake-provider/src/controller/store.rs` and `src/counter.rs` rewrite files in place. Tests kill at controlled pre/post-sync barriers only; arbitrary syscall windows/power loss can corrupt a fixture store. Existing corrupt state fails closed, with no reset/resend. This is not production persistence or a waived acceptance gate. | Coordinator; 2026-10-23; before testing arbitrary storage-write crashes, add an appropriate crash-safe fixture store or application SQLite boundary and corresponding fault tests. |

One-intent bounds, rejected native replay and absent generation/approval recovery
remain explicit slice limits. No known duplicate-execution or unsafe approval bug
is deferred.

## M0-04 checkpoint limits

The fixture HTTP/SQLite reader is read-only test infrastructure, not production
Rust storage/gateway code. Plain escaped Markdown, no full copy/search/streaming,
fixed fixture identities and limited measurements are explicit baseline bounds.
Remaining browser scenarios were stopped by coordinator direction, recorded as
unverified in evidence and T22/T24/T25, not hidden as production passes. No known
execution/queue safety bug was waived. FIXTURE-01 and EVID-01 remain open.

## M0-02 exploratory probe limits

The single native CLI probe is not the planned Codex app-server adapter. Native
turn-ID controls, resume/cancel/steer, permission questions, detached-descendant
containment and slow-link queue integration remain untested M0/implementation
gates, not waived safety bugs. CLI global metadata inflated input context; isolated
cwd does not prove an empty native prompt. Post-run diagnostic projection was
hardened without a second live prompt. EVID-01/FIXTURE-01 remain unchanged.

## Native app-server checkpoint

The first real probe lost its in-memory stdout capture when cleanup raised EPERM;
that attempt is quarantined as unknown. A pre-cleanup journal and error fallback
are now tested synthetically, with no live rerun. Original process-tree termination
cannot be established from missing PID/PGID and cwd inspection. Do not reuse this
probe as a production owner or native reconciliation implementation. These are
explicit integration gates, not deferred duplicate-execution bugs in shipped code.
The next build must preserve receipt/dispatch evidence independently of cleanup.
EVID-01 and FIXTURE-01 remain open; no safety acceptance requirement is waived.

## M1 intake checkpoints and remaining deferrals

| ID | Severity / impact | Location / reason / risk | Owner / date / resolution |
|---|---|---|---|
| INTAKE-01 | **RESOLVED 2026-10-23 UTC.** Was High; blocked all M1-01 tests | `cargo test` 37/37 passed, Clippy `-D warnings` exit 0 and fmt `--check` exit 0, after temporary user-approved cache-path and fixture-read policy changes (`evidence/m1-01/verified-build-24bb835.md`). Earlier uncompiled and failed attempts are historical (`evidence/m1-01/build-attempt-8a0421d.md`). | Coordinator/Claude; 2026-10-23; resolved; bounded intake accepted after Sol review at c8fcff3 |
| INTAKE-02 | Medium; R11/R23, T20/T29 | Backend CORS accepted at `85e9028`. Browser/environment binding/fixture source `3109aca` has 34 Node / 49 Rust passes and bounded real desktop QA (`evidence/m1-04/`). Sol holds this slice for INTAKE-06 below. Refusals remain unconfirmed until a matching receipt or proven conflict; a retry alone never settles them. Mobile and physical-offline evidence remain unverified; `route_method` still mirrors the router manually. Earlier scope/cache/startup blockers are historical. | Claude/coordinator; 2026-10-23; fix INTAKE-06 and obtain Sol re-review, then separately assigned mobile/native gates; keep refusal retention conservative |
| INTAKE-03 | Medium; R12/R11, T30 | `Store::update_defaults` is library-only and does not journal. Multi-device settings changes would not be replayable. Queued snapshots are unaffected. | Claude; 2026-10-23; before exposing settings, journal the change with revision/binding/capability checks |
| INTAKE-04 | Medium; R03/R23 | Model/policy overrides are only syntax-checked | Claude; 2026-10-23; native integration validates overrides against adapter capabilities and the live security policy before dispatch |
| INTAKE-05 | Low; R23 | Device tokens are in memory, read from a 0600 file supplied by the caller. No enrolment, persistent revocation or TLS; loopback only. | Coordinator; 2026-10-23; before any non-loopback exposure, a reviewed device-auth design |
| INTAKE-06 | **Body-binding fix implemented; acceptance held pending Sol final re-review**; R11/R24, recovery | Sol closed the receipt/state cases on `60e9875` but found extra executable body settings. Native Claude now binds exact `freezeIntent` bytes; model/policy cases fail before fix and pass afterward, with a direct zero-submit assertion. Final64 Node/49 Rust plus all checks pass at implementation `8a552c9`. Coordinator desktop smoke preserves15 invalid records exactly across reload/connect, observes no invalid POST/accepted/action, and verifies valid Send/reload/Hide. See `evidence/m1-04/body-binding-repair.md` and `browser-body-smoke.md`. | Claude/coordinator; 2026-10-24 UTC; Sol final re-review remains required. Atomic stale-action proof is module-level; no mobile/physical-offline/native/M0/M1 acceptance. |

No duplicate-acceptance or unacknowledged-commit behavior is deferred. Dispatch,
ownership and unknown-outcome handling have not been implemented, and they are
not waived.
