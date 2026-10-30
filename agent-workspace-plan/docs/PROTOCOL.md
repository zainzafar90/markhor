# Commands, queues and synchronization contract

## 1. Command envelope

Proposed request fields: `command_id` (client-generated opaque UUID), `device_id`, `environment_id`, `conversation_id`, `kind`, `payload`, `payload_hash`, `expected_conversation_revision`, optional `expected_run_id` and `expected_binding_generation`, and a client timestamp for display only. Server authorization never trusts the submitted device ID alone.

The command ID persists across retries. The same identity and payload return the original receipt. The same identity with a different payload is a conflict. Two devices generating two different commands are distinct user intentions, even if the text happens to match. The system does not silently deduplicate human prompts by content.

A durable receipt includes server queue position, committed event cursor, resulting revision and acceptance status. Show `Sending` until receipt, then `Queued` or `Running` as established by events. A lost response is resolved by querying/retrying the same command identity, not generating a new one.

## 2. Command and execution states

Command flow:

```text
client draft → submitting → accepted/queued → dispatching
                                      → native accepted → running → terminal
                                      → dispatch_unknown → reconciliation
queued → cancelled
```

`dispatch_unknown` means the native invocation may have happened but its acknowledgement was not durably captured. It is not a synonym for failed and is not automatically requeued.

Run states: `starting`, `running`, `awaiting_approval`, `awaiting_input`, `cancel_requested`, `succeeded`, `failed`, `interrupted`, `unknown`. Connection state is separate: `connected`, `reconnecting`, `offline`. Organization is separate: pinned, archived, title, project association. A chat can be archived while a run exists only through an explicit supported user action; archive is never cancellation.

## 3. Queue semantics

**Queue next:** immutable, ordered command waiting for the entire current native turn to become terminal. A tool boundary, lack of tokens, hidden tab or temporary provider idle event is not by itself turn completion. The adapter must define terminal evidence.

**Steer:** capability-gated action targeted to an exact active run/native turn. A stale target returns a conflict; do not silently convert it to a new queued turn. Codex exposes a distinct steer operation with an expected turn identity [S03]. Other adapters must prove equivalent behavior before showing the action.

**Interrupt:** request cancellation of a precise run. The UI displays `Stopping` until native terminal evidence or an explicit unresolved outcome. Do not dispatch the next message solely because a cancellation API call returned success.

Default drain policy: continue on successful terminal completion. Pause on failure, uncertain dispatch, interruption, unresolved approval/input or ownership reconciliation. The user can explicitly resume a paused queue. Queue execution is server-owned and independent of the visible thread/tab.

Queue edits and reordering use an expected queue revision and are allowed only for items not yet claimed. Two conflicting device edits receive a conflict and the current queue, not last-writer-wins replacement. Preserve origin device and accepted order.

## 4. Settings and model changes

Snapshot effective model, harness, permission policy reference, workspace and relevant settings revision at command acceptance. The UI shows the chosen values on queued items. Changing the default applies to future commands unless the user explicitly edits an eligible queued item.

A completion callback cannot restore old global preferences. A native binding cannot switch harness in place. A model change unsupported by the current native session requires an explicit supported fork/new binding, or rejection; it must not silently reuse incompatible state.

Security changes can restrict a queued command before dispatch. Revoked access or tightened permissions override its earlier permissive snapshot; pause/revalidate and explain why.

## 5. Approvals and questions

Persist the request with provider request ID, native session/run references, owner generation, content fingerprint, options and lifecycle state. An approval is not just another queued prompt.

The first valid decision wins atomically. Retrying the same decision returns the original result. A conflicting later decision is rejected and clients receive resolved state. A response for an old run/owner cannot approve a new tool call. After worker restart, revalidate whether the provider still awaits that exact request; do not replay an approval into a reconstructed request based only on similar text.

No clients connected means the request remains visibly pending within documented limits; it does not imply permission granted. Notifications are a convenience, not the state authority.

## 6. Event synchronization

