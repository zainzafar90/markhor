# Bounded app-server source and test checkpoint

2026-10-23 UTC; D30; installed Codex 0.164.0, source
`6aaac694803004a63c6f393d153c96d22521a6b9` (rust-v0.164.0).
Selected generated nonexperimental schemas and actual hashes are in
`appserver-schemas.json`. Generator exited0; the bundle is not vendored or a
complete schema validator. Existing M0-01 license/source pins remain applicable.

The request boundary is native stdio JSONL: no `jsonrpc` header. Correlate
initialize response before initialized notification; then one thread/start and
one turn/start. Native v2 item types are camelCase. Native turn/completed may be
completed, interrupted or failed; only matching thread/turn IDs and completed
status with the exact assistant reply qualify for this small probe.

Request IDs have an independent namespace from server requests. A message with
method+id stops this no-tool probe without a response/permission grant. No auth
refresh, attestation or tool-response implementation was added. Interleaved
notifications are projected and identities checked against the correlated native
responses, including notifications arriving before those responses.

Each mutation intent is fsynced before send. Exclusive attempt/intent files,
single dispatch and no retry preserve an unknown outcome after interruption.
These files are a bounded probe journal, not production intake/persistence.
The same JSONL pipe supplies identities, reply and terminal state. Stderr supplies
byte counts only, never state, context, account metadata or credentials.

Context narrowing is deliberately limited. At the pinned revision:

- [config.schema.json](https://github.com/openai/codex/blob/6aaac694803004a63c6f393d153c96d22521a6b9/codex-rs/core/config.schema.json#L8173)
  defines project_doc_max_bytes with minimum0/default32768.
- [agents_md.rs](https://github.com/openai/codex/blob/6aaac694803004a63c6f393d153c96d22521a6b9/codex-rs/core/src/agents_md.rs#L62)
  and line124 return before project discovery/read at0.
- [agents_md_manager.rs](https://github.com/openai/codex/blob/6aaac694803004a63c6f393d153c96d22521a6b9/codex-rs/core/src/agents_md_manager.rs#L117)
  independently merges global/user/thread-provider instructions. Lines173-175
  distinguish those from repository discovery. Global skills/plugins/MCP remain
  inherited. disabledPluginIds is explicitly not capability filtering in this
  version; baseInstructions is not overridden. No personal config was inspected.

These were targeted static inspections using generated local schema and pinned
public source, not upstream tests or complete repository understanding. The
read-only reviewer found no remaining blocker for this bounded flow, and ran no
provider/tests. One shell public-source fetch failed DNS; official web source
inspection supplied the cited paths. No auth operation was denied.

Actual pre-live checks:

```sh
python3 -m unittest discover -s integration/native-probe -p 'test_*.py'
python3 agent-workspace-plan/tools/check_plan.py
git diff --check
```

19 tests passed (8 prior CLI,11 app-server/flow),3.878s. Subprocess tests use the
Python interpreter only, not a provider. One first draft malformed-trailer test
failed because its omitted threadId triggered the earlier valid-ID guard; the
fixture now supplies threadId and exercises null-turn cleanup. No native retry
or prompt was used to fix it. The plan checker passed 30/53/25/3; diff check clean.
These are probe tests, not full T03/native queue acceptance.

Live evidence is recorded separately after the one authorized dispatch. No
resume/steer/cancel, permission question, durable queue, slow link, Linux ARM64,
global-context isolation or detached-descendant containment is proved here.

## Post-run correction

The real attempt at c24f1ed failed during cleanup and lost its in-memory capture.
See appserver-checkpoint.md; it remains unknown. A pre-cleanup fsynced projection
and cleanup-error fallback now retain unknown instead of losing the journal.
Final 21 synthetic tests pass (4.352s); no live rerun verified the correction.
