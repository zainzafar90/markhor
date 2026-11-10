import assert from "node:assert/strict";
import { test } from "node:test";

import { frameStyle } from "./preview-frame-style.ts";

test("100 percent keeps the plain frame style", () => {
  assert.deepEqual(frameStyle(null, 100), {});
  assert.deepEqual(frameStyle(768, 100), { flex: "none", width: 768, maxWidth: "100%" });
});

test("50 percent doubles the box and halves it back", () => {
  const style = frameStyle(null, 50);

  assert.equal(style.width, "200%");
  assert.equal(style.height, "200%");
  assert.equal(style.transform, "scale(0.5)");
});

test("a width preset divides by the zoom", () => {
  assert.equal(frameStyle(400, 125).width, 320);
});

test("every zoom scales from the centre so frames stay put", () => {
  for (const zoom of [50, 100, 150] as const) {
    const style = frameStyle(null, zoom);
    const factor = zoom / 100;

    if (factor !== 1) {
      assert.equal(style.transformOrigin, "top center");
      assert.equal(style.transform, `scale(${factor})`);
    }
  }
});

test("a full frame fills the pane at 50 and 150 percent", () => {
  const pane = 600;

  for (const factor of [0.5, 1.5]) {
    const style = frameStyle(null, (factor * 100) as 50 | 150);
    const box = (pane * parseFloat(String(style.width))) / 100;
    const left = (pane - box) / 2;
    const painted = [
      left + (box / 2) * (1 - factor),
      left + (box / 2) * (1 - factor) + box * factor,
    ];

    assert.deepEqual(painted, [0, pane]);
  }
});

test("a device frame stays centred at 50 percent", () => {
  const style = frameStyle(400, 50);

  assert.equal(style.width, 800);
  assert.equal(style.transformOrigin, "top center");
});
