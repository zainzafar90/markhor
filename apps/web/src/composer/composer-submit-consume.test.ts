import assert from "node:assert/strict";
import { test } from "node:test";

import { consumeSubmitted, remainderAfter, type ConsumeParts } from "./composer-submit-consume.ts";

function target(draft: string) {
  const state = { draft, tiles: ["a", "late"], comments: ["c1", "late-c"] };
  const consume: ConsumeParts = {
    conversationId: "c",
    draft: { read: () => state.draft, set: (next) => void (state.draft = next) },
    staging: {
      take: (_id, ids) => void (state.tiles = state.tiles.filter((id) => !ids.includes(id))),
    },
    tray: {
      remove: (_id, id) => void (state.comments = state.comments.filter((each) => each !== id)),
    },
  };

  return { state, consume };
}

const sent = { draft: "run tests", tileIds: ["a"], commentIds: ["c1"] };

test("a late reply clears what was sent and keeps what was added after", () => {
  const env = target("run tests and lint");

  consumeSubmitted(env.consume, sent);

  assert.equal(env.state.draft, "and lint");
  assert.deepEqual(env.state.tiles, ["late"]);
  assert.deepEqual(env.state.comments, ["late-c"]);
});

test("an untouched draft is cleared whole", () => {
  const env = target("run tests");

  consumeSubmitted(env.consume, sent);

  assert.equal(env.state.draft, "");
});

test("a draft edited inside the sent text is kept as typed", () => {
  const env = target("run the tests");

  consumeSubmitted(env.consume, sent);

  assert.equal(env.state.draft, "run the tests");
});

test("only text after the sent text is left over", () => {
  assert.equal(remainderAfter("hello", "hello"), "");
  assert.equal(remainderAfter("hello\n\nmore", "hello"), "more");
  assert.equal(remainderAfter("other", "hello"), "other");
});
