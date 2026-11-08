# Notice

The pi RPC driver in this crate is a rewrite of the native pi driver in deesign
(`crates/harness/src/pi/`, including its `PROTOCOL.md`).

deesign is licensed under the MIT License:

```
MIT License

Copyright (c) 2026 Wing

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

`tests/fixtures/t3/real-turn.jsonl` is trimmed from the T3 Code (MIT) recorded pi transcript
`apps/server/src/orchestration-v2/testkit/fixtures/simple/pi_transcript.ndjson` and is used by
`tests/pi/t3-wire.rs`.

`tests/fixtures/t3/compact-too-small.jsonl` and `tests/fixtures/t3/compact-real.jsonl` are trimmed from the T3 Code (MIT) recorded pi transcript
`apps/server/src/orchestration-v2/testkit/fixtures/pi_compaction/pi_transcript.ndjson` and are used by `tests/pi/t3-compaction.rs`;
the idle `get_state` shape in the `src/session-state.rs` tests comes from the same recording.

Test shapes in `src/session-state.rs` (idle `get_state`, `get_session_stats.sessionId`) and `src/pi-history.rs` (`compaction` entry) come from the same recording.
The `auto_retry_start` and `auto_retry_end` shapes in `src/normalize-tests.rs` come from `packages/provider-pi/src/server/adapter.test.ts`.

The `get_commands` skill shape in the `src/command-list.rs` tests comes from `packages/provider-pi/src/server/commands.test.ts`.
