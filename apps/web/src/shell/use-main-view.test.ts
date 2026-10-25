import assert from "node:assert/strict";
import { test } from "node:test";

import { parseMainView } from "./use-main-view.ts";

test("usage links name their server, so one without it opens chat", () => {
  assert.deepEqual(parseMainView("usage\nmac\n"), { kind: "usage", envKey: "mac" });
  assert.deepEqual(parseMainView("usage\n\n"), { kind: "chat" });
});
