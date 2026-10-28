import assert from "node:assert/strict";
import { test } from "node:test";

import { thoughtLine, thoughtTail } from "./activity-text.ts";

test("a long header value never exposes words after its masking context", () => {
  const text = `Authorization: Bearer ${"private phrase ".repeat(600)}`;

  assert.ok(!(thoughtLine(text) ?? "").includes("private"));
  assert.ok(!thoughtTail(text, 6).join(" ").includes("private"));
});

test("a long quoted credential keeps its distant key in the masked excerpt", () => {
  const text = `Earlier thought.\npassword="${"private phrase ".repeat(600)}"`;

  assert.ok(!(thoughtLine(text) ?? "").includes("private"));
  assert.ok(!thoughtTail(text, 6).join(" ").includes("private"));
});

test("a huge ordinary line still supplies a bounded readable thought", () => {
  const text = "Thinking about the build. ".repeat(20_000);

  assert.equal(thoughtLine(text), "Thinking about the build.");
  assert.ok(thoughtTail(text, 6).length > 0);
});

test("a long line excerpt never begins inside an earlier header's value", () => {
  const text = `Authorization: Bearer ${"private phrase ".repeat(600)}\n${"Ordinary thought. ".repeat(600)}`;

  assert.ok(!(thoughtLine(text) ?? "").includes("private"));
  assert.ok(!thoughtTail(text, 6).join(" ").includes("private"));
});
