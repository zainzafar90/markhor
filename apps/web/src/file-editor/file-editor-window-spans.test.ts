import assert from "node:assert/strict";
import { test } from "node:test";

import { highlightEditorWindow } from "./file-editor-window-spans.ts";

test("window highlighting retains multiline comment context", () => {
  const text = "/* opening\ncontinued comment\n*/\nconst done = true;";
  const start = text.indexOf("continued");
  const spans = highlightEditorWindow(text, "javascript")(start, start + 17);

  assert.deepEqual(spans, [{ text: "continued comment", tone: "hljs-comment" }]);
});

test("window highlighting retains multiline string context beyond the markdown limit", () => {
  const text = `const text = \`opening\n${"x".repeat(100_001)}\ncontinued string\`;`;
  const start = text.indexOf("continued");
  const spans = highlightEditorWindow(text, "javascript")(start, start + 16);

  assert.deepEqual(spans, [{ text: "continued string", tone: "hljs-string" }]);
});

test("horizontal clipping preserves the tone of a partly visible keyword", () => {
  const text = "const value = true;";
  const spans = highlightEditorWindow(text, "javascript")(2, 5);

  assert.deepEqual(spans, [{ text: "nst", tone: "hljs-keyword" }]);
});

test("window highlighting emits only visible text without row newlines", () => {
  const text = "const value = true;\nnext";
  const visible = highlightEditorWindow(text, "javascript");

  assert.equal(
    visible(2, 19)
      .map((span) => span.text)
      .join(""),
    "nst value = true;",
  );
  assert.deepEqual(visible(text.indexOf("next"), text.length), [{ text: "next", tone: null }]);
});
