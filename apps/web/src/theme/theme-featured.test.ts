import assert from "node:assert/strict";
import { test } from "node:test";

import { featuredThemes, namedThemes } from "./theme-named.ts";

test("Markhor is the only featured theme; the rest live in Settings", () => {
  assert.deepEqual(
    featuredThemes().map((theme) => theme.label),
    ["Markhor"],
  );
});

test("Markhor leads the named list", () => {
  assert.equal(namedThemes()[0]?.name, "markhor");
});
