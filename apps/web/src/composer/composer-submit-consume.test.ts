import assert from "node:assert/strict";
import { test } from "node:test";

import { consumeSubmitted, type ConsumeParts } from "./composer-submit-consume.ts";

function target(draft: string) {
  const state = { draft, revision: 0, tiles: ["a", "late"], comments: ["c1", "late-c"] };
  const consume: ConsumeParts = {
    conversationId: "c",
    draft: {
      read: () => state.draft,
      revision: () => state.revision,
      set: (next) => void (state.draft = next),
    },
    staging: {
      take: (_id, ids) => void (state.tiles = state.tiles.filter((id) => !ids.includes(id))),
    },
    tray: {
      remove: (_id, ids) =>
        void (state.comments = state.comments.filter((each) => !ids.includes(each))),
    },
  };

  return { state, consume };
}

const sent = { draft: "run tests", revision: 0, tileIds: ["a"], commentIds: ["c1"] };

test("retyping the exact sent text during a pending send keeps the new draft", () => {
  const env = target("run tests");

  env.state.revision = 2;
  consumeSubmitted(env.consume, sent);

  assert.equal(env.state.draft, "run tests");
});

test("a late reply clears sent files and comments but keeps files added after", () => {
  const env = target("run tests");

  consumeSubmitted(env.consume, sent);

  assert.deepEqual(env.state.tiles, ["late"]);
  assert.deepEqual(env.state.comments, ["late-c"]);
});

test("sent text changed to run tests on production before the reply stays whole", () => {
  const env = target("run tests on production");

  consumeSubmitted(env.consume, sent);

  assert.equal(env.state.draft, "run tests on production");
});

test("indented text added after the sent text keeps its indentation", () => {
  const env = target("run tests\n\n    indented");

  consumeSubmitted(env.consume, sent);

  assert.equal(env.state.draft, "run tests\n\n    indented");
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
