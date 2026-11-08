import assert from "node:assert/strict";
import { test } from "node:test";

import { followLatest, keepsFollowing, shrankUnderReader } from "./transcript-follow.ts";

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
  const state = { stuck: true, lastTop: 800, followWrite: 700 };

  assert.equal(keepsFollowing(state, { ...VIEW, scrollTop: 700, scrollHeight: 2_000 }), true);
});

test("an upward scroll after the clamp unsticks without an input event", () => {
  const state = { stuck: true, lastTop: 800, followWrite: 700 };
  const clamp = { ...VIEW, scrollTop: 700, scrollHeight: 2_000 };
  const stuck = keepsFollowing(state, clamp);

  assert.equal(stuck, true);
  assert.equal(
    keepsFollowing({ ...state, stuck, lastTop: clamp.scrollTop }, { ...clamp, scrollTop: 650 }),
    false,
  );
});

test("an upward scroll before the write's event unsticks unless it matches the write", () => {
  const state = { stuck: true, lastTop: 800, followWrite: 700 };

  assert.equal(keepsFollowing(state, { ...VIEW, scrollTop: 750, scrollHeight: 2_000 }), false);
});

test("reader input after a follow write still stops following", () => {
  const state = { stuck: false, lastTop: 800, followWrite: null };

  assert.equal(keepsFollowing(state, { ...VIEW, scrollTop: 700, scrollHeight: 2_000 }), false);
});

test("dragging the scrollbar stops a follow write", () => {
  const state = { stuck: true, lastTop: 800, followWrite: 700 };

  assert.equal(
    keepsFollowing(state, { ...VIEW, scrollTop: 700, scrollHeight: 2_000 }, true),
    false,
  );
});

test("a late scroll event from a follow write does not resume following", () => {
  /* wheel already stopped it; view not moved */
  const state = { stuck: false, lastTop: 800 };

  assert.equal(keepsFollowing(state, { ...VIEW, scrollTop: 800, scrollHeight: 1_400 }), false);
});

test("far from the bottom without following stays put", () => {
  const state = { stuck: false, lastTop: 400 };

  assert.equal(keepsFollowing(state, { ...VIEW, scrollTop: 500, scrollHeight: 2_000 }), false);
});

test("jump to latest follows through the clamp that the swap causes", () => {
  const state = followLatest();

  assert.equal(state.stuck, true);
  assert.equal(keepsFollowing(state, { ...VIEW, scrollTop: 120, scrollHeight: 9_000 }), true);
});

test("a jump up with no shrink is a scroll, not a layout clamp", () => {
  const state = { stuck: true, lastTop: 1_700, lastMax: 1_700 };

  assert.equal(shrankUnderReader(state, { ...VIEW, scrollTop: 900, scrollHeight: 2_300 }), false);
});

test("a shorter page that clamps the scroll is layout", () => {
  const state = { stuck: true, lastTop: 1_700, lastMax: 1_700 };

  assert.equal(shrankUnderReader(state, { ...VIEW, scrollTop: 1_500, scrollHeight: 2_100 }), true);
});

test("with no earlier reading nothing counts as a clamp", () => {
  const state = { stuck: true, lastTop: null };

  assert.equal(shrankUnderReader(state, { ...VIEW, scrollTop: 0, scrollHeight: 900 }), false);
});
