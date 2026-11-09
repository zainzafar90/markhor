# Notices

Parts of this crate are adapted from deesign's `crates/harness/src/opencode/`, which is carried
from Zeron (MIT License, Copyright (c) 2026 Wing). The code was rewritten, not copied verbatim.
Auto-resume and the fence/relay sandboxing were not carried over.

- `src/opencode-launch.rs`, `src/opencode-auth.rs`, `src/opencode-ready.rs`: the `opencode serve --port --hostname 127.0.0.1`
  launch, the `OPENCODE_PASSWORD` / `OPENCODE_SERVER_PASSWORD` HTTP Basic scheme with user
  `opencode`, and the version-bearing `GET /api/info` readiness probe (from `mod.rs`, `Server::spawn_with`
  and `Protocol::detect`).
- `src/api.rs`, `src/opencode-http.rs`: the v2 routes (`POST /api/session` with `location.directory`,
  `GET /api/session/{id}`, `POST /api/session/{id}/model`, `/prompt`, `/interrupt`,
  `/permission/{id}/reply` with `decision`) and the percent-encoded `x-opencode-directory`
  header (from `mod.rs`).
- `src/opencode-wire.rs`, `src/opencode-payload.rs`: the v2 `/api/event` vocabulary (`session.execution.*`,
  `session.step.*`, `session.text.delta`, `session.reasoning.delta`, `session.tool.*`,
  `permission.asked`, `session.created`), the tool id keyed by message and call id, and per-step
  tokens from `session.step.ended` instead of the cumulative `session.usage.updated` (from
  `mod.rs` `normalize_v2_frame` and `src/opencode/tests.rs`).
- `src/opencode-sse.rs`: the `Accept: text/event-stream` requirement and `data:` line parsing (from
  `mod.rs` `bus_task` and `stream_bus.rs`); bounded reply sizes follow `http_limits.rs`.
- `tests/fixtures/fake-opencode.py` and `tests/fixtures/scenarios/*.json`: the idea of a scripted
  fake server with the frame shapes above (from `tests/opencode.rs` and `src/opencode/tests.rs`).

Steer and image input follow T3 Code's OpenCode v2 adapter (`packages/provider-opencode/src/server/v2/adapter.ts`):
a `delivery: "steer"` prompt with a caller-chosen `msg_` id, `session.inbox.delivered` / `cancelled`,
`DELETE /api/session/{id}/inbox/{inboxID}` for stranded steers, a completed end held while steers are
enqueued, and `files: [{uri: "file:///…", name}]` on the first prompt.

`src/session-fork.rs` moves a fork that landed outside the chat's directory with `POST /api/session/{id}/move`, as
T3 Code's `forkThread` does (`packages/provider-opencode/src/server/v2/adapter.ts`).

`src/history-read.rs` pages a fork pin's search through `message.list` with no message cap, as T3 Code's `userMessages`
does (`packages/provider-opencode/src/server/v2/adapter.ts`); ours keeps ids only and pages 200, not 100.

`src/command-api.rs` lists OpenCode's commands with `GET /api/command` and runs a listed `/name args` with
`POST /api/session/{id}/command`, as T3 Code does (`packages/provider-opencode/src/server/v2/adapter.ts`, `commandOf`).
`tests/fixtures/t3/command-list.json` and `tests/fixtures/t3/command-real.json` are trimmed from T3 Code's recorded
`apps/server/src/orchestration-v2/testkit/fixtures/opencode2_command/opencode_transcript.ndjson` and are used by
`tests/opencode/opencode-commands.rs`.

`src/command-files.rs` reads OpenCode's own command files for an idle adapter (`{command,commands}/**/*.md` in the global
and `.opencode` folders, `command` entries in `opencode.json`) the way OpenCode does (anomalyco/opencode,
`packages/core/src/config/plugin/command.ts` and `discovery.ts`, MIT License); not from T3 Code.

`src/model-list-live.rs` reads `GET /api/model` for the chat's folder through the `location[directory]` query on the one
shared server, as T3 Code's `model.list({ location })` does (`packages/provider-opencode/src/server/v2/adapter.ts`;
recorded in `opencode2_command/opencode_transcript.ndjson`, used by `tests/opencode/model-folder.rs`).

`src/fork-boundary.rs` refuses a fork whose cut prompt is missing from OpenCode's history, as T3 Code's `forkThread`
and `boundaryAfter` only cut at prompts it holds (`packages/provider-opencode/src/server/v2/adapter.ts`).

`src/fork-cut.rs` cuts a fork where the kept turn ends, at the first later prompt OpenCode holds, as T3 Code's
`boundaryAfter` does (`packages/provider-opencode/src/server/v2/adapter.ts`); tested by `tests/opencode/fork-kept.rs`.

`src/model-list.rs` reads a model's window as `limit.input`, else `limit.context`, as T3 Code does
(`packages/provider-opencode/src/server/v2/adapter.ts`, `readModels`).

`src/model-list-images.rs` reads a model's image support from `capabilities.input` as T3 Code does
(`packages/provider-opencode/src/server/openCode2Catalog.ts` and its test).

`tests/fixtures/t3/*.json`: scenarios converted from T3 Code (MIT) recorded OpenCode transcripts
(`apps/server/src/orchestration-v2/testkit/fixtures/opencode2_interrupt` and
`opencode2_resume_after_restart`), used by `tests/opencode/t3-wire.rs`.

Request and message schemas (`delivery`, `SessionInterruptResponse`, `Session.Message.*`,
`Permission.Source`, `TokenUsage.Info`) follow OpenCode's own `packages/protocol/openapi.json` at
`843a6c514e606b436a7fe713422ace0a93ad3d61` (anomalyco/opencode, MIT License).

MIT License text: Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal in the Software
without restriction, including without limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to
whom the Software is furnished to do so, subject to the following conditions: The above
copyright notice and this permission notice shall be included in all copies or substantial
portions of the Software. THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR
A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE
LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
IN THE SOFTWARE.
