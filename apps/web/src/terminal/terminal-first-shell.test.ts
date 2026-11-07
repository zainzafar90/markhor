import assert from "node:assert/strict";
import { test } from "node:test";

import { firstShellStep, type FirstShellState } from "./terminal-first-shell.ts";

const base: FirstShellState = {
  shown: true,
  ready: true,
  listed: 0,
  opening: false,
  decided: false,
};

test("an empty first view opens one shell", () => {
  assert.equal(firstShellStep(base), "open");
});

test("an existing shell consumes the decision so closing it opens nothing", () => {
  assert.equal(firstShellStep({ ...base, listed: 1 }), "consume");
  assert.equal(firstShellStep({ ...base, listed: 1, decided: true }), "done");
  assert.equal(firstShellStep({ ...base, listed: 0, decided: true }), "done");
});

test("hidden or unresolved panes wait", () => {
  assert.equal(firstShellStep({ ...base, shown: false }), "wait");
  assert.equal(firstShellStep({ ...base, ready: false }), "wait");
  assert.equal(firstShellStep({ ...base, opening: true }), "consume");
});
