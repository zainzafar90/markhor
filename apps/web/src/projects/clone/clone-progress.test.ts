import assert from "node:assert/strict";
import { test } from "node:test";

import { readCloneProgressFrame } from "../../contract/workspace/clone/clone-progress-contract.ts";
import { cloneProgress, progressLabel } from "./clone-progress.ts";

const ID = "01900000-0000-7000-8000-000000000001";

test("names phase and percent for the matching project only", () => {
  const frame = { project_id: ID, phase: "Receiving objects", percent: 42 };

  assert.equal(progressLabel(frame, ID), "Receiving objects 42%");
  assert.equal(progressLabel(frame, "other"), "");
  assert.equal(progressLabel(null, ID), "");
});

test("odd frames stay inside one line", () => {
  assert.equal(
    progressLabel({ project_id: ID, phase: "Resolving", percent: null }, ID),
    "Resolving",
  );
  assert.equal(progressLabel({ project_id: ID, phase: "x", percent: 900 }, ID), "x 100%");
  assert.equal(progressLabel({ project_id: ID, phase: "y".repeat(80), percent: 1 }, ID).length, 43);
});

test("the store keeps the newest frame", () => {
  cloneProgress.apply({ project_id: ID, phase: "a", percent: 1 });
  cloneProgress.apply({ project_id: ID, phase: "b", percent: 2 });

  assert.equal(cloneProgress.latest()?.phase, "b");
});

test("the wire frame is read strictly", () => {
  const ok = readCloneProgressFrame({ project_id: ID, phase: "p", percent: null });

  assert.equal(ok.percent, null);
  assert.throws(() => readCloneProgressFrame({ project_id: "nope", phase: "p", percent: 1 }));
  assert.throws(() => readCloneProgressFrame({ project_id: ID, phase: 5, percent: 1 }));
  assert.throws(() => readCloneProgressFrame({ project_id: ID, phase: "p", percent: -1 }));
});
