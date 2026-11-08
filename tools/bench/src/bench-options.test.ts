import assert from "node:assert/strict";
import { describe, it } from "node:test";

import { parseOptions } from "./bench-options.ts";

describe("parseOptions groups", () => {
  it("runs the merge gate groups by default", () => {
    const options = parseOptions(["--quick"]);

    assert.deepEqual(options.groups, ["phase", "import", "composer"]);
    assert.deepEqual(options.engines, ["chromium", "webkit"]);
    assert.equal(options.label, "quick");
  });

  it("runs only the picked groups, named in the label", () => {
    const options = parseOptions(["--group", "layout", "--group", "import", "--group", "layout"]);

    assert.deepEqual(options.groups, ["layout", "import"]);
    assert.equal(options.label, "layout-import");
  });

  it("runs the activity line gate only when asked for", () => {
    assert.deepEqual(parseOptions(["--group", "activity"]).groups, ["activity"]);
    assert.equal(parseOptions(["--group", "activity"]).sizes.activitySeconds, 30);
    assert.ok(!parseOptions([]).groups.includes("activity"));
  });

  it("keeps input on Chromium and refuses WebKit for it", () => {
    assert.deepEqual(parseOptions(["--group", "input"]).engines, ["chromium"]);
    assert.throws(() => parseOptions(["--group", "input", "--engine", "webkit"]), /Chromium only/);
    assert.throws(() => parseOptions(["--group", "nope"]), /unknown group/);
  });
});

describe("parseOptions offline window", () => {
  /* page retries land at 1, 3, 7, 15, 31, 63 s */
  const retryTimes = [1, 3, 7, 15, 31, 63];

  it("never ends the offline window on a retry", () => {
    for (const flags of [["--quick"], []]) {
      const { offlineSeconds } = parseOptions(flags).sizes;

      for (const at of retryTimes) {
        assert.ok(Math.abs(offlineSeconds - at) >= 2, `${offlineSeconds} s is within 2 s of ${at}`);
      }
    }
  });
});
