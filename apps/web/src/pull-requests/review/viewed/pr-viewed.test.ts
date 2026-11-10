import assert from "node:assert/strict";
import { test } from "node:test";

import { parseViewed, serializeViewed, viewedKey, withViewed } from "./pr-viewed.ts";

test("marks round-trip for the same head only", () => {
  const raw = serializeViewed("h1", new Set(["a.ts", "b.ts"]));

  assert.deepEqual([...parseViewed(raw, "h1")], ["a.ts", "b.ts"]);
  assert.equal(parseViewed(raw, "h2").size, 0);
});

test("bad stored data reads as nothing viewed", () => {
  for (const raw of [null, "", "{", "[]", '{"head":"h","paths":5}', '{"head":"h"}']) {
    assert.equal(parseViewed(raw, "h").size, 0, String(raw));
  }

  assert.deepEqual([...parseViewed('{"head":"h","paths":["a",3]}', "h")], ["a"]);
});

test("toggling copies and keys name the pull request", () => {
  const first = new Set(["a"]);

  assert.deepEqual([...withViewed(first, "b", true)], ["a", "b"]);
  assert.deepEqual([...withViewed(first, "a", false)], []);
  assert.equal(first.size, 1);
  assert.equal(viewedKey("p", 7), "markhor.pr-viewed.p.7");
});
