import assert from "node:assert/strict";
import { test } from "node:test";

import { Virtualizer } from "@tanstack/react-virtual";

import { awayListOptions, type AwayItem } from "./away-summary-model.ts";

test("away summary mounts only visible rows and scrolls to later chats", () => {
  const items = Array.from(
    { length: 2_000 },
    (_, index) => ({ entry: { key: `mac:${index}` } }) as AwayItem,
  );
  const options = awayListOptions(items);
  const list = new Virtualizer<HTMLUListElement, Element>({
    ...options,
    getScrollElement: () => null,
    scrollToFn() {},
    observeElementRect() {},
    observeElementOffset() {},
    initialRect: { width: 720, height: 400 },
  });
  const visible = list.getVirtualItems();

  assert.ok(visible.length > 0 && visible.length <= 5);
  assert.ok(visible.every((item) => item.start < 400 && item.end > 0));
  assert.equal(visible[0]?.key, "mac:0");
  list.setOptions({ ...list.options, initialOffset: 10_000 });
  list.scrollOffset = 10_000;
  assert.ok(list.getVirtualItems().every((item) => item.start < 10_400 && item.end > 10_000));
  assert.notEqual(list.getVirtualItems()[0]?.key, "mac:0");
});

test("keyboard traversal retains focused actions and mounts adjacent chats beyond viewport", () => {
  const items = Array.from(
    { length: 2_000 },
    (_, index) => ({ entry: { key: `mac:${index}` } }) as AwayItem,
  );

  for (const focused of [3, 4, 5, 100, 1999]) {
    const list = new Virtualizer<HTMLUListElement, Element>({
      ...awayListOptions(items, focused),
      getScrollElement: () => null,
      scrollToFn() {},
      observeElementRect() {},
      observeElementOffset() {},
      initialRect: { width: 720, height: 400 },
    });
    const mounted = list.getVirtualItems().map((item) => item.index);

    assert.ok(mounted.includes(focused));
    assert.ok(mounted.includes(focused - 1));
    assert.equal(mounted.includes(focused + 1), focused < items.length - 1);
    assert.ok(mounted.length <= 7);
  }
});
