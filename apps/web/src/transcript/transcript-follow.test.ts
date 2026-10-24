import assert from "node:assert/strict";
import { test } from "node:test";

import { keepsFollowing } from "./transcript-follow.ts";

const VIEW = { clientHeight: 600 };

test("near the bottom always follows", () => {
  assert.equal(
    keepsFollowing(
      { stuck: false, followTop: null },
      { ...VIEW, scrollTop: 400, scrollHeight: 1_050 },
    ),
    true,
  );
});

test("a tree swap that grows content does not stop following", () => {
  /* the scroll event arrives after the block grew */
  const state = { stuck: true, followTop: 400 };

  assert.equal(keepsFollowing(state, { ...VIEW, scrollTop: 400, scrollHeight: 1_400 }), true);
});

test("scrolling up stops following", () => {
  const state = { stuck: true, followTop: 400 };

  assert.equal(keepsFollowing(state, { ...VIEW, scrollTop: 250, scrollHeight: 1_400 }), false);
});

test("far from the bottom without following stays put", () => {
  const state = { stuck: false, followTop: 400 };

  assert.equal(keepsFollowing(state, { ...VIEW, scrollTop: 500, scrollHeight: 2_000 }), false);
});
