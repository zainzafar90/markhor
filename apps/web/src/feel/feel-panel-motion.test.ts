import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { panelMotionSetting } from "./feel-panel-motion.ts";

test("panel motion defaults to normal and ignores unknown values", () => {
  assert.equal(panelMotionSetting.parse(null), "normal");
  assert.equal(panelMotionSetting.parse("fast"), "fast");
  assert.equal(panelMotionSetting.parse("slow"), "normal");
});

test("reduced motion zeroes the scale after the speed rules", () => {
  const css = readFileSync(new URL("../styles/motion/panel-motion.css", import.meta.url), "utf8");

  assert.ok(css.indexOf("prefers-reduced-motion") > css.indexOf('"off"'));
  assert.match(css, /:root\[data-panel-motion\]/);
});
