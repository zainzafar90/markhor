import assert from "node:assert/strict";
import { test } from "node:test";

import { subjectKey, toggleWrite, withReaction } from "./pr-reaction-model.ts";

const eyes = { content: "eyes", count: 2, mine: false } as const;
const heart = { content: "heart", count: 1, mine: true } as const;

test("a reaction you gave is removed, one you did not is added", () => {
  const subject = { kind: "review", id: "7001" } as const;

  assert.deepEqual(toggleWrite(subject, [heart], "heart"), {
    kind: "reaction",
    subject,
    content: "heart",
    on: false,
  });
  assert.deepEqual(toggleWrite({ kind: "body" }, [heart], "eyes"), {
    kind: "reaction",
    subject: { kind: "body" },
    content: "eyes",
    on: true,
  });
});

test("counts move by one, my own state flips and empty kinds drop", () => {
  assert.deepEqual(withReaction([eyes], "eyes", true), [{ content: "eyes", count: 3, mine: true }]);
  assert.deepEqual(withReaction([heart], "heart", false), []);
  assert.deepEqual(withReaction([heart], "heart", true), [heart]);
  assert.deepEqual(withReaction([], "heart", false), []);
});

test("kinds keep the host order and each subject has its own key", () => {
  const both = withReaction([heart], "eyes", true);

  assert.deepEqual(
    both.map((each) => each.content),
    ["heart", "eyes"],
  );
  assert.equal(subjectKey({ kind: "body" }), "body");
  assert.equal(subjectKey({ kind: "comment", id: "9" }), "comment:9");
});
