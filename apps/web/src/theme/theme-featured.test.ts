import assert from "node:assert/strict";
import { test } from "node:test";

import { featuredThemes } from "./theme-named.ts";

test("featured themes are Dusk alone; Night and Paper are the built-ins", () => {
  assert.deepEqual(
    featuredThemes().map((theme) => theme.label),
    ["Dusk"],
  );
});
