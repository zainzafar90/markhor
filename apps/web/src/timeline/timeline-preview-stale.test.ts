import assert from "node:assert/strict";
import { test } from "node:test";

import type { TurnPreview } from "../contract/conversation/timeline-contract.ts";
import { previewStaleMs } from "./timeline-preview-stale.ts";

const answered: TurnPreview = { environment_id: "e", ordinal: 1, prompt: "p", reply: "r" };

test("a settled older turn is cached for good", () => {
  assert.equal(previewStaleMs(false, answered), Infinity);
  assert.equal(previewStaleMs(false, undefined), Infinity);
});

test("the newest turn or an unanswered one is fetched again on each hover", () => {
  assert.equal(previewStaleMs(true, answered), 0);
  assert.equal(previewStaleMs(false, { ...answered, reply: null }), 0);
});
