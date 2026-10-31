import assert from "node:assert/strict";
import { test } from "node:test";

import { watchClipped } from "./rich-table-clipped.ts";

type Fake = {
  observed: unknown[];
  callback: () => void;
};

function stubObserver(): Fake {
  const fake: Fake = { observed: [], callback: () => undefined };

  globalThis.ResizeObserver = class implements ResizeObserver {
    constructor(callback: ResizeObserverCallback) {
      fake.callback = () => callback([], this);
    }

    observe(target: Element): void {
      fake.observed.push(target);
    }

    disconnect(): void {}

    unobserve(): void {}
  };

  return fake;
}

test("a table growing inside a fixed wrapper still flips the clipped state", () => {
  const fake = stubObserver();
  const table = {};
  const wrapper = { scrollWidth: 300, clientWidth: 300, firstElementChild: table };
  const seen: boolean[] = [];

  watchClipped(wrapper as never, (clipped) => seen.push(clipped));
  assert.ok(fake.observed.includes(table), "the table is observed");

  wrapper.scrollWidth = 900;
  fake.callback();

  assert.deepEqual(seen, [false, true]);
});
