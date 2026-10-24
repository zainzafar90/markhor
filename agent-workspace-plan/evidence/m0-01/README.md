# M0-01 evidence checkpoint

Date: 2026-10-23 UTC. Branch: `chore/baseline-m0-01`.
Starting HEAD: `9e76bc4b91138629a138a27145139417a91bf621`.
Unchanged import: `004c10f`; root discovery/name/readback: `8f7a031`.
This packet is committed by the subsequent M0-01 evidence commit; obtain its
exact identity with `git log -1 --format=%H -- agent-workspace-plan/evidence/m0-01`.

M0-01 definition of done: record permitted routes, sources, versions, licenses and
unresolved gates; no invented compatibility. Evidence is ready for coordinator
review; the ticket remains blocked on auth/host/live gates. M0 is not complete.

| File | Evidence |
|---|---|
| [local-inventory.md](local-inventory.md) | Actual Mac metadata commands; credentials uninspected |
| [sources-and-auth.md](sources-and-auth.md) | Auth/billing candidates, licenses, source discrepancies |
| [source-pins.json](source-pins.json) | Ten repositories, exact revisions, release selections and inspection scope |
| [source-inspection.md](source-inspection.md) | Actual inspected files versus pins; original reference URLs and targeted gaps before reuse |
| [schema-pins.json](schema-pins.json) | Protocol/package/license SHA-256 pins and scope |
| [document-pins.json](document-pins.json) | Dated public documentation/license fingerprints |
| [capabilities.md](capabilities.md) | All 45 capability dispositions with route-specific limits |
| [commands-and-checks.md](commands-and-checks.md) | Commands actually run and failures |
| [acceptance.md](acceptance.md) | T01/T50/T51 disposition and unresolved gate owners |
| [fresh-agent-readback.md](fresh-agent-readback.md) | Actual context-free handoff execution for T50 |

No application, live provider turn, target Linux host test, performance result,
deployment or push exists. No account entitlement, active auth mode or balance
was inspected. Do not infer the installed Mac tools are target-host pins.

Full schemas/source packages were read or generated temporarily, without install
or execution of downloaded code. The repository keeps hashes and immutable URLs,
not copies of those implementations. `MANIFEST.json` belongs to the original
import at `004c10f`; use Git history for later revisions.
