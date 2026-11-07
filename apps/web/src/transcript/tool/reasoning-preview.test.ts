import assert from "node:assert/strict";
import { test } from "node:test";

import { reasoningPreview } from "./reasoning-preview.ts";

test("emphasis, code ticks, links and headings read as plain text", () => {
  assert.equal(reasoningPreview("**Planning the change**\n\nbody"), "Planning the change");
  assert.equal(reasoningPreview("## Check `pnpm test` now"), "Check pnpm test now");
  assert.equal(reasoningPreview("See [the spec](https://a.dev) _soon_"), "See the spec soon");
  assert.equal(reasoningPreview("- *first* item"), "first item");
});

test("leading blank lines are skipped and an empty thought is empty", () => {
  assert.equal(reasoningPreview("\n\n  Reading the request"), "Reading the request");
  assert.equal(reasoningPreview(""), "");
});

test("a snake_case word keeps its underscores", () => {
  assert.equal(reasoningPreview("rename tool_id to id"), "rename tool_id to id");
});

test("secrets are masked and long lines are cut", () => {
  assert.equal(
    reasoningPreview("token sk-abcdefghijklmnop1234567890").includes("abcdefghij"),
    false,
  );
  assert.ok(reasoningPreview("word ".repeat(100)).length <= 120);
});
