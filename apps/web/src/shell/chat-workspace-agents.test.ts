import assert from "node:assert/strict";
import { test } from "node:test";

import { countRunningAgents } from "./chat-workspace.ts";

test("counts only running chats the open chat started", () => {
  const chats = [
    { started_by: "a", status: "running" },
    { started_by: "a", status: "idle" },
    { started_by: "b", status: "running" },
    { status: "running" },
  ] as const;

  assert.equal(countRunningAgents(chats, "a"), 1);
  assert.equal(countRunningAgents([], "a"), 0);
});