Each environment maintains a stable identity, journal generation and monotonic committed `event_seq`. Each conversation has its own revision for concurrent modification. Events include schema version, conversation/run/binding references, provider reference where available, causal command ID, timestamp and payload/blob reference.

Bootstrap returns the required projections and watermark H from one consistent read. Then stream committed events strictly after H. An event arriving while bootstrap is in flight is not lost: it remains in the journal and appears in tail replay. Clients apply events idempotently and advance cursors after application.

A gap, expired cursor or restored journal generation produces `resync_required`, never an apparent empty history. The client replaces affected projections from a fresh snapshot. Restoring an older backup changes journal generation so an old device cursor cannot silently skip new events.

SSE is transport, not storage. Client reconnect never starts/resumes a provider by itself. Native provider event streams need not be replayable; our runner journals what it observes and uses provider-native history to reconcile missed content only where documented.

## 7. Mobile/offline rules

Drafts remain device-local in V1. A mobile offline prompt is `Draft — not submitted`; automatic background submission after hours of disconnection is disabled by default. On return, show current environment/session state and require send confirmation for an unsent draft. A command already submitted but lacking its receipt retains its original idempotency identity.

Do not depend on an iPhone keeping a browser tab, WebSocket or service worker alive to run agents. Reconnection always reconstructs from the remote authority. Cache only bounded recent content and clear local data on logout/revocation where possible; server revocation stops further access regardless of local cache state.

## 8. Suggested HTTP surface

These are our proposed endpoints, not upstream APIs:

```text
GET  /v1/environments/:env/snapshot
GET  /v1/environments/:env/events?after=<cursor>
POST /v1/conversations/:id/commands
GET  /v1/commands/:id
GET  /v1/conversations/:id/messages?before=<cursor>&limit=50
GET  /v1/conversations/:id/queue
POST /v1/conversations/:id/queue-edits
POST /v1/approvals/:id/decisions
POST /v1/runs/:id/recovery-actions
GET  /v1/search?q=...&conversation=...
GET  /v1/artifacts/:id
```

Validate schema, auth, size limits, origin and revisions at every mutation. Serve a redacted capability/version document so clients can explain unsupported features.

## 9. Critical transaction algorithm

Under a short write transaction: resolve idempotency; authorize current principal; validate revisions; persist the command and immutable effective configuration; assign queue order; append acceptance event; commit. A separate runner dispatch step conditionally claims the eligible item. Persist dispatch intent before invoking the native process. Persist the native receipt if available. A crash in between enters reconciliation, not an automatic retry.

This guarantees durable command bookkeeping under the stated storage assumptions. It does not guarantee exactly-once execution of tools, deployments, emails or other external side effects.

## 10. M1-01 intake contract (D32; `crates/intake`, verified locally; bounded slice accepted after Sol review of c8fcff3, `evidence/m1-01/review-c8fcff3.md`)

These answer the M0-05 intake questions for this slice only. The full M0-05
freeze remains open.

- **Idempotency scope:** a `command_id` is unique within one environment
  database, across all its conversations and the single owner's devices.
- **Submitted fingerprint:** the server computes SHA-256 over the compact JSON
  array `["markhor.submit.v1", conversation_id, kind, text, settings.model|null,
  settings.permission_policy_ref|null]`.
  - Text bytes are used exactly as sent; there is no trimming or Unicode
    normalization.
  - An absent override is `null` and means "use the default". An explicit value
    equal to the default is a different intent.
  - The server never trusts a client `payload_hash`. If one is sent it must
    match, or the request fails with 400.
- **Excluded from the fingerprint:** `device_id`, `client_timestamp`,
  `expected_conversation_revision` and `expected_run_id`. These are
  observation or transport metadata, so a retry can carry newer values.
- **Origin device:** the origin device is the *authenticated* principal and is
  recorded once, on first acceptance. A submitted `device_id` that differs from
  the principal is rejected with 403.
