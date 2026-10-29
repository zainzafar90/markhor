import assert from "node:assert/strict";
import { test } from "node:test";

import { allowed, parseSvg } from "./svg-markup.ts";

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

test("style, links and event attributes are never carried onto an element", () => {
  const [circle] = parseSvg(
    '<circle r="1" style="fill:red" href="x" xlink:href="y" onclick="x()"/>',
  );

  assert.deepEqual(circle?.props, { r: "1" });
});

test("a value with url() is refused, except a clip-path to a local id", () => {
  assert.equal(allowed("fill", "url(#a)"), false);
  assert.equal(allowed("fill", "url(https://x.test/a.svg)"), false);
  assert.equal(allowed("clip-path", "url(https://x.test/a.svg#a)"), false);
  assert.equal(allowed("clip-path", "url(#scr-night)"), true);
});

test("theme variables and numbers pass as plain values", () => {
  assert.equal(allowed("fill", "var(--anatomy-lo)"), true);
  assert.equal(allowed("transform", "matrix(1 0 0 1 4.5 -2)"), true);
  assert.equal(allowed("d", "M0 0L1 1Z"), true);
});

test("an attribute off the list is refused", () => {
  assert.equal(allowed("filter", "blur(2)"), false);
  assert.equal(allowed("onload", "x"), false);
});
