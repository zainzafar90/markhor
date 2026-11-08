# OpenCode server quirks not yet handled

Quirks of the OpenCode server that Markhor does not yet handle or test. Checked against the code on 2026-11-08.

- OpenCode can start a run on its own (a woken parent after a sub-agent ends). Markhor shows nothing for it; only the next turn's busy check (`session-busy.rs`) blocks on it. Unhandled.
- A dead provider can leave a prompt with no session frame at all. Only the 45 s quiet check and the 600 s silence limit catch it; there is no short bound from accepted prompt to first frame. Unhandled.
- A first start can fail with "database is locked" while OpenCode migrates. `server-start.rs` spawns once and does not retry; only the model list CLI retries this. Unhandled.
- A cold start with many plugins or MCP servers can pass 30 s. The start limit is a fixed 30 s in `opencode-adapter.rs` with no override. Unhandled.
- An inherited `OPENCODE_SERVER_USERNAME` makes OpenCode answer 401. `opencode-launch.rs` sets the password variables but not the username. Unhandled.
- A fresh server can list no models for a moment. `model-list.rs` asks once and does not repeat on an empty list. Unhandled.
- A child session created while the event stream was down is not found on reconnect; `approval-recover.rs` lists asks only for sessions already watched. Unhandled.
- A failed form reply is tried once and logged (`approval-drive.rs`); a permission reply retries only "database is locked", twice. Other transient errors are not retried and a not-found answer is not treated as settled. Unhandled.
- A provider failure with no session id is dropped by `opencode-wire.rs`, so a global error is never shown to a running turn. Unhandled.
- Markhor's permission rules go last and win over the user's `deny` rules from `opencode.json` in Auto-accept-edits and Full access (`opencode-reference.rs`, `turn-controls.rs`). Unhandled.
- A running server lists models for the asked folder: `GET /api/model?location[directory]=<folder>` plus the directory header, on the one shared server (no second `opencode serve`). Only T3's recorded `model.list` backs the query form; not run against a live OpenCode. An idle server lists from the CLI in that folder.
- A bare leading slash text whose name `GET /api/command` lists (read with the chat folder, 5 s limit) goes to `POST /api/session/{id}/command` with `{name, text}`; the reply carries no message id, so the turn has no prompt anchor and a reconcile of its slash text is Unknown, never NotStarted (`command-api.rs`). An unlisted name, a failed list read or an image goes as plain prompt text. The command list is read only from a running server; an idle adapter lists `/compact` alone (no server is started to read it). Recorded against 2.0.18 in T3's `opencode2_command`; not run against a live OpenCode.
- Tool output is not capped in events or the database. Only the 16 MiB SSE frame and 32 MiB reply limits apply (`opencode-sse.rs`, `opencode-http.rs`). Unhandled.
