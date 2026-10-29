import assert from "node:assert/strict";
import { test } from "node:test";

import { keepsFollowing } from "./transcript-follow.ts";

const VIEW = { clientHeight: 600 };

test("near the bottom always follows", () => {
  assert.equal(
    keepsFollowing(
      { stuck: false, lastTop: null },
      { ...VIEW, scrollTop: 400, scrollHeight: 1_050 },
    ),
    true,
  );
});

test("a tree swap that grows content does not stop following", () => {
  /* the scroll event arrives after the block grew */
  const state = { stuck: true, lastTop: 400 };

  assert.equal(keepsFollowing(state, { ...VIEW, scrollTop: 400, scrollHeight: 1_400 }), true);
});

test("scrolling up stops following", () => {
  const state = { stuck: true, lastTop: 400 };

  assert.equal(keepsFollowing(state, { ...VIEW, scrollTop: 250, scrollHeight: 1_400 }), false);
});

test("a small scroll up near the bottom stops following", () => {
  const state = { stuck: true, lastTop: 800 };

  assert.equal(keepsFollowing(state, { ...VIEW, scrollTop: 794, scrollHeight: 1_400 }), false);
});

test("scrolling back down near the bottom follows again", () => {
  const state = { stuck: false, lastTop: 760 };

  assert.equal(keepsFollowing(state, { ...VIEW, scrollTop: 770, scrollHeight: 1_400 }), true);
});

test("content shrinking to the bottom keeps following", () => {
  /* the browser clamps scrollTop down */
  const state = { stuck: true, lastTop: 800 };

  assert.equal(keepsFollowing(state, { ...VIEW, scrollTop: 700, scrollHeight: 1_300 }), true);
});

test("a follow write survives a clamp whose scroll event arrives after regrowth", () => {
  const state = { stuck: true, lastTop: 800, followWrite: true };

  assert.equal(keepsFollowing(state, { ...VIEW, scrollTop: 700, scrollHeight: 2_000 }), true);
});

test("reader input after a follow write still stops following", () => {
  const state = { stuck: false, lastTop: 800, followWrite: false };

  assert.equal(keepsFollowing(state, { ...VIEW, scrollTop: 700, scrollHeight: 2_000 }), false);
});

test("dragging the scrollbar stops a follow write", () => {
  const state = { stuck: true, lastTop: 800, followWrite: true };

  assert.equal(
    keepsFollowing(state, { ...VIEW, scrollTop: 700, scrollHeight: 2_000 }, true),
    false,
  );
});

test("a late scroll event from a follow write does not resume following", () => {
  /* the reader's wheel already stopped it; the view has not moved yet */
  const state = { stuck: false, lastTop: 800 };

  assert.equal(keepsFollowing(state, { ...VIEW, scrollTop: 800, scrollHeight: 1_400 }), false);
});

test("far from the bottom without following stays put", () => {
  const state = { stuck: false, lastTop: 400 };

  assert.equal(keepsFollowing(state, { ...VIEW, scrollTop: 500, scrollHeight: 2_000 }), false);
});
