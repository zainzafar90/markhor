import assert from "node:assert/strict";
import { test } from "node:test";

import { fileNameOf, middleTruncate } from "./show-file-name.ts";

test("the name is the last path part", () => {
  assert.equal(fileNameOf("a/b/c.png"), "c.png");
  assert.equal(fileNameOf("c.png"), "c.png");
});

test("a short name stays whole", () => {
  assert.equal(middleTruncate("hero.png"), "hero.png");
});

test("a long name keeps its start and its extension", () => {
  const cut = middleTruncate("screenshot-2026-11-14-login-page.png");

  assert.equal(cut.length, 22);
  assert.ok(cut.startsWith("screenshot"));
  assert.ok(cut.endsWith("page.png"));
  assert.ok(cut.includes("…"));
});
