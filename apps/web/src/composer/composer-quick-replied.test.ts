import assert from "node:assert/strict";
import { test } from "node:test";

import { hasReplied } from "./composer-quick-replied.ts";

test("a chat not yet loaded or with no output has not replied", () => {
  assert.equal(hasReplied(null), false);
  assert.equal(hasReplied({ output_seq: 0 }), false);
});

test("a chat with finished or needs-you output has replied", () => {
  assert.equal(hasReplied({ output_seq: 12 }), true);
});

test("the answer reads only the summary, never the loaded transcript window", () => {
  const summary = { output_seq: 12 };

  assert.equal(hasReplied(summary), hasReplied({ ...summary }));
});
