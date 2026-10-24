# Phase branch workflow

2026-10-23 user clarified **phase**, not feature. Active phase branch is
`phase/m0`, created from `0aa1c016d285b0b55b4fbe30ad14ef1818731dfb`.

The inspected topology was linear; no merge/rebase/reset was necessary:

```text
main/origin/main 9e76bc4
  → plan/M0-01 commits → chore/baseline-m0-01 50a5855
  → M0-03 commits → feat/m0-03-fake-provider 2fe7b44
  → feat/m0-04-history-baseline 0aa1c01
  → phase/m0 (new active phase stack)
```

All four historical local branches and origin/main remain unchanged. No branch
was deleted or moved, no commit rewritten, no push or integration merge performed.
The historical branch names do not define the workflow for future tickets.

Work bounded tickets within `phase/m0` and commit coherently. When M0 has a
reviewed checkpoint appropriate for the next phase, create `phase/m1` from that
exact commit and record it as the base. M1 retains existing plan dependencies,
especially M1-01 → M0-05; a branch name cannot waive a milestone gate. Later phases
stack in the same way. No M1 branch is created before review selects its base.

M0-04 remains safely checkpointed/in progress. The current bounded task is
M0-02 local exploratory CLI evidence under D29, not a production adapter or Linux
acceptance. Root instructions and HANDOFF now discover this workflow.

Later checkpoint: D30's one Mac public app-server attempt is unknown after cleanup/
capture failure; D31 now hands primary building to Claude, Sol reviewing and the
coordinator assigning. This writer remains on phase/m0 and creates no phase/m1.
Select the final checkpoint's exact HEAD after review; keep original dependencies
and unresolved M0/Linux gates explicit when authorizing the working vertical slice.

## phase/m1

The coordinator created `phase/m1` from the reviewed phase/m0 handoff
checkpoint `27d8f912ac3b7b4adee1eb6e6d51ff8a84858d38` ("docs: preserve native
probe checklist wording"). `phase/m0` and all earlier branches are preserved.
Under D31's build-first workflow, native Claude (session eb931c41) is the sole
writer, Sol reviews read-only, and the coordinator assigns tasks and
stages/commits. The first M1 slice is M1-01 durable intake
(`evidence/m1-01/README.md`). The branch name does not waive M1-01 → M0-05 or
the open M0/Linux gates.
