import assert from "node:assert/strict";
import { test } from "node:test";

import { memoryStorage } from "../send/send-test-kit.ts";
import { createUnsentStore } from "./resend-unsent-store.ts";

const REQUEST = {
  command_id: "01920000-0000-7000-8000-000000000001",
  block_id: "cmd:a",
  expected: 4,
};

test("edited words stop being the retry, so the server cannot refuse them", () => {
  const retryOf = "01890a5d-ac96-774b-bcce-b302099a8057";
  const store = createUnsentStore(memoryStorage());
  const held = store.begin("c1", "one", REQUEST, undefined, retryOf).record;

  assert.equal(store.settle("c1", held.id, "one").record.retryOf, retryOf);
  assert.equal(store.settle("c1", held.id, "two").record.retryOf, null);
});
