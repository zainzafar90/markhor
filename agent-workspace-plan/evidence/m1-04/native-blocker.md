# Native evidence-finalization failure

On 2026-10-23 at 21:18:50.356 UTC, the coordinator attempted the prepared
documentation-only continuation of native Claude session
`eb931c41-fef0-4d5c-b5cb-e4b30fc2fb37` in the Markhor repository.
It reported **`authentication_failed`** with the exact message:

> Not logged in · Please run /login

The wrapper process was PID 40224 and ended after 0.791 seconds with exit 1.
No Read, Edit, Write or Bash tool was invoked. The native terminal reports
`terminal_reason:"api_error"`, `is_error:true`, `permission_denials:[]`.
Its `subtype:"success"` field does not make the operation successful.

This is a known failed, unexecuted repository-edit attempt, not an uncertain
writer. The PID was confirmed absent. The coordinator made no authentication
retry, credential read, login/billing change, policy change or replacement
implementation attempt. The parent subsequently authorized the coordinator to
archive captured results and correct documentation only. Claude remains the
sole implementation writer. Native continuation remains blocked until the user
restores its existing permitted login; this packet does not check that state.

Byte-for-byte reviewed copies, with no secrets present:

- [invocation](native/invocation-browser-evidence.json): complete argv, cwd,
  session, environment **key names only**, and documentation-only scope.
- [stdout](native/stdout-browser-evidence.jsonl): init, synthetic failure and
  terminal records.
- [stderr](native/stderr-browser-evidence.txt): native hardening warning.
- [completion](native/completion-browser-evidence.json) and
  [process marker](native/process-browser-evidence.json).

Native stdout includes cumulative session usage/cost fields. They are retained
as recorded metadata, not evidence of a new charge or a switch to API billing.
No environment values, credential files, auth tokens or unrelated project data
were copied. [artifact-provenance.json](artifact-provenance.json) records hashes.

The original source checkpoint commit message records that final evidence was
still pending at that time. This documentation-only follow-up completes the
authorized evidence maintenance; it does not accept the browser slice or close
M0/M1/native/Linux gates.
