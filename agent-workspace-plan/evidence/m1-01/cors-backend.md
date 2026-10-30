# INTAKE-02 backend: strict CORS on the intake boundary (pending Sol review)

This is the backend half of INTAKE-02, which enables M1-04. It is **not**
accepted until Sol reviews it, and it is **not** a browser or two-device
slice. Native Claude builder session `eb931c41-fef0-4d5c-b5cb-e4b30fc2fb37`
(Claude Code 2.1.309) built it from starting HEAD
`c8fcff3929323c2850087fd78915b11492e288c1`. The toolchain and the temporary
cache and fixture-read policy are unchanged from
[verified-build-24bb835.md](verified-build-24bb835.md); no policy or grant
changed in this pass.

## Code

- `src/http/cors.rs` (new, outermost layer):
  - It uses the exact-origin allow-list the auth guard already uses, and
    echoes the origin exactly. It never sends `*`, never sends
    `Access-Control-Allow-Credentials` and uses no cookies; bearer tokens
    travel in `Authorization`.
  - **Preflight** (`OPTIONS` plus `Access-Control-Request-Method`) is answered
    without a bearer token. It returns 204 only for an allowed origin, a real
    route, that route's single method and headers within `authorization,
    content-type`. Allowed origins also get `Max-Age: 600` and
    `Vary: Origin, Access-Control-Request-Method,
    Access-Control-Request-Headers`. Anything else is a 403 with no grant.
  - **Real requests** pass through the unchanged guard. For an allowed origin,
    the reply always gets the exact `Access-Control-Allow-Origin` and
    `Vary: Origin`, on success and error alike. A disallowed origin gets a 403
    `origin_rejected` with no grant, before auth or storage.
  - A request with no `Origin` header is unchanged apart from `Vary: Origin`.
- `src/http/mod.rs`:
  - CORS is layered outermost.
  - An explicit `fallback` was added, so unknown paths also pass through the
    guard and CORS layers (authenticated 404 `not_found`).
- `src/http/handlers.rs`: added the `not_found` handler.
- Tests:
  - `tests/support/http.rs` gained per-request extra headers, plus a
    `send_full`/`Reply` that exposes response headers. Existing callers are
    unchanged.
  - New `tests/cors_preflight.rs` (2 tests), `tests/cors_requests.rs` (3)
    and `tests/cors_denials.rs` (1).
- No new dependency. No change to auth, storage, identity or the existing 37
  tests and their assertions.

## What the new tests cover (real loopback socket unless noted)

- An allowed preflight for each route and method, with no token: exact headers
  and no credentials. Header names are case-insensitive, and an empty header
  list is fine.
- Refused preflights, each with no grant and no storage effect:
  - Origins that are not exact: other scheme, host or port, and `null`.
  - Wrong methods for a route.
  - Headers outside `authorization` and `content-type` (`x-device-id`,
    `cookie`).
  - Unknown, trailing-slash or extra-segment paths.
- An allowed-origin browser flow, granted throughout:
  - A send returns 201. A same-ID retry returns 200 with `replayed:true` and
    the identical receipt.
  - A query from the other device returns the same receipt with status
    `queued`.
  - A changed payload under the same ID returns 409 `command_id_conflict`.
  - Concurrent distinct Mac and phone sends both get 201, ordered at
    positions 2 and 3, and the queue view shows them.
- Allowed-origin error replies carry the grant: 401, 400, 415, 422, 404
  (unknown conversation, unknown command, unknown route) and 405. The 413
  case is tested through the router via `tower::oneshot`. None of these
  touches storage.
- Disallowed-origin real POSTs with a valid token get a 403 with no grant and
  no rows. A no-Origin client still gets 201 with `Vary: Origin`.

## Commands and results (direct, no pipelines)

| Step | Command | Result |
|---|---|---|
| 1 | `CARGO_HOME=/tmp/markhor-m1-builder/cargo-home cargo test --manifest-path crates/intake/Cargo.toml` | **Exit 101**: a genuine compile error, E0716 (a temporary borrowed across `tokio::join!` in the new `cors_requests.rs`). Fixed by binding the requests first |
| 2 | same | Exit 0, 43 passed (pre-format source) |
| 3 | `CARGO_HOME=… cargo clippy --manifest-path crates/intake/Cargo.toml --all-targets -- -D warnings` | Exit 0 |
| 4 | `cargo fmt …`, then `--check`, then Clippy, then test | fmt reformatted 3 new files. All exit 0; 43 passed |
| 5 | Split the disallowed-origin test into `cors_denials.rs`, because `cors_requests.rs` was 202 lines after formatting. No assertion changes | — |
| 6 | `cargo fmt …`, `cargo fmt … --check`, Clippy, `cargo test` on the final source | **All exit 0. 43 passed, 0 failed** |
| 7 | `python3 agent-workspace-plan/tools/check_plan.py`, after the doc edits | PASSED: 30 requirements, 53 scenarios, 25 tickets, 3 adapters (plan consistency only) |

Final per-binary results:

| Binary | Passed |
|---|---|
| `cors_denials` | 1 |
| `cors_preflight` | 2 |
| `cors_requests` | 3 |
| `hot_journal` | 2 |
| `http_boundary` | 4 |
| `http_durability` | 4 |
| `http_identity` | 4 |
| `identity` | 7 |
| `open_guard` | 4 |
| `ordering` | 5 |
| `persistence_failure` | 2 |
| `projection` | 5 |
| **Total** | **43** (0 failed; lib/bin/doc targets 0 tests) |

The known non-fatal `xcrun_db` / `DVTFilePathFSEvents` linker warnings appear
on every link. No new permission or filesystem denial occurred.

## Limits

- Preflight route matching (`route_method`) mirrors the router by hand. The
  tests pin both sides, but a new route needs both updated.
- 503 is not tested together with an Origin header; it takes the same layer.
- Bearer tokens are still in-memory and supplied by the caller. There is no
  device enrolment or TLS; the server binds loopback only.

## BLOCKED: the browser client half of INTAKE-02

The temporary policy allows edits only to `crates/intake/**` and the M1-01
docs. It does **not** allow edits to `apps/web/**`, Node commands, or
evidence outside M1-01. The parent forbade extra grants, and none were
requested or used. So the following is unbuilt, pending the parent's scope
decision:
- The browser send/retry/query client.
- Keeping a pending command's identity across a reload.
- Lost-response retry in the browser.
- The UI distinction between accepted/queued and running/completed.
- Disconnected unsent drafts that never auto-submit.

Nothing was placed under `crates/intake` to work around this. The existing
app (`apps/web/src/transcript/transcript-api.ts`) uses same-origin `fetch`.
A future client on the Vite origin would send `Authorization: Bearer` with
the default `credentials: "same-origin"`, which matches this policy.
