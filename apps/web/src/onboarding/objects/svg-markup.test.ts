import assert from "node:assert/strict";
import { test } from "node:test";

import { parseSvg, styleOf } from "./svg-markup.ts";

test("nested groups parse into a tree with their attributes", () => {
  const [group] = parseSvg('<g class="a" data-lit=""><path d="M0 0L1 1" stroke-width="2"/></g>');

  assert.equal(group?.tag, "g");
  assert.equal(group?.props.className, "a");
  assert.equal(group?.props["data-lit"], "");

  const child = group?.children[0];

  assert.ok(typeof child === "object");
  assert.equal(child.tag, "path");
  assert.equal(child.props.strokeWidth, "2");
});

test("a style attribute becomes an object and keeps custom properties as written", () => {
  assert.deepEqual(styleOf("--pulse-at:137ms;fill-opacity:.5"), {
    "--pulse-at": "137ms",
    fillOpacity: ".5",
  });
});

test("text between tags is kept, and padding whitespace is not", () => {
  const [text] = parseSvg('<text x="8" text-anchor="middle">π</text> ');

  assert.deepEqual(text?.children, ["π"]);
  assert.equal(text?.props.textAnchor, "middle");
});

test("a tag the builders never emit is dropped, and the tags after it still pair up", () => {
  const nodes = parseSvg('<g><script><circle r="1"/></script><circle r="2"/></g>');
  const [group] = nodes;

  assert.equal(nodes.length, 1);
  assert.deepEqual(
    group?.children.map((child) => (typeof child === "string" ? child : child.tag)),
    ["circle"],
  );
});

test("an event attribute is never carried onto an element", () => {
  const [circle] = parseSvg('<circle r="1" onclick="x()"/>');

  assert.equal(circle?.props.onclick, undefined);
});
