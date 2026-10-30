> Historical pre-probe assignment. Current outcome and user-directed next build
> are in state/STATUS.md, evidence/m0-02-mac/appserver-checkpoint.md and
> BASIC_REQUIREMENTS.md. Do not repeat a native prompt from this old assignment.

# Next smallest native Mac slice and queue acceptance path

2026-10-23 coordinator direction: stop M0-04 at its current safe checkpoint.
Reliable queuing on slow links is the central motivation. Pi is excluded from the
current implementation scope to control work, not rejected forever. Do not add Pi
now or redesign the architecture. D27 records this priority/scope clarification.

## Exact next assignment proposed: M0-02 local native CLI boundary

Use installed Codex 0.164.0 first for one smallest real process/JSON probe. Create a
fresh isolated `/tmp/markhor-native-probe.<unique>` directory, retain existing native
login/config/permission/billing flows, and launch the unmodified binary once:

```text
codex exec --json --skip-git-repo-check --cd <isolated-probe-directory>
  "Reply with exactly MARKHOR_OK. Do not use tools or read/write files."
```

This command shape was checked against actual installed `codex exec --help`
(exit0; incidental PATH-alias permission warning). **No prompt was run here.**
Use a bounded subprocess adapter to capture raw native stdout event types,
thread/run identities, terminal evidence, errors, timing and exit status. Do not
read/copy token files, print credential environment, force model/billing changes,
bypass approvals, or retry a possibly accepted prompt. Stop on auth/entitlement
failure and report the actual native error without credential material.

Then one separately bounded lifecycle probe can test native session resume/cancel
against exact IDs after installed-help/schema confirmation. Start with Codex JSON
boundary, then Claude's native CLI and installed OpenCode v2 interfaces; do not
substitute an SDK or legacy OpenCode docs. Keep every provider result distinct.

## What truly blocks auth today

No actual installed native CLI authentication failure has been observed: login and
live use were previously outside authority. The coordinator now authorizes harmless
synthetic local probes using existing permitted login. Unknown account state is a
probe result to establish, not an invented policy prohibition on all local CLIs.

The pinned Claude legal documentation permits an end user to use the unmodified
native binary through its own login. The separate **third-party SDK embedding**
subscription route remains unestablished; it does not by itself block that CLI
probe. Never use Claude `--bare` as a silent login-preserving default.
Codex's **hosted/remote app-server** auth applicability and SIWC registration/token
lifecycle are separate from a local unmodified CLI using its existing permitted
login. Local probing does not select a remote production auth route.
OpenCode's active provider/entitlement/billing are unverified; do not select a new
provider or create credentials/server pairing to make a test pass.
See `m0-01/sources-and-auth.md` for authoritative pinned URLs and exact caveats.

## Slow-link queue proof after native boundaries are established

1. M0-02 records actual native accept/terminal/session/control semantics on Mac.
   Local evidence must remain separate from Linux ARM64 T01/host acceptance.
2. M0-05 freezes initial native contracts after its dependencies/review gates;
   unresolved target-host gates require explicit coordinator disposition, not
   silent bypass. M1-01 depends on M0-05 in the existing plan.
3. M1-01's smallest product slice: SQLite durable idempotent command intake behind
   a real adapter boundary; two synthetic clients submit the same command ID under
   delayed/lost HTTP receipts, then query/retry that identity. One committed receipt,
   original payload immutable, no native redispatch from client retry.
4. M1-02/03 prove independent native runner lifetime and one real Claude vertical
   slice. Client/API death cannot become a provider restart. One owner lock and
   verified process/descendant disposition precede replacement.
5. M2-01 orders concurrent distinct commands and proves queue-next waits for full
   native terminal evidence; it never silently steers. Snapshot model/config, reject
   stale controls and approval identities; interrupted/unknown pauses the queue.
6. M2-02/03 test uncertain native send, side effects, restart/reconnect and replay.
   No blind resend; durable unknown remains visible until supported reconciliation
   or explicit intervention. OS process containment and live-provider evidence are
   required; a passing fixture does not prove production exactly-once effects.

Fault injection belongs to the app/test transport: delay replies, discard one
receipt, reconnect clients, race duplicate submissions. Do not change OS network
or security settings. Record native dispatch count and actual terminal/unknown
outcome across each injected failure. T06/T07/T08/T09/T12-T20/T28 and ownership
T52 remain mapped to their existing tickets; none is passed by the current UI.

This is a concrete next assignment/readback, not another rewritten engineering
plan or authority to begin native work before the coordinator assigns the slice.
