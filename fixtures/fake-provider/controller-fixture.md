# Test-only controller process

This offline fixture is separate from the fake provider. Tests own both as sibling
processes, retain provider pipes across controller death, and relay only provider
stdout JSON through the controller's `event` input. The controller never spawns,
resumes, kills or opens the store/counter of a provider. This is not a production
gateway, session supervisor, SQLite journal or final Zenro protocol.

```sh
cargo run --offline --manifest-path fixtures/fake-provider/Cargo.toml --bin zenro-fixture-controller -- --state /tmp/your-test-directory/controller-state
```

The provider source remains standard-library-only. The test-only controller and
JSON assertions use exact serde 1.0.229 / serde_json 1.0.151 pins, with registry
checksums in Cargo.lock. After the locked dependency fetch, all checks run offline.

## Trusted test-control input

One control line per stdin record. `event ` wraps a **complete, unchanged native
stdout JSON object**; it never wraps provider stderr diagnostics. The wrapper is
a test transport so native text cannot be interpreted as controller commands.

| Control | Action |
|---|---|
| `dispatch 9 plain` / `dispatch 9 approval` | Sync one dispatch intent, then pause before send |
| `send` | Once per newly created intent, emit `submit 9 <mode>` on stdout |
| `event <JSON>` | Validate native identity/order and hold next state only in memory |
| `persist` | Write/sync that received state before reporting its persistence barrier |
| `quit` / input EOF | Exit without inventing a native outcome |
| `crash` | Abrupt controller-only exit 87; tests also use actual OS kill |

Controller stdout contains **outbound provider commands only**. Tests relay an
explicit initial command and record it. State/transport diagnostics use stderr:
`controller.ready`, `controller.before_send`, `controller.sent`,
`controller.received <type>`, `controller.persisted <type>` or `controller.error`.
Those diagnostics coordinate fault injection; they are not provider evidence.

On receiving native JSON, the durable file is unchanged until `persist`.
Every persisted native observation retains the complete raw event. Command/run
identity must match; approvals must match their persisted request; allowed event
order is checked. Wrong identities, diagnostic event types, out-of-order or
malformed records fail closed with exit 2. Acknowledgement is optional because
receipt loss is an explicit fixture capability. Only a persisted terminal event
establishes succeeded/denied outcome.

## Restart behavior

State is an explicit versioned JSON fixture file under an OS-exclusive file lock.
Intent is written and `sync_all` completes before outbound send is eligible.
On opening any unfinished intent, the controller writes/syncs `unknown` **before
ready**. Previously persisted native IDs/raw events remain; an unpersisted receipt
is not reconstructed. Every subsequent restart retains that unknown outcome.
Persisted terminal state remains terminal. No restart emits any command, and a
restored controller cannot invoke `send` or create another intent. There is no
automatic resend, resume, queue drain or retry loop.

A restarted controller can observe later stdout events from the surviving provider
and persist an explicit terminal result without reinvoking it. State never reads
the external counter or provider diagnostics to infer missing execution evidence.
The tests inspect those independently as fault oracles only.

## Deliberate bounds

One intent, at most five native events, a 64 KiB state-file read bound and a fixed
synthetic provider schema. No general history, pagination, native session binding,
client transport replay, controller generation protocol, approval-decision sender
or user recovery UI exists. Duplicate/out-of-order native event replay is rejected,
not reconciled. No second command can be scheduled after this one-intent fixture.

The JSON file is rewritten in place at controlled barriers. Tests prove actual
process kill/restart at receive-versus-persist boundaries, not arbitrary syscall
window or power-loss atomicity. A corrupt/empty/torn existing file is rejected,
never reset or silently replayed. These storage semantics are a fixture limitation,
not a proposal to replace application SQLite.

The eight controller self-tests cover independent death, persisted unknown and
zero restart commands, provider survival/counter preservation, reconnect without
reinvocation, terminal persistence, identity/diagnostic rejection, corruption and
exclusive controller ownership. Alongside provider regressions there are twenty
subprocess self-tests. Full T06/T14/T19 remain not_run; native/auth/ARM64 gates
remain blocked. See [evidence](../../agent-workspace-plan/evidence/m0-03-controller/README.md).
