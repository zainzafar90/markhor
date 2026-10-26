import assert from "node:assert/strict";
import { test } from "node:test";

import { endedLabel, openRefusal } from "./terminal-copy.ts";

test("the end reasons read as plain sentences", () => {
  assert.equal(endedLabel({ reason: "exited", exit_code: 0 }), "Ended: the shell exited");
  assert.equal(
    endedLabel({ reason: "exited", exit_code: 2 }),
    "Ended: the shell exited with code 2",
  );
  assert.equal(endedLabel({ reason: "closed", exit_code: null }), "Ended: closed");
  assert.equal(endedLabel({ reason: "idle", exit_code: null }), "Ended: idle too long");
  assert.equal(
    endedLabel({ reason: "chat_archived", exit_code: null }),
    "Ended: the chat was archived",
  );
  assert.equal(
    endedLabel({ reason: "server_stopped", exit_code: null }),
    "Ended: server restarted",
  );
});

test("a gone folder and a full chat each say what to do", () => {
  assert.match(openRefusal("path_not_found", "x"), /folder is gone/);
  assert.equal(
    openRefusal("terminal_limit", "this chat already has 4 terminals"),
    "this chat already has 4 terminals",
  );
});

test("other refusals keep the server's words", () => {
  assert.equal(openRefusal("invalid", "cols too large"), "cols too large");
});
