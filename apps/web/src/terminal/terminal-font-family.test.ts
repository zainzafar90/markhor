import assert from "node:assert/strict";
import { test } from "node:test";

import { parseFamilies, terminalFamily } from "./terminal-font-family.ts";

const BASE = '"IBM Plex Mono", monospace';

test("no custom font keeps the base stack", () => {
  assert.equal(terminalFamily("", BASE), BASE);
  assert.equal(terminalFamily(" , ", BASE), BASE);
});

test("custom fonts lead, quoted, before the base stack", () => {
  assert.equal(
    terminalFamily("JetBrainsMono Nerd Font Mono, Fira Code", BASE),
    `"JetBrainsMono Nerd Font Mono", "Fira Code", ${BASE}`,
  );
});

test("names cannot break out of the CSS value", () => {
  assert.deepEqual(parseFamilies('"Evil"; } body { color: red'), ["Evil  body  color red"]);
  assert.deepEqual(parseFamilies("a, b, c, d, e"), ["a", "b", "c", "d"]);
  assert.equal(parseFamilies("x".repeat(100))[0]?.length, 64);
});
