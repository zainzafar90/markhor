# One-attempt native Mac Codex probe

M0-02 local exploration only; this is not the planned app-server adapter, a queue
or full T03. The native binary owns its existing login, config, model and session
store. This harness never reads config/credential files or credential environment
values and never supplies model, billing, sandbox or auth overrides.

Tests run without a provider:

```sh
python3 -m unittest discover -s integration/native-probe -p 'test_*.py'
```

A live run requires separate explicit authorization and `--run-live`:

```text
python3 integration/native-probe/codex-probe.py --run-live --out <new-evidence-directory>
```

There is no default live test, retry loop or fallback to API billing. An exclusive
synced attempt file prevents reuse of an existing evidence directory. Version
must be0.164.0 and native `login status` must report ChatGPT; raw login-status text
is discarded. A different/unverified route stops before any prompt. This gate
reports the native status; it does not independently audit billing/account terms.

A fresh empty `/tmp/zenro-native-probe.*` cwd receives one fixed no-tool prompt.
No repository/files/stdin text are supplied. Native global instructions, plugin/
MCP metadata and normal session-store writes are inherited; empty cwd does not
mean empty total model context. No global settings are changed. The initial real
probe returned31,904 input tokens despite the short prompt; do not hide that cost.

The process runs in its own OS group, with120 s deadline,1 MiB per-stream and64 KiB
line bounds. Timeout, unexpected tool items, malformed output, absent/out-of-order
terminal evidence or uncertain group cleanup produce unknown, never a retry.
Group cleanup kills surviving members after leader exit; it is not OS containment
of descendants that detach into other groups, nor production ownership proof.

Success requires exactly one actual thread ID, ordered thread/turn start, the
exact expected assistant message, one terminal completion and exit 0. Missing CLI
turn IDs stay missing. Native stdout JSON alone determines this outcome; stderr
can never fill identity/terminal gaps. Tool absence means no tool item observed,
not a proof of every native internal operation.

Events use an explicit structural projection: native type/IDs and numeric usage,
exact synthetic reply, redacted native errors; other fields/text omitted. Current
code discards incidental INFO/plugin/account diagnostics and retains only bounded
redacted errors. Actual run source was c64759b; its broader redacted stderr capture
was sanitized before evidence commit. Diagnostic hardening and two new tests came
afterward; the live prompt was not repeated.

Eight self-tests cover false success, actual-ID preservation, malformed/tool input,
redaction, terminal ordering, timeout descendants, incidental diagnostics and the
exclusive guard. These harness checks are not native lifecycle acceptance.

## App-server slice

`appserver-probe.py --run-live --out <new-directory>` is a separately authorized
one-turn native stdio probe. It initializes, starts one thread in a fresh scratch
directory and starts one fixed no-tool turn. It does not implement an adapter
service, permission handling, queue, reconnect, resume, steer or cancel. Native
stdout supplies both thread and turn IDs. Per-thread project_doc_max_bytes=0
suppresses repository discovery only; global context remains inherited. No
personal config, native base instructions, auth/model/security defaults change.

The exclusive journal, bounded framing, correlated IDs, unexpected server-request
stop and post-terminal drain fail closed without retry. See
`agent-workspace-plan/evidence/m0-02-mac/appserver-source.md` for exact schema/source
coverage and checks. All 21 offline tests run with the command above; no provider
starts unless the separate live entry point is explicitly invoked.

The first real app-server attempt at c24f1ed is unknown after cleanup/capture
failure. Post-run code checkpoints before cleanup and preserves failures as unknown;
these changes were tested synthetically only. No new native attempt is authorized
by this README. Read appserver-checkpoint.md before considering any continuation.
