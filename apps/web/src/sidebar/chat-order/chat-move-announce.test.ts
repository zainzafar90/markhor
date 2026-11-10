import assert from "node:assert/strict";
import { test } from "node:test";

import { moveAnnouncement } from "./chat-move-announce.ts";

test("announces the new position out of the run size", () => {
  const run = ["a", "b", "c"];

  assert.equal(
    moveAnnouncement("Fix bug", run, "c", "b", "before"),
    "Moved Fix bug to position 2 of 3",
  );
  assert.equal(
    moveAnnouncement("Fix bug", run, "a", "c", "after"),
    "Moved Fix bug to position 3 of 3",
  );
});
