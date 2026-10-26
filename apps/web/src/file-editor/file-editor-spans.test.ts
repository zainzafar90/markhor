import assert from "node:assert/strict";
import { test } from "node:test";

import { sameSpans } from "./file-editor-spans.ts";

test("lines with the same text and tones are the same", () => {
  const left = [{ tone: "kw", text: "let" }];

  assert.equal(sameSpans(left, [{ tone: "kw", text: "let" }]), true);
  assert.equal(sameSpans(null, null), true);
});

test("a different text, tone, length or missing colours is a change", () => {
  const left = [{ tone: "kw", text: "let" }];

  assert.equal(sameSpans(left, [{ tone: "kw", text: "var" }]), false);
  assert.equal(sameSpans(left, [{ tone: null, text: "let" }]), false);
  assert.equal(sameSpans(left, [...left, { tone: null, text: " x" }]), false);
  assert.equal(sameSpans(left, null), false);
  assert.equal(sameSpans(null, left), false);
});
