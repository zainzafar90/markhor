import assert from "node:assert/strict";
import { test } from "node:test";

import { confirmationMatches, forceRemoveBody } from "./worktree-typed-confirm.ts";

const work = { branch: "markhor/spike", uncommitted: 3, unpushed: 1 };

test("only the exact branch name confirms", () => {
  assert.equal(confirmationMatches("markhor/spike", "markhor/spike"), true);
  assert.equal(confirmationMatches("markhor/spike ", "markhor/spike"), false);
  assert.equal(confirmationMatches("MARKHOR/spike", "markhor/spike"), false);
});

test("the body carries the shown counts and the typed name", () => {
  assert.deepEqual(forceRemoveBody(work, "markhor/spike"), {
    uncommitted: 3,
    unpushed: 1,
    confirmation: "markhor/spike",
  });
  assert.equal(forceRemoveBody(work, "spike"), null);
});

test("unknown counts never produce a force request", () => {
  assert.equal(forceRemoveBody({ ...work, uncommitted: null }, "markhor/spike"), null);
  assert.equal(forceRemoveBody({ ...work, unpushed: null }, "markhor/spike"), null);
});
