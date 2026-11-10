import assert from "node:assert/strict";
import { test } from "node:test";

import {
  planBody,
  planPreview,
  planSource,
  planTitle,
  readCutPlan,
  readPlan,
} from "./plan-card-model.ts";

const lines = (count: number): string =>
  Array.from({ length: count }, (_, index) => `line ${index + 1}`).join("\n");

test("readPlan reads the plan text from the tool input", () => {
  assert.deepEqual(readPlan(JSON.stringify({ plan: "# Do it\n- step", allowedPrompts: [] })), {
    markdown: "# Do it\n- step",
  });
});

test("readPlan gives null for cut JSON, a missing plan or an empty one", () => {
  assert.equal(readPlan('{"plan":"# Do it\\n- st'), null);
  assert.equal(readPlan(JSON.stringify({ other: "x" })), null);
  assert.equal(readPlan(JSON.stringify({ plan: "  " })), null);
  assert.equal(readPlan(JSON.stringify({ plan: 4 })), null);
  assert.equal(readPlan("null"), null);
});

test("a short plan is not clipped", () => {
  assert.deepEqual(planPreview(lines(19)), { text: lines(19), clipped: false });
});

test("a plan over 20 lines shows its first 10 and is clipped", () => {
  assert.deepEqual(planPreview(lines(21)), { text: lines(10), clipped: true });
});

test("one very long line is clipped too", () => {
  const preview = planPreview("x".repeat(1000));

  assert.equal(preview.clipped, true);
  assert.ok(preview.text.length < 1000);
});

test("the source is the preview, else the stored input, else nothing", () => {
  const whole = JSON.stringify({ plan: "# Plan" });

  assert.deepEqual(planSource({ input_preview: whole, input_blob_id: null }), {
    kind: "preview",
    markdown: "# Plan",
  });
  assert.deepEqual(planSource({ input_preview: '{"plan":"cut', input_blob_id: "b1" }), {
    kind: "blob",
    blobId: "b1",
  });
  assert.deepEqual(planSource({ input_preview: '{"other":1', input_blob_id: null }), {
    kind: "none",
  });
});

test("a cut input with no stored copy shows the text it has, marked cut", () => {
  const cut = '{"plan":"# Do it\\n- one\\n- tw';

  assert.deepEqual(planSource({ input_preview: cut, input_blob_id: null }), {
    kind: "cut",
    markdown: "# Do it\n- one\n- tw",
  });
});

test("a cut inside an escape drops the half escape", () => {
  assert.deepEqual(readCutPlan('{"plan":"line\\'), { markdown: "line" });
  assert.deepEqual(readCutPlan('{"plan":"a\\u00'), { markdown: "a" });
  assert.equal(readCutPlan('{"plan":"'), null);
  assert.equal(readCutPlan("{"), null);
});

test("the title is the first heading", () => {
  assert.equal(planTitle("intro\n## Move the cache\n- a"), "Move the cache");
  assert.equal(planTitle("no heading here"), null);
});

test("a leading heading is dropped from the body, since the head shows it", () => {
  assert.equal(planBody("# Move it\n\n1. one\n2. two"), "1. one\n2. two");
  assert.equal(planBody("\n## Move it\ntext"), "text");
});

test("a plan not opening with a heading keeps its body whole", () => {
  assert.equal(planBody("intro\n# Later heading"), "intro\n# Later heading");
  assert.equal(planBody("no heading"), "no heading");
});

test("a Codex proposed plan draws the same card as a Claude one", () => {
  const input = JSON.stringify({ plan: "# Ship it\n- one step" });

  assert.deepEqual(planSource({ input_preview: input, input_blob_id: null }), {
    kind: "preview",
    markdown: "# Ship it\n- one step",
  });
  assert.equal(planTitle("# Ship it\n- one step"), "Ship it");
});

const readTitled = (title: unknown) => readPlan(JSON.stringify({ plan: "# A\n- b", title }));

test("readPlan carries a typed title and drops a blank or non-text one", () => {
  assert.equal(readTitled("Ship it")?.title, "Ship it");
  assert.equal(readTitled("  ")?.title, undefined);
  assert.equal(readTitled(4)?.title, undefined);
  assert.equal(readPlan(JSON.stringify({ plan: "- b" }))?.title, undefined);
});
