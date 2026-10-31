import assert from "node:assert/strict";
import { test } from "node:test";

import { readForceRemove } from "./worktree-edit-contract.ts";

test("force removal carries the person's typed branch confirmation", () => {
  const request = { uncommitted: 2, unpushed: 1, confirmation: "markhor/my-work" };

  assert.deepEqual(readForceRemove(request), request);
  assert.throws(() => readForceRemove({ ...request, confirmation: 123 }));
});
