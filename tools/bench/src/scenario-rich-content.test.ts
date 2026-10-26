import assert from "node:assert/strict";
import { test } from "node:test";

import {
  diagramPrompt,
  flowchartSource,
  formulaPrompt,
  remoteImagePrompt,
} from "./scenario-rich-content.ts";

test("the flowchart has the node count the gate names, so S33 draws a 100-node diagram", () => {
  const nodes = new Set(flowchartSource(100, 0).match(/N\d+/g));

  assert.equal(nodes.size, 100);
});

test("each seed gives a different diagram, so the cache cannot answer a later draw", () => {
  assert.notEqual(flowchartSource(100, 1), flowchartSource(100, 2));
});

test("a diagram prompt stays under the 16 KiB diagram limit, so the draw is what is timed", () => {
  const source = flowchartSource(100, 1);

  assert.ok(new TextEncoder().encode(source).length < 16 * 1024);
  assert.ok(source.split("\n").length <= 256);
});

test("the fence opens at a line start after a blank line, so the echo reply draws it", () => {
  assert.ok(diagramPrompt("graph TD\nA-->B").includes("\n\n```mermaid\ngraph TD"));
});

test("formulas are distinct per round, and images name a host that cannot resolve", () => {
  assert.notEqual(formulaPrompt(200, 1), formulaPrompt(200, 2));
  assert.equal(formulaPrompt(200, 1).match(/\\\(/g)?.length, 200);
  assert.ok(remoteImagePrompt(3, 0).includes("https://bench-remote.invalid/0/2.png"));
});
