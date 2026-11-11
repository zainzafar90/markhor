import assert from "node:assert/strict";
import { test } from "node:test";

import { readyUrl, urlOwner } from "./rich-media-hooks.ts";

test("only a ready load owns a url, so loading cleanup never revokes it", () => {
  assert.equal(readyUrl({ kind: "ready", url: "blob:a", size: 1, linked: false }), "blob:a");
  assert.equal(readyUrl({ kind: "loading" }), null);
  assert.equal(readyUrl({ kind: "idle" }), null);
});

test("a url made before any render is revoked on release and on replace", () => {
  const revoked: string[] = [];
  let n = 0;
  const owner = urlOwner(
    () => `blob:${++n}`,
    (url) => revoked.push(url),
  );

  owner.own(new Blob(["a"]));
  owner.own(new Blob(["b"]));
  owner.release();
  owner.release();
  assert.deepEqual(revoked, ["blob:1", "blob:2"]);
});
