import assert from "node:assert/strict";
import { test } from "node:test";

import {
  NEXT_STEP_TOOL,
  SHOW_FILE_TOOL,
  readNextStep,
  readShowFile,
  type ToolOutputSource,
} from "./show-tool-output.ts";

function source(
  name: string,
  output: unknown,
  patch: Partial<ToolOutputSource> = {},
): ToolOutputSource {
  const text = typeof output === "string" ? output : JSON.stringify(output);

  return { name, is_error: false, output_preview: text, blob_id: null, ...patch };
}

const PNG = { path: "shots/a.png", size: 2048, kind: "image" };

test("a show_file result reads with its caption", () => {
  const found = readShowFile(source(SHOW_FILE_TOOL, { files: [PNG], caption: "Login page" }));

  assert.deepEqual(found, { files: [PNG], caption: "Login page" });
});

test("a missing caption reads as none", () => {
  assert.equal(readShowFile(source(SHOW_FILE_TOOL, { files: [PNG] }))?.caption, null);
});

test("a failed, cut, empty or foreign result falls back to the tool row", () => {
  const good = { files: [PNG] };

  assert.equal(readShowFile(source(SHOW_FILE_TOOL, good, { is_error: true })), null);
  assert.equal(readShowFile(source(SHOW_FILE_TOOL, good, { blob_id: "b" })), null);
  assert.equal(readShowFile(source(SHOW_FILE_TOOL, good, { output_preview: null })), null);
  assert.equal(readShowFile(source(NEXT_STEP_TOOL, good)), null);
  assert.equal(readShowFile(source(SHOW_FILE_TOOL, '{"files":[{"path":"a')), null);
});

test("a show_file result outside the shape falls back", () => {
  const five = { files: Array.from({ length: 5 }, () => PNG) };

  assert.equal(readShowFile(source(SHOW_FILE_TOOL, { files: [] })), null);
  assert.equal(readShowFile(source(SHOW_FILE_TOOL, five)), null);
  assert.equal(readShowFile(source(SHOW_FILE_TOOL, { files: [{ ...PNG, kind: "video" }] })), null);
  assert.equal(readShowFile(source(SHOW_FILE_TOOL, { files: [{ ...PNG, size: -1 }] })), null);
  assert.equal(readShowFile(source(SHOW_FILE_TOOL, { files: [{ ...PNG, path: "" }] })), null);
  assert.equal(readShowFile(source(SHOW_FILE_TOOL, { files: [PNG], caption: 4 })), null);
  assert.equal(readShowFile(source(SHOW_FILE_TOOL, [PNG])), null);
});

test("a next_step result reads with and without a question", () => {
  const full = { recap: "Done.", question: "Ship it?", replies: ["Yes", "Not yet"] };

  assert.deepEqual(readNextStep(source(NEXT_STEP_TOOL, full)), full);
  assert.deepEqual(readNextStep(source(NEXT_STEP_TOOL, { recap: "Done." })), {
    recap: "Done.",
    question: null,
    replies: [],
  });
});

test("replies without a question, or a bad shape, fall back", () => {
  const bad = { recap: "x", question: "q" };

  assert.equal(readNextStep(source(NEXT_STEP_TOOL, { recap: "x", replies: ["Yes"] })), null);
  assert.equal(readNextStep(source(NEXT_STEP_TOOL, { recap: " " })), null);
  assert.equal(readNextStep(source(NEXT_STEP_TOOL, { recap: "x", question: 3 })), null);
  assert.equal(readNextStep(source(NEXT_STEP_TOOL, { ...bad, replies: [1] })), null);
  assert.equal(readNextStep(source(NEXT_STEP_TOOL, { recap: "x" }, { is_error: true })), null);
});
