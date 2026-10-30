import assert from "node:assert/strict";
import { test } from "node:test";

import { confirmationMatches, forceRemoveBody } from "./worktree-typed-confirm.ts";

const work = { branch: "zenro/spike", uncommitted: 3, unpushed: 1 };

test("only the exact branch name confirms", () => {
  assert.equal(confirmationMatches("zenro/spike", "zenro/spike"), true);
  assert.equal(confirmationMatches("zenro/spike ", "zenro/spike"), false);
  assert.equal(confirmationMatches("MARKHOR/spike", "zenro/spike"), false);
});

test("the body carries the shown counts and the typed name", () => {
  assert.deepEqual(forceRemoveBody(work, "zenro/spike"), {
    uncommitted: 3,
    unpushed: 1,
    confirmation: "zenro/spike",
  });
  assert.equal(forceRemoveBody(work, "spike"), null);
});

test("unknown counts never produce a force request", () => {
  assert.equal(forceRemoveBody({ ...work, uncommitted: null }, "zenro/spike"), null);
  assert.equal(forceRemoveBody({ ...work, unpushed: null }, "zenro/spike"), null);
});
