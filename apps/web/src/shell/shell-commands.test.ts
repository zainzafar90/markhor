import assert from "node:assert/strict";
import { test } from "node:test";

import { parseShellCommand } from "./shell-commands.ts";

test("only the four known menu commands pass", () => {
  for (const name of ["back", "forward", "toggle-sidebar", "new-chat"]) {
    assert.equal(parseShellCommand(name), name);
  }

  assert.equal(parseShellCommand("quit"), null);
  assert.equal(parseShellCommand(null), null);
  assert.equal(parseShellCommand({ toString: () => "back" }), null);
});
