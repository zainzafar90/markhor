import assert from "node:assert/strict";
import { test } from "node:test";

import {
  NEXT_STEP_TOOL,
  SHOW_FILE_TOOL,
  readNextStep,
  readShowFile,
  type ToolOutputSource,
} from "./show-tool-output.ts";

function source(name: string, output: unknown): ToolOutputSource {
  return { name, is_error: false, output_preview: JSON.stringify(output), blob_id: null };
}

const PNG = { path: "shots/a.png", size: 2048, kind: "image" };
const OK = { recap: "x".repeat(300), question: "q".repeat(100), replies: ["r".repeat(24), "b"] };

function step(patch: object) {
  return readNextStep(source(NEXT_STEP_TOOL, { ...OK, ...patch }));
}

test("text at the server limits reads", () => {
  assert.notEqual(step({}), null);
});

test("text over the server limits falls back", () => {
  assert.equal(step({ recap: "x".repeat(301) }), null);
  assert.equal(step({ question: "q".repeat(101) }), null);
  assert.equal(step({ replies: ["r".repeat(25)] }), null);
  assert.equal(step({ replies: ["a", "b", "c"] }), null);
  assert.equal(step({ replies: Array.from({ length: 100 }, () => "a") }), null);
});

test("limits count characters after trimming", () => {
  assert.notEqual(step({ recap: `  ${"x".repeat(300)}  ` }), null);
  assert.notEqual(step({ replies: ["😀".repeat(24)] }), null);
  assert.equal(step({ replies: ["😀".repeat(25)] }), null);
});

function withCaption(caption: string) {
  return readShowFile(source(SHOW_FILE_TOOL, { files: [PNG], caption }));
}

function withPath(path: string) {
  return readShowFile(source(SHOW_FILE_TOOL, { files: [{ ...PNG, path }] }));
}

test("a caption over 200 characters falls back", () => {
  assert.notEqual(withCaption("c".repeat(200)), null);
  assert.equal(withCaption("c".repeat(201)), null);
});

test("a path that is not plainly relative falls back", () => {
  const bad = [
    "/etc/passwd",
    "../a.png",
    "a/../b.png",
    "a\\b.png",
    "C:\\a.png",
    "C:a.png",
    "a\0.png",
  ];

  for (const path of bad) {
    assert.equal(withPath(path), null, path);
  }

  assert.notEqual(withPath("a/b..c.png"), null);
});
