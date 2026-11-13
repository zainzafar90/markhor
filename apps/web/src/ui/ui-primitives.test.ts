import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { isOnScreen, placeNear, scrollMovesAnchor } from "./placement.ts";
import { rovingIndex, typeaheadIndex } from "./roving-keys.ts";

const viewport = { width: 800, height: 600 };

test("places below, flips above when the bottom is short", () => {
  const size = { width: 100, height: 80 };

  assert.deepEqual(
    placeNear({ left: 10, top: 10, width: 40, height: 20 }, size, viewport, { align: "start" }),
    { left: 10, top: 38, side: "below" },
  );
  assert.equal(
    placeNear({ left: 10, top: 560, width: 40, height: 20 }, size, viewport, { align: "start" })
      .side,
    "above",
  );
});

test("clamps inside the viewport margin", () => {
  const placed = placeNear(
    { left: 780, top: 10, width: 20, height: 20 },
    { width: 200, height: 40 },
    viewport,
    { align: "start" },
  );

  assert.equal(placed.left, 800 - 200 - 8);
});

test("menus follow only scrolls that move their anchor", () => {
  const anchor = { id: "anchor" };
  const sidebar = { contains: (other: object) => other === anchor };
  const transcript = { contains: () => false };

  assert.equal(scrollMovesAnchor(transcript, anchor), false);
  assert.equal(scrollMovesAnchor(sidebar, anchor), true);
  assert.equal(scrollMovesAnchor(null, anchor), true);
  assert.equal(isOnScreen({ left: 10, top: -30, width: 40, height: 20 }, viewport), false);
  assert.equal(isOnScreen({ left: 10, top: 590, width: 40, height: 20 }, viewport), true);
});

test("an anchor scrolled out of its list is hidden though still in the viewport", () => {
  const list = { left: 0, top: 80, width: 260, height: 400 };

  assert.equal(isOnScreen({ left: 10, top: 50, width: 200, height: 28 }, viewport, list), false);
  assert.equal(isOnScreen({ left: 10, top: 70, width: 200, height: 28 }, viewport, list), true);
  assert.equal(isOnScreen({ left: 10, top: 490, width: 200, height: 28 }, viewport, list), false);
});

test("roving keys wrap and skip disabled items", () => {
  const off = [false, true, false, false];

  assert.equal(rovingIndex("ArrowDown", 0, off), 2);
  assert.equal(rovingIndex("ArrowUp", 0, off), 3);
  assert.equal(rovingIndex("ArrowRight", 3, off), 0);
  assert.equal(rovingIndex("Home", 3, [true, false]), 1);
  assert.equal(rovingIndex("End", 0, [false, true]), 0);
  assert.equal(rovingIndex("ArrowDown", 0, [true, true]), 0);
});

test("typeahead finds the next label by first letter", () => {
  const labels = ["Rename", "Archive", "Restore"];

  assert.equal(typeaheadIndex("r", 0, labels), 2);
  assert.equal(typeaheadIndex("R", 2, labels), 0);
  assert.equal(typeaheadIndex("z", 0, labels), -1);
  assert.equal(typeaheadIndex("Enter", 0, labels), -1);
});

function rule(file: string, selector: string): string {
  const css = readFileSync(join(import.meta.dirname, file), "utf8");
  const start = css.indexOf(`${selector} {`);

  assert.notEqual(start, -1, `${selector} rule exists`);
  return css.slice(start, css.indexOf("}", start));
}

test("header menu rows wrap a long disabled reason inside the panel", () => {
  const row = rule(
    "../shell/pane-header-overflow.css",
    ".header-action-list > .icon-button,\n.header-action-list > .tip-host > .icon-button",
  );

  assert.doesNotMatch(row, /white-space:\s*nowrap/);
  assert.match(row, /min-height:\s*32px/);
  assert.doesNotMatch(row, /[^-]height:\s*32px/);
});

test("header menu panel stays inside the viewport", () => {
  const panel = rule("../shell/pane-header-overflow.css", ".header-action-list");

  assert.match(panel, /max-width:\s*min\(\d+px,\s*\d+vw\)/);
});

test("shared menu panel never outgrows the viewport", () => {
  const panel = rule("../styles/ui-menu.css", ".menu");

  assert.match(panel, /max-width:\s*min\(\d+px,\s*calc\(100vw/);
});

test("header more button centres its dots", () => {
  const summary = rule("../shell/pane-header-overflow.css", ".header-overflow > summary");

  assert.match(summary, /align-items:\s*center/);
  assert.match(summary, /justify-content:\s*center/);
});
