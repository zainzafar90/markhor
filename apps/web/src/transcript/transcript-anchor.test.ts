import assert from "node:assert/strict";
import { test } from "node:test";

import { Virtualizer } from "@tanstack/react-virtual";

const ROW_PX = 100;

type Harness = { virtualizer: Virtualizer<Element, Element>; scrollTop(): number };

/* the transcript's virtualizer with a fake viewport */
function harness(count: number, initialTop: number): Harness {
  let top = initialTop;
  const virtualizer = new Virtualizer<Element, Element>({
    count,
    getScrollElement: () => null,
    estimateSize: () => ROW_PX - 20,
    initialOffset: initialTop,
    initialRect: { width: 760, height: 600 },
    observeElementRect: () => undefined,
    observeElementOffset: () => undefined,
    scrollToFn: (offset, options) => {
      top = offset + (options.adjustments ?? 0);
    },
  });

  /* plain text rows measured once before the swap */
  Array.from({ length: count }, (_, index) => virtualizer.resizeItem(index, ROW_PX));

  return { virtualizer, scrollTop: () => top };
}

function onScreen(subject: Harness, index: number): number {
  return (subject.virtualizer.measurementsCache[index]?.start ?? Number.NaN) - subject.scrollTop();
}

test("a tree swap above the viewport keeps the visible row in place", () => {
  const subject = harness(30, 1_000);
  const before = onScreen(subject, 12);

  /* block 3 re-measures: plain text became a taller tree */
  subject.virtualizer.resizeItem(3, ROW_PX + 64);
  assert.equal(onScreen(subject, 12), before);

  subject.virtualizer.resizeItem(5, ROW_PX - 40);
  assert.equal(onScreen(subject, 12), before);
});

test("a tree swap below the viewport does not scroll", () => {
  const subject = harness(30, 1_000);
  const top = subject.scrollTop();

  subject.virtualizer.resizeItem(20, ROW_PX + 300);
  assert.equal(subject.scrollTop(), top);
});
