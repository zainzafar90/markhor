import assert from "node:assert/strict";
import { test } from "node:test";

import { buildFileTree } from "./file-tree-build.ts";
import { handleTreeKey, type TreeKeyEvent, type TreeKeyEffects } from "./file-tree-list-keys.ts";
import { visibleRows } from "./file-tree-rows.ts";

const OPEN = new Set(["a"]);
const ROWS = visibleRows(buildFileTree(["a/b.ts", "z.ts"]), OPEN);

type Seen = {
  moved: number[];
  toggled: string[];
  opened: string[];
  menus: string[];
  stopped: number;
};

function press(key: string, at: number, options: { shift?: boolean; anchor?: boolean } = {}): Seen {
  const seen: Seen = { moved: [], toggled: [], opened: [], menus: [], stopped: 0 };
  const event: TreeKeyEvent = {
    key,
    shiftKey: options.shift === true,
    preventDefault: () => {
      seen.stopped += 1;
    },
  };
  const effects: TreeKeyEffects = {
    move: (index) => seen.moved.push(index),
    toggle: (path) => seen.toggled.push(path),
    open: (path) => seen.opened.push(path),
    menu: (node) => {
      if (options.anchor === false) {
        return false;
      }

      seen.menus.push(node.path);

      return true;
    },
  };

  handleTreeKey({ rows: ROWS, index: at, open: OPEN }, event, effects);

  return seen;
}

test("an arrow moves the cursor and stops the page scroll", () => {
  const seen = press("ArrowDown", 0);

  assert.deepEqual(seen.moved, [1]);
  assert.equal(seen.stopped, 1);
});

test("enter opens a file and toggles a folder", () => {
  assert.deepEqual(press("Enter", 1).opened, ["a/b.ts"]);
  assert.deepEqual(press("Enter", 0).toggled, ["a"]);
});

test("a key the tree does not own is left alone", () => {
  const seen = press("x", 0);

  assert.equal(seen.stopped, 0);
  assert.deepEqual(seen.moved, []);
});

test("context menu key and shift F10 open the row menu", () => {
  assert.deepEqual(press("ContextMenu", 1).menus, ["a/b.ts"]);
  assert.deepEqual(press("F10", 1, { shift: true }).menus, ["a/b.ts"]);
});

test("plain F10 and a missing row anchor open no menu", () => {
  assert.deepEqual(press("F10", 1).menus, []);
  assert.deepEqual(press("ContextMenu", 1, { anchor: false }).menus, []);
});
