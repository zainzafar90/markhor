import assert from "node:assert/strict";
import { test } from "node:test";

import { footerModel, type FooterInput } from "./onboarding-footer.ts";

const READY = { label: "Continue", reason: null };

function input(patch: Partial<FooterInput>): FooterInput {
  return { step: "look", agents: READY, hasProject: false, adding: false, ...patch };
}

test("welcome has only Get started: no Back, no Skip", () => {
  assert.deepEqual(footerModel(input({ step: "welcome" })), {
    back: false,
    skip: false,
    primary: { label: "Get started", action: "next", reason: null },
    later: false,
  });
});

test("look has Back and Continue but no Skip, because choosing a look is already saved", () => {
  const model = footerModel(input({ step: "look" }));

  assert.equal(model.back, true);
  assert.equal(model.skip, false);
  assert.equal(model.primary?.label, "Continue");
});

test("machines and notifications can be skipped", () => {
  assert.equal(footerModel(input({ step: "machines" })).skip, true);
  assert.equal(footerModel(input({ step: "notifications" })).skip, true);
});

test("agents carries the continue label and the reason, so the button is never silent", () => {
  const agents = { label: "Continue without an agent", reason: "No agent is signed in yet" };
  const model = footerModel(input({ step: "agents", agents }));

  assert.equal(model.skip, true);
  assert.deepEqual(model.primary, {
    label: "Continue without an agent",
    action: "next",
    reason: "No agent is signed in yet",
  });
});

test("project without a project offers Add a folder, and Skip from the first frame", () => {
  const model = footerModel(input({ step: "project" }));

  assert.equal(model.skip, true);
  assert.deepEqual(model.primary, { label: "Add a folder", action: "add-folder", reason: null });
});

test("project with a project offers Continue instead", () => {
  const model = footerModel(input({ step: "project", hasProject: true }));

  assert.deepEqual(model.primary, { label: "Continue", action: "next", reason: null });
});

test("while the folder browser is open the footer has no primary, so nothing is greyed without words", () => {
  assert.equal(footerModel(input({ step: "project", adding: true })).primary, null);
});

test("done with a project starts a chat and offers no later link", () => {
  const model = footerModel(input({ step: "done", hasProject: true }));

  assert.deepEqual(model.primary, { label: "Start a chat", action: "start-chat", reason: null });
  assert.equal(model.later, false);
  assert.equal(model.back, false);
});

test("done without a project offers Add a project and a quiet later link", () => {
  const model = footerModel(input({ step: "done" }));

  assert.deepEqual(model.primary, { label: "Add a project", action: "add-project", reason: null });
  assert.equal(model.later, true);
});
