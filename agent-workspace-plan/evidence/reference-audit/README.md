# Independent targeted reference-source audit

Preserved on 2026-10-23 UTC after the first M0-03 fixture code checkpoint
`c6602c1d5af47ca1ca143e0271ab3bdc443625d9`.

Source supplied by the coordinator:
`/Users/zainzafar/Documents/Codex/2026-10-23/task/markhor-reference-source-audit.md`.
Original source SHA-256: `5d7d6366382a3f2dd4846d0ffd5d00ed41541cebe31ad190baa3a0da953d2fc1`. Bytes: 13088.
Archive SHA-256: `7a5caab0ce8563057a3676e62eca6d4cfacf5eb8b7419da0ff3cb7761beca9f4`. Bytes: 13087.
Only a surplus blank line at EOF was removed to pass Git whitespace checks;
all report content is preserved and the original file was not modified.
[Report](source-audit.md) records all six design-reference codebases and four native
integration repositories, exact revisions and targeted inspected code/test paths.
It is an independent static-inspection report; the repository writer read and
archived it, without rerunning its upstream source investigation.

The earlier `evidence/m0-01/source-inspection.md` and pin scopes describe the
original M0-01 checkpoint. This later report extends that coverage to selected
implementation and test definitions. It is not a whole-codebase audit or runtime
proof. **No reference tests, benchmarks, live providers or ARM64 operations ran.**
Markhor's separate ten new offline fixture self-tests did run; do not conflate them.

## Lessons recorded without expanding implementation

- Orca separates subscription replay from ambiguous mutation replay and rejects
  old-generation callbacks. Future offline fixtures should preserve that distinction.
- DeepSeek projection checkpointing can still traverse complete supplied logs;
  it does not prove bounded loading. Keep Markhor's long-history budgets intact.
- Zeron's inspected recent-crashed-prompt redispatch can repeat external effects;
  Markhor must retain unknown outcomes and avoid automatic resend.
- T3 includes `provider-pi`; whole-product adoption conflicts with the no-Pi boundary.
- OpenCode v2 service defaults prompt delivery to steer. The future adapter must
  explicitly preserve queue-next versus steer semantics; no adapter exists here.
- Claude's native runtime source remains unavailable; SDK example stores are not
  its loop/approval/auth implementation. No proprietary reuse permission is inferred.

These are attributed static observations from the report, not locally reproduced
upstream behavior or an architecture change. Remaining gaps include production
owner/descendant containment, native lifecycle/auth, actual ARM64 compatibility,
full retry/persistence guarantees and measurements. Full application acceptance
statuses and existing host/auth/billing gates are unchanged.
