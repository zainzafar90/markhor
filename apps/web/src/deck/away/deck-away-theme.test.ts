import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

test("away box uses dark surfaces and readable ink in Paper and dark themes", () => {
  const css = readFileSync(new URL("./deck-away.css", import.meta.url), "utf8");

  assert.match(css, /--away-surface: light-dark\(var\(--text\), var\(--bg-active\)\)/);
  assert.match(css, /--away-ink: light-dark\(var\(--bg\), var\(--text\)\)/);
  assert.match(css, /background: var\(--away-surface\)/);
  assert.match(css, /color: var\(--away-ink\)/);
});
