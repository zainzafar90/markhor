import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const CSS = readFileSync(new URL("../styles/desktop-composer.css", import.meta.url), "utf8");

function rule(selector: string): string {
  const start = CSS.indexOf(`${selector} {`);

  return CSS.slice(start, CSS.indexOf("}", start));
}

test("the quick bar keeps the chips' height before the chips arrive", () => {
  assert.match(rule(".composer-quick"), /min-height: var\(--quick-chip-height\)/);
  assert.match(rule(".quick-chip"), /height: var\(--quick-chip-height\)/);
});
