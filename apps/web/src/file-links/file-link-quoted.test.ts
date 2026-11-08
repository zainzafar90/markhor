import assert from "node:assert/strict";
import { test } from "node:test";

import { fileIndex, scanFileRefs } from "./file-link-scan.ts";

const index = fileIndex("/Users/me/app", ["docs/a b.ts"]);

test("a position after the closing quote belongs to the quoted path", () => {
  const parts = scanFileRefs('see "docs/a b.ts":12:5 now', index);
  const ref = parts.find((part) => part.kind === "ref");

  assert.equal(ref?.kind === "ref" && ref.ref.line, 12);
  assert.equal(ref?.kind === "ref" && ref.ref.column, 5);
  assert.equal(parts.map((part) => part.text).join(""), 'see "docs/a b.ts":12:5 now');
});

test("a quoted path with no position after the quote keeps no position", () => {
  const ref = scanFileRefs('see "docs/a b.ts" now', index).find((part) => part.kind === "ref");

  assert.equal(ref?.kind === "ref" && ref.ref.line, null);
  assert.equal(ref?.text, "docs/a b.ts");
});

test("a line range after the closing quote belongs to the quoted path", () => {
  const ref = scanFileRefs('see "docs/a b.ts":12-20 now', index).find(
    (part) => part.kind === "ref",
  );

  assert.equal(ref?.kind === "ref" && ref.ref.line, 12);
  assert.equal(ref?.kind === "ref" && ref.ref.endLine, 20);
});
