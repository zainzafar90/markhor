import assert from "node:assert/strict";
import { test } from "node:test";

import { BUILT_IN_THEMES } from "./theme-builtins.ts";
import { contrastFailures, contrastRatio, parseHex } from "./theme-contrast.ts";

test("parses short, long and alpha hex", () => {
  assert.deepEqual(parseHex("#fff"), [255, 255, 255]);
  assert.deepEqual(parseHex("#0c0c0d"), [12, 12, 13]);
  assert.deepEqual(parseHex("#00000080"), [0, 0, 0]);
  assert.equal(parseHex("rebeccapurple"), null);
});

test("black on white is 21:1", () => {
  assert.equal(contrastRatio("#000000", "#ffffff")?.toFixed(1), "21.0");
});

for (const theme of BUILT_IN_THEMES) {
  test(`${theme.name} theme text pairs reach 4.5:1`, () => {
    const failures = contrastFailures(theme.colors).map(
      (each) => `${each.fg} on ${each.bg}: ${each.ratio.toFixed(2)}`,
    );

    assert.deepEqual(failures, []);
  });
}
