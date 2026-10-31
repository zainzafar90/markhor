import assert from "node:assert/strict";
import { test } from "node:test";

import { findWords, phrasePattern } from "../../find/find-match.ts";
import { richSourceMatches } from "./rich-source-find.ts";

test("find reveals diagram and formula source only while an open query matches", () => {
  const diagram = phrasePattern(findWords("checkout"));
  const formula = phrasePattern(findWords("frac"));

  assert.equal(richSourceMatches("graph TD\ncheckout-->pay", diagram, true), true);
  assert.equal(richSourceMatches(String.raw`\frac{x}{y}`, formula, true), true);
  assert.equal(richSourceMatches("graph TD\ncheckout-->pay", diagram, false), false);
  assert.equal(richSourceMatches("x^2", formula, true), false);
  assert.equal(richSourceMatches("x^2", null, true), false);
});