- **Resolution order** (one `BEGIN IMMEDIATE` transaction):
  1. Look up the ID.
  2. Same fingerprint: return the stored receipt (200, `replayed:true`), even
     when the retry comes from another owner device. The first origin is kept.
  3. Different fingerprint (text, settings, kind or conversation): 409
     `command_id_conflict`. The original is preserved and not disclosed.
  4. A new ID with an unsupported kind (`steer`, `interrupt`): 422, nothing
     stored or queued.
  5. Unknown conversation: 404.
  6. Queue-next is an append. It is accepted at any observed revision up to the
     current one, so two devices observing the same revision both append in
     server order. Only a revision the server never reached is rejected
     (`resync_required`).
  7. Freeze the snapshot of harness, model, policy, workspace and
     settings_revision. Then append the journal event, insert the receipt, the
     queue row and the projection, and commit. Acknowledge (201) only after
     COMMIT.
- **Immutable receipt:** command ID, conversation, kind, fingerprint, origin
  device, `acceptance_state=accepted`, queue position, journal generation,
  event_seq, resulting revision, accepted_at and the snapshot.
  - SQLite triggers forbid UPDATE and DELETE on receipts and events.
  - Mutable status (`queued`, and later states) lives in `queue_items` and is
    returned beside the receipt.
- **Rejections are not durable:** they store nothing and do not bind the ID.
  They are a function of the request and current state.
- **Persistence failure:** 503 `persistence_failed`, `acknowledged:false`, no
  receipt. The client resubmits with the same ID. A replay or a fresh
  acceptance then resolves the outcome.
- **Strict revision equality** is reserved for conditional mutations: settings
  defaults today, and queue edits and reordering later. Settings changes are not
  yet journaled or exposed over HTTP.
- **Transport limits in this slice:** loopback HTTP only, bearer tokens supplied
  by the caller, exact origin allow-list.
- **Environment binding (D33; added for the browser client, pending review):**
  - **Why it is needed:** a different backend can be started at the same
    origin with the same conversation ID and the same token. Without this
    binding, an explicit retry of an old intent would be stored in the wrong
    environment. A client-side check alone cannot close that race, because
    the swap can happen between a GET and the POST.
  - **Read identity:** `GET /v1/environment` returns `{environment_id,
    journal_generation}`. Command replies (`Accepted`) and queue views also
    carry `environment_id`, next to the frozen receipt but not inside it.
  - **Precondition:** an optional `expected_environment_id` in the command
    body. The server checks it first inside the `BEGIN IMMEDIATE`
    transaction, before idempotency lookup. A mismatch is a 409
    `environment_mismatch` with nothing replayed, stored or appended.
  - **Fingerprint unchanged:** the field is transport metadata, so receipts
    and fingerprints stay exactly as they were. Clients that omit it behave as
    before.
  - **Out of scope:** this is not restore-generation handling and not native
    ownership.
- **Client receipt verification:** a browser marks its frozen intent
  accepted only when the receipt's environment, command ID, conversation,
  kind and fingerprint all match. It recomputes the fingerprint above with
  WebCrypto; the fixed vector is in
  `crates/intake/tests/fingerprint_vector.rs`. A gateway 5xx/408/429 is
  treated as unknown, not as "not stored".
- **CORS (INTAKE-02 backend, accepted after review of `85e9028`):** the same exact allow-list
  drives CORS. It never sends `*`, never sends `Allow-Credentials` and uses no
  cookies.
  - **Preflight:** an `OPTIONS` with `Access-Control-Request-Method` is
    answered without a bearer token. It succeeds (204) only when the origin is
    allowed, the path is a real API route, the requested method is that route's
    single method (POST commands, GET command, GET queue), and the requested
    headers are within `authorization, content-type`. Allowed origins get
    max-age 600. Anything else is a 403 with no `Access-Control-Allow-Origin`.
  - **Real requests:** they still require the bearer. An allowed origin
    receives `Access-Control-Allow-Origin` and `Vary: Origin` on every reply.
    Tested statuses: 200/201/400/401/404/405/409/413/415/422. A 503 takes the
    same layer but is not tested with an Origin header. A disallowed origin gets a
    403 with no grant, before auth or storage.
  - Requests without an `Origin` (non-browser clients) are unchanged, except
    that they also get `Vary: Origin`.
