import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

test("App shell stays within the 200-line file limit", () => {
  const lines = readFileSync(new URL("./app-shell.tsx", import.meta.url), "utf8")
    .trimEnd()
    .split("\n");

  assert.ok(lines.length <= 200, `app-shell.tsx has ${lines.length} lines`);
});
