# Zenro INTAKE-02 CORS backend review

Repository: `/Users/zainzafar/projects/fun/zenro`, `phase/m1`.
Commit: `85e902859fe2e4e01fda82ea8bfdcbb33ae48c41`, parent `c8fcff3`.
Working tree clean; captured committed hashes match all reviewed working files.

**Recommend accepting this bounded CORS backend. No actionable code/security
blocker found. Browser and full M1-04 acceptance remain open.**

## Source review

- `src/http/cors.rs:29-42` uses the same exact-origin allow-list as the
  authenticated boundary. Disallowed origins return 403 without a CORS grant,
  before auth or storage. Origin text is not treated as authentication.
- `cors.rs:54-91` handles only OPTIONS plus Access-Control-Request-Method as
  preflight. It requires an allowed origin, known route, that route's method
  and requested headers restricted to Authorization/Content-Type, with
  case-insensitive header names. Public preflight does not call handlers or
  access the database.
- Allowed preflights echo the exact origin, expose the narrow method/header
  grant, use max-age 600, and vary by Origin/request-method/request-headers.
  There is no wildcard or Allow-Credentials grant.
- `src/http/mod.rs:45-54` places CORS outermost, around auth and the explicit
  fallback. Every real API request still goes through the unchanged bearer
  guard. Unknown paths remain authenticated. No-Origin clients retain bearer
  requirements and receive no CORS grant.
- `cors.rs:44-50` wraps success and error replies from the inner router with
  the exact allowed origin and Vary: Origin. This covers the committed handlers
  and extractor errors, including 401/404/405/409/413, without changing their
  persistence/acknowledgement behavior.
- Auth, storage, command identity and loopback binding are unchanged. This is
  compatible with the planned explicit bearer header and fetch's default
  same-origin credentials mode; credentials:include is not granted.

The six added tests exercise real loopback HTTP, with the 413 case using the
router directly. They check preflight grant and denial, no preflight writes,
denied-origin real requests, no-Origin clients, allowed-origin success/replay/
conflict/order/query and readable error responses. Their raw HTTP helpers do
not execute a browser's CORS implementation. No browser acceptance is inferred.

## Captured evidence checked

Independently parsed the native capture identified by the parent. Direct
commands and tool results agree with `evidence/m1-01/cors-backend.md`:

- Initial Cargo test failed with E0716; the temporary request borrows were
  replaced by bound requests. That failed run is not counted as a pass.
- Final Cargo test succeeds with **43 passed**, including the original 37
  plus six new CORS tests, across **12 integration binaries**.
- Final Clippy uses `--all-targets -- -D warnings` and succeeds.
- Final format and format-check succeed; the plan checker reports
  30 requirements / 53 scenarios / 25 tickets / three adapters.
- Native terminal result is success, is_error:false, permission_denials:[];
  wrapper completion is exit 0, duration 408.304 seconds.
- No crate Edit/Write occurs after the final test in the capture; subsequent
  changes are documentation/status. No policy Edit/Write appears in this run.
- Independently ran only read-only Git whitespace inspection:
  `git diff --check c8fcff3 85e9028`, exit 0, no output.

Captured artifact SHA-256:

- `/tmp/zenro-m1-builder/invocation-cors-backend.json`:
  `675bc911cfe4f0c69df4758729773d390844407257c85b9f94fce0af1df5f42f`
- `/tmp/zenro-m1-builder/stdout-cors-backend.jsonl`:
  `a5cb1beb0f109edf35002864fbfa4548e7d41afed6a254598e206ed0db05423f`
- `/tmp/zenro-m1-builder/completion-cors-backend.json`:
  `b3ca3d7a069e8c026b75bf77d2a3e54b58fc1edf6580c45648e8a4b053fa705f`

`captured-command-summary.json` preserves compact observed command/results and
output hashes. `reviewed-manifest.json` preserves file hashes and the 43
committed test definitions; `snapshot/` preserves reviewed committed source.
Two independent static subreviews found no additional blocker.

## Limits and handoff

Two nonblocking P3 notes: `evidence/m1-01/README.md:16-18` still labels the
accepted intake review pending; update its current banner to point to the
accepted review and CORS evidence. `tests/cors_preflight.rs:62` could also assert
the Access-Control-Request-Headers token in Vary; production includes it, so
this is an optional regression assertion rather than a code correction.

The hand-maintained route/method mirror and absent 503-with-Origin assertion
are explicitly disclosed limitations. The 503 response follows the same
outer CORS layer; these do not block this bounded acceptance.

Browser send/retry/query, pending identity across reload, draft behavior and
accepted/queued versus running/completed UI are unimplemented and untested.
The builder reported scope excludes `apps/web/**`, Node commands and evidence
outside M1-01; no browser work or extra grant was attempted. That is a pending
scope decision for the parent, not a newly denied browser operation.

Next remains the separately scoped M1-04 browser intake client. Native runner,
single-owner execution, provider reconciliation, Linux ARM64 and M0/M0-05 gates
remain open. No source/policy edits, builds/tests, browser/provider execution,
new research or denied-operation retry was performed by this reviewer.
