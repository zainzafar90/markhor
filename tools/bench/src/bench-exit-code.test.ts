import assert from "node:assert/strict";
import { describe, it } from "node:test";

import { exitCodeOf } from "./bench-exit-code.ts";

describe("exitCodeOf", () => {
  it("fails on a failed group with no rows", () => {
    assert.equal(exitCodeOf({ rows: [], failures: ["Chrome: boom"] }), 1);
  });

  it("fails on a failing row", () => {
    assert.equal(exitCodeOf({ rows: [{ verdict: "fail" }], failures: [] }), 1);
  });

  it("passes when clean", () => {
    assert.equal(exitCodeOf({ rows: [{ verdict: "pass" }], failures: [] }), 0);
  });
});
