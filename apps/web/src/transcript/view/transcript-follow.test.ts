import assert from "node:assert/strict";
import { test } from "node:test";

import { followLatest, isClampSuspect, keepsFollowing } from "./transcript-follow.ts";
import { unstickBeforeJump } from "../stream/transcript-jump-intent.ts";
import { keyIntent } from "./use-scroll-intent.ts";
import { fillFrom, openingOffset } from "./transcript-row-estimate.ts";
import type { TranscriptRow } from "./transcript-rows.ts";
import { floorRange } from "./use-settled-overscan.ts";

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

test("a clamp with nothing held is layout, not a reader", () => {
  assert.equal(isClampSuspect(true, false, false), true);
});

test("dragging a selection upward while streaming stops following", () => {
  const state = { stuck: true, lastTop: 800, followWrite: 800 };
  const reading = { ...VIEW, scrollTop: 700, scrollHeight: 2_000 };
  const stuck = keepsFollowing(state, reading, true);

  assert.equal(stuck, false);
  assert.equal(isClampSuspect(true, stuck, true), false);
});

test("Shift+Space pages up and stops following", () => {
  assert.equal(keyIntent(" ", true), "unstick");
});

test("Space alone pages down", () => {
  assert.equal(keyIntent(" ", false), null);
});

test("Tab focus scroll counts as input while held", () => {
  assert.equal(keyIntent("Tab", false), "hold");
  assert.equal(keyIntent("Tab", true), "hold");
});

test("up keys stop following", () => {
  assert.equal(keyIntent("PageUp", false), "unstick");
});

test("a jump sends the scroll-up wheel the reader would", () => {
  const sent: { type: string; deltaY: number }[] = [];
  const scroller = {
    dispatchEvent: (event: { type: string; deltaY: number }) => sent.push(event),
  };
  const target = {
    closest: (selector: string) => (selector === ".transcript" ? scroller : null),
  };
  const original = globalThis.WheelEvent;

  globalThis.WheelEvent = class {
    readonly type: string;
    readonly deltaY: number;

    constructor(type: string, init: { deltaY: number }) {
      this.type = type;
      this.deltaY = init.deltaY;
    }
  } as unknown as typeof WheelEvent;

  try {
    unstickBeforeJump(target as unknown as Element);
    unstickBeforeJump(null);
  } finally {
    globalThis.WheelEvent = original;
  }

  assert.deepEqual(
    sent.map(({ type, deltaY }) => [type, deltaY]),
    [["wheel", -1]],
  );
});

test("a short chat opens at the top, a long one past the end", () => {
  const turn = { kind: "turn" } as unknown as TranscriptRow;

  assert.equal(openingOffset([turn, turn], 600, 84), 0);
  assert.equal(openingOffset([turn, turn, turn, turn], 100, 0), Number.MAX_SAFE_INTEGER);
});

test("a short last row mounts estimated rows above it", () => {
  const turn = { kind: "turn" } as unknown as TranscriptRow;
  const rows = Array.from({ length: 100 }, () => turn);

  assert.equal(fillFrom(rows, 99, 800, 600), 99);
  assert.equal(fillFrom(rows, 99, 500, 600), 95);
  assert.equal(fillFrom(rows.slice(0, 2), 1, 10, 600), 0);
});

test("the opening floor counts from the end and only at the bottom", () => {
  const range = { startIndex: 195, endIndex: 199, overscan: 0, count: 200 };

  assert.equal(floorRange(range, 10).startIndex, 190);
  assert.equal(
    floorRange({ ...range, startIndex: 295, endIndex: 299, count: 300 }, 10).startIndex,
    290,
  );
  assert.equal(floorRange({ ...range, startIndex: 20, endIndex: 34 }, 10).startIndex, 20);
  assert.equal(floorRange(range, 0).startIndex, 195);
});
