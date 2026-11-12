import assert from "node:assert/strict";
import { test } from "node:test";

import { offlineBuildKey } from "./offline-build-key.ts";

const FILES = [
  { name: "index.html", bytes: "<html>" },
  { name: "push-worker.js", bytes: "self.x = 1" },
];

function prefix(key: string): string {
  return key.split("-")[0] ?? "";
}

test("two builds of the same bytes never share a cache key", () => {
  assert.notEqual(offlineBuildKey(FILES), offlineBuildKey(FILES));
});

test("the key starts with a hash of every file, worker included", () => {
  const changedWorker = [FILES[0]!, { name: "push-worker.js", bytes: "self.x = 2" }];

  assert.equal(prefix(offlineBuildKey(FILES)), prefix(offlineBuildKey(FILES.toReversed())));
  assert.notEqual(prefix(offlineBuildKey(FILES)), prefix(offlineBuildKey(changedWorker)));
  assert.match(offlineBuildKey(FILES), /^[0-9a-f]{16}-[0-9a-f-]{36}$/);
});
