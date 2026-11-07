import assert from "node:assert/strict";
import { test } from "node:test";

import { openingText, REVEAL_AFTER_MS } from "./preview-reveal.ts";

test("a slow page is revealed after 1.5 seconds", () => {
  assert.equal(REVEAL_AFTER_MS, 1_500);
});

test("the opening line names the server", () => {
  assert.equal(openingText(5173), "Opening localhost:5173…");
});
