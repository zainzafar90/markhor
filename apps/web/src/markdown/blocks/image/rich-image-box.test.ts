import assert from "node:assert/strict";
import { test } from "node:test";

import { dataUrlBox, imageBoxStyle } from "./rich-image-box.ts";

const PNG_16 =
  "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAABAAAAAQCAIAAACQkWg2AAAAJElEQVR42mO4YxMFR7+eVcARLnGGQaiBGEXI4oNRw2g8DAoNAFiZ5RDJTcAxAAAAAElFTkSuQmCC";

test("a data url gives its size before it loads", () => {
  assert.deepEqual(dataUrlBox(PNG_16), { width: 16, height: 16 });
});

test("an unreadable or non-image url gives no size", () => {
  assert.equal(dataUrlBox("data:image/png;base64,AAAA"), null);
  assert.equal(dataUrlBox("https://example.com/a.png"), null);
  assert.equal(dataUrlBox("data:image/svg+xml;base64,PHN2Zz4="), null);
});

test("a known size reserves its box, an unknown one adds no inline style", () => {
  assert.deepEqual(imageBoxStyle({ width: 240, height: 120 }), {
    width: "240px",
    aspectRatio: "240 / 120",
  });
  assert.deepEqual(imageBoxStyle(null), {});
});
