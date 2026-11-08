import assert from "node:assert/strict";
import { test } from "node:test";

import { foldComments, type ReplyComment } from "../reply-comments/reply-comment-format.ts";
import { planRestore } from "./steer-restore.ts";

const FIRST: ReplyComment = { id: "c1", quote: "a line", comment: "fix this", source: null };
const SECOND: ReplyComment = { id: "c2", quote: "b line", comment: "and this", source: null };

test("a comment added while the steer was in flight stays in the tray", () => {
  const sent = foldComments("body", [FIRST]);
  const plan = planRestore("other", [FIRST, SECOND], sent);

  assert.deepEqual(plan, { draft: `${sent}\n\nother`, carried: ["c1"] });
});

test("a comment added before the sent ones stays in the tray", () => {
  const sent = foldComments("body", [FIRST]);

  assert.deepEqual(planRestore("", [SECOND, FIRST], sent)?.carried, ["c1"]);
});

test("every comment the steer held leaves the tray, none beyond", () => {
  const sent = foldComments("body", [FIRST, SECOND]);

  assert.deepEqual(planRestore("", [FIRST, SECOND], sent)?.carried, ["c1", "c2"]);
  assert.deepEqual(planRestore("", [SECOND], foldComments("body", [FIRST]))?.carried, []);
});
