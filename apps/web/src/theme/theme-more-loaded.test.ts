import assert from "node:assert/strict";
import { test } from "node:test";

import { loadMoreThemes, moreThemesLoaded } from "./theme-named.ts";

test("extra palettes report loaded only after the chunk resolves", async () => {
  assert.equal(moreThemesLoaded(), false);
  await loadMoreThemes();
  assert.equal(moreThemesLoaded(), true);
});
