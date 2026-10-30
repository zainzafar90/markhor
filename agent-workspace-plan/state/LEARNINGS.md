# Durable lessons

- One conversation, native binding and run need separate identities.
- A transcript can survive while native context or a tool process does not.
- Queue-next, steer and interrupt are different contracts.
- A stale heartbeat is not proof of a dead agent; database fencing does not stop an orphan shell.
- Client/UI/API liveness must not own provider execution.
- Long-chat speed requires bounded loading as well as bounded rendering.
- Documentation establishes an integration possibility, not a passed live test or authorized billing route.
- Repository state and evidence must outlive any particular chat or dot task.

- Installed major versions can diverge from mutable docs and `releases/latest`;
  OpenCode 2.0.32 requires its own v2 schema, not the legacy v1 SDK/server pages.
- Code license, documented auth possibility, account entitlement and billing are
  distinct evidence. None can be inferred from a successful version command.
- Even metadata commands may try incidental log/PATH writes. Disposable XDG
  directories can obtain OpenCode version/help without touching the normal store.
- Offline Codex schema generation pins the binary interface without a turn or
  handshake; it proves neither auth nor native lifecycle behavior.

- Fault-setup diagnostics must be separate from native events; otherwise a test
  can accidentally give the app acceptance evidence that a real receipt loss lacks.
- A fake provider must permit a deliberate resend to repeat a simulated effect;
  built-in deduplication could hide a future controller's unsafe retry policy.
- Persist/sync the observable effect before releasing its result barrier; a killed
  child and a surviving external counter provide stronger evidence than an in-memory mock.
- Seeded fixture IDs are string-encoded on JSON output to preserve u64 identity;
  repeatability does not imply global or cross-process session identity.

- The later static reference audit distinguishes subscription replay from ambiguous
  mutation replay, and projection folding checkpoints from bounded log loading.
  Its observations guide future tests; upstream tests/benchmarks were not executed.
- Explicit queue-next/steer selection remains required for a future OpenCode v2
  adapter; a native default must not silently choose Markhor's command semantics.

- A received receipt is not a durable receipt, and a durable receipt is not a
  terminal result. Crash probes must distinguish all three boundaries.
- Sync dispatch intent before exposing an outbound invocation. Restoring an
  unfinished intent must preserve uncertainty without inferring a safe resend.
- Keep controller/provider lifetimes independent in tests. A surviving provider
  may finish an external effect while the controller is absent.
- A restarted observer can consume later actual stdout without resubmitting the
  original command; reconnection and mutation replay require different policies.
- Persisted native identity must come from stdout records, never privileged fault
  diagnostics or the independently inspected counter used as a test oracle.

- A cache window can change while its count stays fixed; anchor restoration must
  depend on window identity, including eviction, not only length.
- Line preview requests must cover the visible range plus overscan at a page edge.
- A virtual DOM does not prove bounded loading; record response bytes/cache size.
- RAF cadence is a rendering diagnostic, not compositor FPS or a final budget pass.
- Separate local native CLI login from SDK embedding/remote hosted auth questions;
  unknown native login state requires a permitted probe, not an invented blocker.

- A harmless prompt can still inherit substantial global instructions/plugin tool
  metadata. Record actual token usage and avoid calling an empty cwd empty context.
- Native CLI stdout may expose a thread ID but no turn ID. Diagnostic log IDs must
  not become authoritative adapter state or prove app-server control semantics.
- Native INFO diagnostics can include account/plugin metadata. Capture only needed
  redacted errors; structured stdout is the probe's outcome evidence.
- A process-group leader can exit while a descendant survives; cleanup must check
  the remaining owned group rather than relying only on child.wait().
- Phase branches organize reviewed stacks; they do not waive ticket dependencies.

- Save structured native observations before cleanup: a cleanup exception must not
  destroy the evidence needed to distinguish terminal, unknown and no dispatch.
- EPERM from process-group inspection means unverified, never process absent.
- A recovered native-store turn ID is not a retained stdout response; label the
  provenance and do not manufacture the missing transport/terminal evidence.
- A short requirements entry point can coexist with detailed acceptance evidence.
  Claude builds, Sol reviews, coordinator controls the sole-writer phase handoff.

- Resolve command identity before kind, auth-derived origin or revision checks.
  Otherwise a retry of an accepted ID can get a misleading "unsupported" or
  "stale" error instead of its receipt or a conflict.
- Validate an existing database before *any* write: DDL with `IF NOT EXISTS` and
  even `PRAGMA journal_mode` mutate a file an older binary should refuse.
- A lost-reply test must prove the first attempt committed (for example by
  capturing the handler's reply after commit). Otherwise "retry returned 201"
  silently passes when the original never ran.
- Queue-next is an append and must not use strict revision equality; reserve
  that for conditional edits.
- A statement abort inside a transaction is not a COMMIT failure. A deferred
  foreign key violated by a trigger makes SQLite fail at COMMIT itself, with no
  production hook.
- "Inspection" of SQLite needs a READ_ONLY handle. A writable handle rolls back
  a hot journal on first read, so it mutates the file before any refusal.
  Observe hot-journal fixtures as raw bytes, never through SQL.
- Approving a command is not the same as granting its filesystem effect. When
  an approved build hits EPERM, record the raw output and stop. A plausible
  cause (such as `/tmp` resolving to `/private/tmp` on macOS) remains a
  hypothesis until verified.
- Cargo's "Downloaded" line is a report, not proof the cache was persisted.
- Sandboxed test runs need read access, not just write access, to tempfile
  fixture directories. When a fixture hits EPERM, stop and request the scoped
  read rather than moving fixtures to evade the denial.
- Cargo stops at the first failing integration binary, so its counts cover
  only the binaries that ran. Report per binary.
- Per-attempt sets do not prove all cross-tab attempts are known: overlapping
  localStorage writes can lose an attempt. Refusals therefore remain unconfirmed;
  only a verified matching receipt or proven conflict settles an identity.
  Hide must re-read persisted proven state rather than trusting a stale caller.
- Node aborting at startup inside a sandbox can be a metadata denial on its
  own stdout target. Diagnose with kernel logs before widening any access.
- Piping a build through `| tail` hides its exit code. Run build and test
  commands directly when recording evidence.
- Network receipt validation does not validate old localStorage bytes. Persisted
  accepted records need their own structural and intent-binding validation;
  corrupt records must stay visible as unreadable, not accepted or discardable.
- Test fixtures that fabricate partial accepted records hide exactly this
  boundary. Build accepted fixtures from a complete receipt bound to the
  record, and derive damaged cases from bytes the real flow stored.
- A store that merges on save must also refuse to overwrite an unreadable
  stored copy; otherwise any stale in-memory copy silently replaces it.
- Checking known body fields while ignoring extras does not preserve an intention.
  Persisted bytes must match the complete frozen envelope before a stale retry
  can merge and send them; receipt mismatch after commit is too late.
