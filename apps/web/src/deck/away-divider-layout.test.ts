import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

test("an existing away divider has no viewport-width gate", () => {
  const source = readFileSync(new URL("./use-away-divider.ts", import.meta.url), "utf8");

  assert.doesNotMatch(source, /useDrawerScope|usePanelWidth|matchMedia|innerWidth/);
  assert.match(source, /away.kind === "none"/);
});
