import assert from "node:assert/strict";
import { test } from "node:test";

import { readShareTheme } from "./share-theme.ts";

const PAGE: Record<string, string> = {
  "--bg": "rgb(12, 12, 13)",
  "--bg-raised": "#151517",
  "--bg-subtle": "#1c1c1f",
  "--border-strong": "#35353b",
  "--text": "#ededef",
  "--text-muted": "#a4a4ab",
  "--accent-tint": "#6cb0ff",
  "--tone-amber": "#f0b450",
  "--code-bg": "#111113",
};

test("every colour the page shows becomes a hex value for the file", () => {
  const read = readShareTheme((variable) => PAGE[variable] ?? null);

  assert.equal(read.kind, "ok");
  assert.equal(read.kind === "ok" ? read.theme.bg : "", "#0c0c0d");
  assert.equal(read.kind === "ok" ? read.theme.warn : "", "#f0b450");
});

test("a colour the page cannot show fails the read and names the variable", () => {
  const read = readShareTheme((variable) =>
    variable === "--text" ? null : (PAGE[variable] ?? null),
  );

  assert.deepEqual(read, { kind: "failed", reason: "the theme colour --text could not be read" });
});

test("a colour that is not a plain colour fails instead of being guessed", () => {
  const read = readShareTheme((variable) =>
    variable === "--bg" ? "color(display-p3 1 0 0)" : (PAGE[variable] ?? null),
  );

  assert.equal(read.kind, "failed");
});
