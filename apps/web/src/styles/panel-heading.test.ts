import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const css = readFileSync(new URL("./session-panel.css", import.meta.url), "utf8");

test("panel headings share one sans title style at every width", () => {
  const rule = /\.session-panel-head h2\.label\s*\{([^}]*)\}/.exec(css);

  assert.ok(rule, "heading rule outranks the mono label");
  assert.match(rule[1] ?? "", /text-transform:\s*none/);
  assert.match(rule[1] ?? "", /font-family:\s*var\(--font-sans\)/);
});
