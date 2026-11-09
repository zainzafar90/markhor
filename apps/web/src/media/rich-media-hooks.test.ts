import assert from "node:assert/strict";
import { test } from "node:test";

import { readyUrl } from "./rich-media-hooks.ts";

test("only a ready load owns a url, so loading cleanup never revokes it", () => {
  assert.equal(readyUrl({ kind: "ready", url: "blob:a" }), "blob:a");
  assert.equal(readyUrl({ kind: "loading" }), null);
  assert.equal(readyUrl({ kind: "idle" }), null);
});
