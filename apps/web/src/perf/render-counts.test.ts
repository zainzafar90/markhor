import assert from "node:assert/strict";
import { test } from "node:test";

import { countRender } from "./render-counts.ts";

test("a render is counted only when a probe installed the counter", () => {
  const scope: { markhorRenders?: Record<string, number> } = {};

  countRender("tail", scope);
  assert.equal(scope.markhorRenders, undefined);

  scope.markhorRenders = {};
  countRender("tail", scope);
  countRender("tail", scope);
  countRender("panel", scope);
  assert.deepEqual(scope.markhorRenders, { tail: 2, panel: 1 });
});
