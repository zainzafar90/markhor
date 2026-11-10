import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { panelMotionScale, panelMotionSetting } from "./feel-panel-motion.ts";

test("panel motion defaults to 200 ms and ignores unknown values", () => {
  assert.equal(panelMotionSetting.parse(null), "200");
  assert.equal(panelMotionSetting.parse("0"), "0");
  assert.equal(panelMotionSetting.parse("400"), "400");
  assert.equal(panelMotionSetting.parse("401"), "200");
  assert.equal(panelMotionSetting.parse("fast"), "200");
});

test("scale is ms over the 200 ms base", () => {
  assert.equal(panelMotionScale(0), "0");
  assert.equal(panelMotionScale(100), "0.5");
  assert.equal(panelMotionScale(400), "2");
});

test("reduced motion zeroes the scale after the user scale", () => {
  const css = readFileSync(new URL("../styles/motion/panel-motion.css", import.meta.url), "utf8");

  assert.ok(css.indexOf("prefers-reduced-motion") > css.indexOf("--motion-user-scale"));
});
