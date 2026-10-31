/* oxlint-disable no-underscore-dangle -- the adapter calls _willUpdate */
import assert from "node:assert/strict";
import { test } from "node:test";

import { Virtualizer } from "@tanstack/react-virtual";

import { pinAfterShift } from "./transcript-scroll-shift.ts";

const VIEW_PX = 698;
const TOP_PX = 9_654;
const scroller: HTMLDivElement = Object.create(null);
const noReport = (_offset: number, _scrolling: boolean): void => undefined;
const settle = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 50));

/* a list scrolled far down; row 0 sits entirely above the fold */
async function listAt(stuck: boolean): Promise<{ pins: number; shrinkRow(): Promise<void> }> {
  const seen = { pins: 0 };
  let report = noReport;
  const list = new Virtualizer<HTMLDivElement, Element>({
    count: 200,
    getScrollElement: () => scroller,
    estimateSize: () => 100,
    observeElementRect: (_, size) => {
      size({ width: 600, height: VIEW_PX });

      return () => undefined;
    },
    observeElementOffset: (_, offset) => {
      report = offset;
      offset(TOP_PX, false);

      return () => undefined;
    },
    scrollToFn: pinAfterShift(
      (offset, { adjustments = 0 }) => report(offset + adjustments, false),
      () => stuck,
      () => {
        seen.pins += 1;
      },
    ),
  });

  list._willUpdate();
  list.resizeItem(0, 120);
  await settle();
  seen.pins = 0;

  return {
    get pins() {
      return seen.pins;
    },
    shrinkRow: async () => {
      list.resizeItem(0, 98);
      await settle();
    },
  };
}

test("a pinned view pins again after a row above the fold shrinks", async () => {
  const list = await listAt(true);

  await list.shrinkRow();
  assert.equal(list.pins, 1);
});

test("a reader's view is left where the library put it", async () => {
  const list = await listAt(false);

  await list.shrinkRow();
  assert.equal(list.pins, 0);
});
