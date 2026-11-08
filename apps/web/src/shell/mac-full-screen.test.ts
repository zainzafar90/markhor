import assert from "node:assert/strict";
import { test } from "node:test";

import { coversScreen } from "./mac-full-screen.ts";

const screen = { width: 1512, height: 982 };

test("a window as big as the screen is full screen", () => {
  assert.equal(coversScreen({ innerWidth: 1512, innerHeight: 982 }, screen), true);
});

test("a windowed app is not full screen", () => {
  assert.equal(coversScreen({ innerWidth: 1200, innerHeight: 800 }, screen), false);
});
