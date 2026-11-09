import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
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

function source(path: string): string {
  return readFileSync(new URL(path, import.meta.url), "utf8");
}

test("callouts, details and footnotes render final on the first paint", () => {
  const blocks = source("../blocks/markdown-block-view.tsx");
  const inlines = source("../blocks/markdown-inline-view.tsx");

  assert.match(
    blocks,
    /import \{ WrappedBlockView, .* \} from "\.\.\/rich\/rich-block-chunk\.tsx"/,
  );
  assert.doesNotMatch(blocks, /import\("\.\.\/rich\/rich-block-chunk/);
  assert.doesNotMatch(source("./rich-lazy-views.tsx"), /rich-footnotes-view/);
  assert.match(inlines, /import \{ FootnoteRef \} from "\.\.\/rich\/rich-footnotes-view\.tsx"/);
});
