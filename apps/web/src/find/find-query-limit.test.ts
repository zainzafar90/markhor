import assert from "node:assert/strict";
import { test } from "node:test";

import { clipQuery, findWords } from "./find-match.ts";

test("queries over 32 words visibly clip to the phrase the server searches", () => {
  const raw = Array.from({ length: 34 }, (_, at) => `w${at}`).join(" ");
  const clipped = clipQuery(raw);

  assert.equal(clipped.cut, true);
  assert.equal(clipped.query, raw.split(" ").slice(0, 32).join(" "));
  assert.equal(findWords(clipped.query).length, 32);
});
