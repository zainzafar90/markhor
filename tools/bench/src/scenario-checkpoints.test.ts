import assert from "node:assert/strict";
import { describe, it } from "node:test";

import { parseOptions } from "./bench-options.ts";
import { parseCaptures } from "./scenario-checkpoints.ts";

const COLOURED =
  "\u001b[2m2026-10-25T00:00:00Z\u001b[0m \u001b[32m INFO\u001b[0m checkpoint captured " +
  "\u001b[3mrun_id\u001b[0m=\u001b[2mabc\u001b[0m \u001b[3mkind\u001b[0m=\u001b[2mStart\u001b[0m " +
  "status=Ready skipped=0 files=0 elapsed_ms=42";

describe("checkpoint log lines", () => {
  it("read the kind, status and time through the log colours", () => {
    assert.deepEqual(parseCaptures([COLOURED]), [{ kind: "Start", status: "Ready", ms: 42 }]);
  });

  it("ignore every other line", () => {
    assert.deepEqual(parseCaptures(["run ended", "checkpoint project lookup failed"]), []);
  });
});

describe("the checkpoints group", () => {
  it("runs only when asked and needs one browser lane", () => {
    const options = parseOptions(["--group", "checkpoints"]);

    assert.deepEqual(options.groups, ["checkpoints"]);
    assert.deepEqual(options.engines, ["chromium"]);
    assert.equal(options.sizes.mentionFiles, 100_000, "the S12 repo is the large one");
    assert.ok(!parseOptions([]).groups.includes("checkpoints"));
  });
});
