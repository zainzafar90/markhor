import assert from "node:assert/strict";
import { test } from "node:test";

import { fileImageKey, fileTextKey, readKeysFor } from "./file-read-keys.ts";

test("a text read of the chat folder keeps its old key", () => {
  assert.deepEqual(fileTextKey("mac", "c1", "a.ts", null), ["env", "mac", "file", "c1", "a.ts"]);
});

test("the same path in a reference folder is another file", () => {
  assert.notDeepEqual(
    fileTextKey("mac", "c1", "a.ts", "/refs"),
    fileTextKey("mac", "c1", "a.ts", null),
  );
  assert.notDeepEqual(
    fileImageKey("mac", "c1", "a.png", "/refs"),
    fileImageKey("mac", "c1", "a.png", null),
  );
});

test("a text file and an image of one path never share a cache entry", () => {
  assert.notDeepEqual(fileTextKey("mac", "c1", "a", null), fileImageKey("mac", "c1", "a", null));
});

test("a changed file refreshes both of its reads", () => {
  assert.equal(readKeysFor("mac", "c1", "a.png", null).length, 2);
});
