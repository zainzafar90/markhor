# Initial source-inspection coverage and targeted reuse gaps

Coverage date: 2026-10-23 UTC. Evidence checkpoint: `a9ea2181581d081e617796c82f4bbb7ce00b036f`.
This ledger records the initial M0-01 coverage at `50a5855`, not the later audit.
A subsequent independent [targeted static audit](../reference-audit/source-audit.md)
adds selected implementation/test-definition inspection across all ten repositories.
It was archived after M0-03's first fixture commit; no reference tests or benchmarks
were executed. The pre-audit gaps below are historical; consult the later report
for addressed traces and residual limits. No complete codebase audit is claimed.

This addendum classifies work already performed; no new source-research pass ran.
A URL, commit, license or protocol type does **not** establish understanding of a
repository's implementation, reliability or performance. No complete reference
codebase was inspected. No third-party implementation was borrowed.

## Six reference codebases: metadata/license pins only

For all six below, M0-01 fetched repository metadata, default-branch commit and
top-level license text. **No implementation file, test suite, dependency tree or
remote architecture-document body was inspected by this execution.** Reading
summaries in the imported plan does not expand that coverage. The source-document
paths below are existing plan entry points, not newly verified files at the pin.

| Reference / exact pinned commit | Repository paths actually read | Original plan reference URLs |
|---|---|---|
| T3 · `66ee628e0875b2b735b199f42e6151e347833637` | `LICENSE` only | [S17](https://github.com/pingdotgg/t3code) |
| Zeron · `dd0c36fa3ec1e269a630562179e655b1ed26f0a0` | `LICENSE` only | [S11](https://github.com/zeronsh/zeron/blob/main/ARCHITECTURE.md) |
| Emdash · `029ef2cc1f718120086c1dcf7690fb4d5227694d` | `LICENSE.md` only | [S12](https://github.com/generalaction/emdash) |
| Orca · `4ed7fb08af74b48813b1ef99facb3cdbdd297b2a` | `LICENSE` only | [S13](https://github.com/stablyai/orca) |
| Pi · `36be9c612e64082a4f0d4d0a94706c38ecbc20a1` | `LICENSE` only | [S18](https://github.com/earendil-works/pi) |
| DeepSeek Harness · `687f282e8625c6b8d11ff58211a90524be2e4317` | `LICENSE` only | [S09/S19](https://github.com/deepseek-ai/deepseek-harness/blob/master/packages/session/session-projection-cache/README.md) |

DeepSeek Harness's second original plan entry is
[S19 persistence](https://github.com/deepseek-ai/deepseek-harness/blob/master/docs/subsystems/persistence.md).
Zeron's `ARCHITECTURE.md`, DeepSeek Harness's
`packages/session/session-projection-cache/README.md`, and
`docs/subsystems/persistence.md` were referenced by the original plan; they were
not re-fetched or traced into implementation in M0-01. The MIT/Apache labels are
top-level observations, not dependency/asset clearance. Full license hashes and
links are in `document-pins.json` and `source-pins.json`.

## Native integration sources: narrower actual inspection

### Codex

Selected release source: `6aaac694803004a63c6f393d153c96d22521a6b9` (`rust-v0.164.0`).
Schema files fetched/parsed and selected methods/fields inspected by the
read-only researcher (not every definition individually):

- `codex-rs/app-server-protocol/schema/json/ClientRequest.json`
- `codex-rs/app-server-protocol/schema/json/ServerNotification.json`
- `codex-rs/app-server-protocol/schema/json/ServerRequest.json`
- `LICENSE`, `NOTICE`; release/tag/tree metadata.

Root independently fetched/hashed ClientRequest and license/NOTICE, generated
320 default JSON schema files from installed 0.164.0 offline, and retained selected
schema/bundle hashes. Bundle paths and hashes are in `schema-pins.json`; generation
is not inspection of every type's semantics. Local `bin/codex.js` was resolved and
hashed, and installed `package.json` metadata was read; the wrapper was not audited.
Original plan: [S03 app-server docs](https://learn.chatgpt.com/docs/app-server).
The app-server engine, native store, queue/dispatch, child-process containment and
recovery implementations/tests were **not** audited. Protocol shape cannot prove
acknowledgement-gap reconciliation, approval races or crash-safe native resume.

### Claude Code and TypeScript SDK

Claude Code public release/docs repository pin:
`65823ec0034ed0aa0266bc43903fefd3ff94a327` (`v2.1.309`). Inspected `LICENSE.md`,
release metadata, official docs and installed CLI help/version. The native runtime
is proprietary; its implementation was **not available or inspected**.

SDK repository pin: `82e441ed7669834e2f33e436e4e1c3a4f660a4ca`.
Inspected repository `LICENSE.md`, selected `CHANGELOG.md` version evidence, and
npm package `@anthropic-ai/claude-agent-sdk@0.3.309` metadata/declarations.
The root inspected selected declarations in `package/sdk.d.ts` (query/control,
history, session, result/stream and usage types); package/type hashes are retained.
Other declarations were enumerated/hashed, not exhaustively analyzed.
No SDK JavaScript implementation was audited, installed or executed. Registry
`gitHead` is absent; repository-to-package build identity is unproven.

Original plan: [S04 SDK overview](https://code.claude.com/docs/en/agent-sdk/overview),
[S05 sessions](https://code.claude.com/docs/en/agent-sdk/sessions),
[S06 user input](https://code.claude.com/docs/en/agent-sdk/user-input),
[S16 legal](https://code.claude.com/docs/en/legal-and-compliance),
[S20 hosting](https://code.claude.com/docs/en/agent-sdk/hosting).
These are documentation/interface evidence, not source proof of CLI/SDK parity,
auth entitlement, native defaults or recovery guarantees.

### OpenCode 2.0.32

User-selected installed version; source commit
`843a6c514e606b436a7fe713422ace0a93ad3d61`.
Root parsed/hashed `packages/protocol/openapi.json`; the read-only OpenCode
researcher additionally inspected selected protocol/schema/auth/provider/startup
source files. Exact confirmed file coverage is recorded below; this is narrow
source reading, not a whole implementation or test audit.

Fully fetched and read by the researcher:

- `LICENSE`, `packages/cli/package.json`, `packages/sdk/package.json`.
- `packages/cli/src/commands/handlers/serve.ts`, `packages/server/src/auth.ts`,
  `packages/server/src/options.ts`, `packages/server/src/pairing.ts`,
  `packages/server/src/handlers/event.ts`, `packages/protocol/src/groups/event.ts`.
- `packages/schema/src/session-status-event.ts`, `packages/schema/src/session-inbox.ts`,
  `packages/schema/src/durable-event-manifest.ts`, `packages/schema/src/event-manifest.ts`,
  `packages/schema/src/event-log.ts`, `packages/ai/src/providers/deepseek.ts`.

Fully fetched, selected lines/contracts inspected (not a full-file audit):

- `packages/cli/src/server-process.ts`: password/options/startup output.
- `packages/server/src/middleware/authorization.ts`: Basic/cookie/authorization paths.
- `packages/protocol/src/groups/session.ts`: prompt/resume/steer, inbox, history,
  parent linkage, context, interrupt and log contracts.
- `packages/schema/src/session-event.ts`: selected model/execution/tool/usage types.
- `packages/schema/src/session-message.ts`: selected assistant/tool/idle declarations.

OpenAPI was completely fetched/parsed; route inventory and selected event,
prompt, interrupt, pagination, session-log, identity/inbox/terminal/usage contracts
were inspected. Not every schema definition was read. Test filenames appeared in
tree listings, but test contents were neither fetched nor inspected.

Original plan: [S07 server](https://opencode.ai/docs/server/) and
[S08 SDK](https://opencode.ai/docs/sdk/). Those mutable pages describe the legacy
interface; they are not the selected v2 implementation contract. Selected reads
support v2 route/type, volatile-event, experimental-log, steer-target and auth
boundary observations. They do not prove durable prompt admission, exactly-once
external effects, ownership, process termination, log retention or crash recovery.
No OpenCode server, live turn, credentials or implementation tests were run.

## Complete original plan reference map

All 20 original source IDs are covered here. “Plan summary only” means its remote
body was not re-fetched during M0-01; the imported ledger was read locally.

| Source | Existing plan URL | M0-01 inspection extent |
|---|---|---|
| S01 Dot continuity | https://help.openai.com/en/articles/20001530-getting-started-with-your-dot | Plan summary only; no implementation source |
| S02 AGENTS discovery | https://learn.chatgpt.com/docs/agent-configuration/agents-md | Plan summary only; actual root discovery tested separately by T50 |
| S03 Codex | https://learn.chatgpt.com/docs/app-server | Docs + selected schemas; scope above |
| S04 Claude SDK | https://code.claude.com/docs/en/agent-sdk/overview | Docs + SDK declarations, not JS implementation |
| S05 Claude sessions | https://code.claude.com/docs/en/agent-sdk/sessions | Documentation, not runtime proof |
| S06 Claude input | https://code.claude.com/docs/en/agent-sdk/user-input | Documentation, not approval test |
| S07 OpenCode server | https://opencode.ai/docs/server/ | Legacy docs; selected v2 source inspection above |
| S08 OpenCode SDK | https://opencode.ai/docs/sdk/ | Legacy docs; v2 schema/manifests above |
| S09 DeepSeek projection | https://github.com/deepseek-ai/deepseek-harness/blob/master/packages/session/session-projection-cache/README.md | Plan summary + repo/license pin only |
| S10 DeepSeek cache | https://api-docs.deepseek.com/guides/kv_cache/ | Plan summary only; pricing research does not inspect caching implementation |
| S11 Zeron | https://github.com/zeronsh/zeron/blob/main/ARCHITECTURE.md | Plan summary + repo/license pin only |
| S12 Emdash | https://github.com/generalaction/emdash | Repo/license pin only |
| S13 Orca | https://github.com/stablyai/orca | Repo/license pin only |
| S14 SQLite WAL | https://www.sqlite.org/wal.html | Plan summary only; no SQLite source or target test |
| S15 systemd | https://www.freedesktop.org/software/systemd/man/systemd.kill.html | Plan summary only; no systemd source or host test |
| S16 Claude legal | https://code.claude.com/docs/en/legal-and-compliance | Dated public documentation; no account entitlement inference |
| S17 T3 | https://github.com/pingdotgg/t3code | Repo/license pin only |
| S18 Pi | https://github.com/earendil-works/pi | Repo/license pin only; no runtime adoption |
| S19 DeepSeek persistence | https://github.com/deepseek-ai/deepseek-harness/blob/master/docs/subsystems/persistence.md | Plan summary + repo/license pin only |
| S20 Claude hosting | https://code.claude.com/docs/en/agent-sdk/hosting | Documentation, not native lifecycle test |

## Targeted source-review gaps before borrowing behavior

These are bounded follow-up inspections tied to a proposed reuse. Exact code/test
paths must first be discovered from the pinned tree; filenames below are not
invented architecture. No framework/fork comparison or whole-repo audit is needed.

| Reference | First bounded trace needed before claiming or borrowing its behavior |
|---|---|
| T3 | Follow one send through command/queue ownership, persistence and reconnect; separately trace transcript subscription/store/render updates and long-history loading. Identify real tests and failure cases; measure before adopting performance claims. Paths not yet discovered. |
| Zeron | Verify pinned `ARCHITECTURE.md`, then trace engine session/event/storage boundary and viewport pagination/virtualization/cache invalidation. Inspect lifecycle/concurrency tests and build assumptions before selecting code. Implementation paths not discovered. |
| Emdash | Locate one native adapter and its event/approval/cancel/resume path; trace workspace/worktree creation and dirty cleanup guards. Inspect ownership/restart tests and dependencies before borrowing. Paths not discovered. |
| Orca | Trace client reconnect/mobile state back to server session authority, authentication and execution lifetime; inspect replay/attach/duplicate-owner and host-restart tests. Paths not discovered. |
| DeepSeek Harness | Verify the two cited docs at the pin; trace checkpoint watermark, replay, invalidation/schema version and persistence owner into code/tests. Do not adopt a cache or lease before checking crash/concurrency behavior. Implementation paths not discovered. |
| Pi | If a specific session/branching concept is useful, inspect only its serialized identities/events and focused tests. Record conceptual adaptation; runtime dependency and replacement loop remain excluded. Paths not discovered. |
| Codex | Before adapter implementation, trace required requests into handlers/native store/approval resolution and find lifecycle tests. Pin request/notification ordering and query limitations; later authorized probes must validate behavior. |
| Claude | Resolve permitted native CLI-versus-SDK route first; inspect only relevant publicly available bridge code/types, then authorized lifecycle probes. Do not imply source audit of the proprietary loop or substitute API billing. |
| OpenCode | Trace selected v2 prompt admission, active-turn/steer ownership, terminal projection and experimental log persistence/replay into handlers/storage/tests; verify auth isolation and process death behavior without assuming schema guarantees. |

For any actual reuse, record exact source paths/commit, boundaries/callers,
applicable license and notices, dependencies, behavior differences and a focused
regression/failure test. If the trace contradicts the plan, record the discrepancy
before adapting it. Schema collection alone cannot close these review gaps.
SQLite/systemd and DeepSeek context caching remain documentation references
[S14](https://www.sqlite.org/wal.html),
[S15](https://www.freedesktop.org/software/systemd/man/systemd.kill.html),
[S10](https://api-docs.deepseek.com/guides/kv_cache/); no source implementation audit
or target-host behavior validation of those systems occurred here.

## Checkpoint effect

No acceptance status changes: T01 blocked, T50 process-only checkpoint passed,
T51 not_run, all native runtime results unknown. M0-03 may proceed only after the
coordinator's scoped dependency disposition; these unreviewed references are not
required to build a deterministic fake harness from Markhor's own written contracts.
