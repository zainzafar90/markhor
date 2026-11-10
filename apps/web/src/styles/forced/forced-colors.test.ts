import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

test("the current chat row stays marked when forced colours strip backgrounds", () => {
  const css = readFileSync(new URL("./forced-colors.css", import.meta.url), "utf8");

  assert.match(css, /@media \(forced-colors: active\)/);
  assert.match(css, /\.conversation-row\[aria-current="page"\][^}]*outline: 2px solid Highlight/);
});

test("the stylesheet is loaded by the app entry", () => {
  const main = readFileSync(new URL("../../main.tsx", import.meta.url), "utf8");

  assert.match(main, /styles\/forced\/forced-colors\.css/);
});
