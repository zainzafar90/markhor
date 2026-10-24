# Architecture specification

This is a proposed design, not a description of an existing implementation.

## 1. Components and lifetimes

```text
Mac web/PWA                         iPhone PWA
        \                            /
        authenticated HTTPS commands + SSE replay
                         |
                 API / static gateway
                         |
          local authenticated IPC / persisted commands
                         |
            environment supervisor (singleton)
                         |
          independent OS-managed session runners
             /              |              \
     Claude bridge      Codex app-server    OpenCode server
             \              |              /
           provider-owned sessions, files and tools

All authoritative application records: environment-local SQLite.
Large outputs: immutable blobs on local disk with hashes.
Native session stores: retained separately, backed up deliberately.
```

The API does not own provider stdio, provider processes or queue draining. Restarting it should only interrupt clients. A runner owns a native session connection and can keep ingesting/committing events while API or supervisor is unavailable. The supervisor discovers runners after restart rather than recreating every apparent active session.

The Linux baseline uses independent systemd service instances for runners, not children whose lifecycle is tied to a gateway unit. Service dependency and cgroup behavior must be tested; ordinary `spawn()` plus a hope about logout is insufficient [S15]. On macOS a later launchd-backed host implementation must satisfy equivalent tests rather than assuming systemd semantics.

## 2. One authority, not one giant process

Each environment has one supervisor owner lock. Each native session binding has one runner owner lock. All components use the same narrow storage library; SQLite serializes database writes, which are short bounded transactions. This is not a promise that only one OS process ever writes the database. Queue claims and transitions are conditional on current revisions/ownership epochs.

A runner holds its kernel-backed session lock for its lifetime. Its service contains its bridge, provider and descendant process tree. On replacement, the old tree must be known stopped or securely reattached. The new runner must not start merely because a heartbeat is old. An ownership epoch rejects stale application commands/events but cannot prevent an orphan shell from contacting the outside world.

The supervisor's duties: command dispatch eligibility, runner discovery/start, resource admission, environment metadata, reconciliation and health. The runner's duties: native connection, approval lifecycle, native event interpretation, durable application events, turn completion evidence and safe shutdown.

## 3. Entities

| Entity | Purpose |
|---|---|
| Environment | Stable host identity, endpoint, capabilities and health |
| Project | Repository metadata; not required for a conversation |
| Workspace | Physical checkout/worktree/scratch path on one environment |
| Conversation | Stable user-facing chat identity; organization separate from execution |
| Native binding | Harness, native session ID, configuration scope, cwd, generation |
| Run | One app-visible turn with native references and outcome |
| Command | Durable user/control action, idempotency identity, ordered queue position |
| Approval | Specific provider request bound to run and owner generation |
| Event | Committed ordered transition or output observation |
| Projection | Rebuildable transcript/sidebar/activity view with watermark |
| Artifact | Hashed output with conversation/run/workspace provenance |
| Device | Authenticated client with revocable access |
| Workflow | Small explicit state machine for a bounded review process |

Never use one ID for conversation, native session and execution run. Do not use a visible tab ID as a session ownership key.

## 4. Environment model

A conversation belongs to exactly one environment. Both clients connect to that authority. Initially that is the remote VPS. A local Mac host is another environment behind the same protocol; cross-environment lists can be merged by the client, but execution is not merged.

There is no multi-master transcript database and no automatic failover. An offline host is shown as offline. Moving a chat between machines requires a future explicit migration/handoff, including compatible native state and files; it is not part of reconnect.

Local and remote clones are not automatically synchronized. Use Git and explicit handoffs. A mobile client cannot execute Mac-only work while the Mac is asleep.

## 5. Storage

SQLite WAL resides on the environment's local filesystem. Do not place the live database on NFS, a cloud-sync folder or a shared volume accessed from multiple hosts. WAL provides concurrent readers but a single writer at a time; long read transactions can delay checkpoints [S14].

Use a durable commit policy for accepted commands and outcome transitions. Batch stream fragments into modest chunks; commit a chunk before broadcasting it as durable. Any provider output lost before commitment must be reconciled from native history where available, otherwise represented as a gap. Do not promise lossless recovery of every token emitted immediately before a power failure.

Maintain `events` as logical append-only application history. Corrections are new events. Materialized projections are rebuildable and versioned. Use a snapshot watermark and replay the tail. Session summaries, recent message pages and FTS indexes are derived views, not proof of native execution.

Large stdout, diffs and attachments are immutable blobs. Write and sync a temporary file, atomically publish it, then commit its metadata. A crash before metadata leaves a garbage-collectable orphan, not a metadata record pointing at an unwritten blob. Deletion uses a retention/tombstone protocol and never removes blobs referenced by active runs.

Native provider files remain provider-owned. Do not casually parse, rewrite or compact private schemas. Store documented identifiers and checkpoint native state using a tested method.

## 6. Transactional boundaries

Command acceptance atomically stores the command, a message/control reference, queue ordering and an acceptance event. Dispatch claims atomically move an eligible item to `dispatching` and allocate a run. A terminal native outcome atomically records the outcome, releases active-run ownership, and makes the next item eligible according to queue policy.

The database transaction cannot atomically include a call into an external native process. That gap is represented by `dispatch_unknown`; see `docs/PROTOCOL.md`. Do not market local transaction guarantees as exactly-once native execution.

Projection writes include a schema version and committed event watermark. A projection never advances beyond committed events. UI readers use a consistent snapshot rather than mixing a newer sidebar with an older run state without marking it.

## 7. Native adapters

Rust can speak Codex's documented app-server protocol and OpenCode's documented local HTTP API directly. A small TypeScript Claude bridge is permitted where needed to preserve the official SDK semantics. This is a native harness adapter, not a new reasoning loop. The final Claude route is gated on auth, approvals and resumption tests [S03–S08].

Preserve provider-specific event names and capability extensions. Do not flatten a provider-specific review, child session or permission request into a generic text message and lose its lifecycle identity.

## 8. Resource and isolation limits

A worktree prevents checkout collisions; it is not a security sandbox. Runners need explicit workspace paths, non-root execution and process-tree resource limits. Preserve native sandbox/permission mechanisms. Unsafe third-party repositories require stronger isolation than a worktree.

The control plane can cap the runs it starts and enforce CPU/RAM limits over contained process trees. It cannot promise a strict global limit of two builds inside arbitrary native tool calls unless an integration intercepts every relevant launch. An optional build broker is a separate proven capability, not an assumed scheduler power.

Native subagent introspection varies. Expose `unknown` when children or detached commands cannot be enumerated. Do not fabricate a complete agent tree.

## 9. Suggested monorepo layout after M0

```text
apps/web/                     shared Mac/mobile React UI
crates/runtime/               supervisor + runner entrypoints
crates/gateway/               authenticated HTTP/SSE boundary
crates/storage/               transactions, migrations, projections
crates/contracts/             types and versioned wire schemas
crates/adapters/               Codex/OpenCode native protocol adapters
bridges/claude/                optional minimal TS SDK bridge
fixtures/                     fake harness, transcripts, outputs
integration/                  restart/concurrency/provider tests
ops/                          host units, backup and upgrade scripts
docs/, spec/, state/          this plan and its evolving evidence
```

This tree is a proposal, not generated application code. Start with fewer crates if boundaries can remain explicit; do not create abstraction layers merely to populate the tree.
