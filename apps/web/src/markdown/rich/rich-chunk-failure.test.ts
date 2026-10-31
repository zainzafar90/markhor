import assert from "node:assert/strict";
import { test } from "node:test";

import { chunkFailure, reportingLoad } from "./rich-chunk-failure.ts";

test("a failed chunk load is reported so the page can offer a reload", async (context) => {
  context.mock.method(console, "warn", () => {});

  let heard = 0;
  const stop = chunkFailure.subscribe(() => (heard += 1));

  assert.equal(chunkFailure.failed(), false);
  await assert.rejects(reportingLoad(() => Promise.reject(new Error("offline")))(), /offline/);
  assert.equal(chunkFailure.failed(), true);
  assert.equal(heard, 1);
  stop();
});

test("a chunk that loads passes its module through", async () => {
  assert.equal(await reportingLoad(() => Promise.resolve(7))(), 7);
});
