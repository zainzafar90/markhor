import assert from "node:assert/strict";
import test from "node:test";

import { shortcutKey } from "./bench-shortcut-key.ts";

test("the page's advertised platform determines Mod", () => {
  assert.equal(shortcutKey("f", "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)"), "Meta+f");
  assert.equal(shortcutKey("s", "Mozilla/5.0 (X11; Linux aarch64)"), "Control+s");
  assert.equal(shortcutKey("f", "Mozilla/5.0 (iPad; CPU OS 18_0 like Mac OS X)"), "Meta+f");
});
