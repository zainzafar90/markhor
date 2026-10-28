import assert from "node:assert/strict";
import { test } from "node:test";

import { scheduleMentions } from "./mention-search.ts";

test("mention work waits for typing to settle and cancelled searches never publish", (context) => {
  context.mock.timers.enable({ apis: ["setTimeout"] });

  const replies: string[][] = [];
  const receive = (found: { entries: readonly { path: string }[] }): void => {
    replies.push(found.entries.map((item) => item.path));
  };
  const stop = scheduleMentions(["src/app.ts"], "ap", receive);

  assert.deepEqual(replies, []);
  stop();
  context.mock.timers.tick(150);
  assert.deepEqual(replies, []);
  scheduleMentions(["src/app.ts"], "app", receive);
  context.mock.timers.tick(150);
  assert.deepEqual(replies, [["src/app.ts"]]);
});
