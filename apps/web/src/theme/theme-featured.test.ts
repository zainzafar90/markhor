import assert from "node:assert/strict";
import { test } from "node:test";

import { featuredThemes, namedThemes } from "./theme-named.ts";

test("featured themes are Markhor and Dusk; Night and Paper are the built-ins", () => {
  assert.deepEqual(
    featuredThemes().map((theme) => theme.label),
    ["Markhor", "Dusk"],
  );
});

test("Markhor leads the named list", () => {
  assert.equal(namedThemes()[0]?.name, "markhor");
});
