import assert from "node:assert/strict";
import { test } from "node:test";

import { codeHeadItems, type CodeHeadActions } from "./code-head-items.ts";

const base: CodeHeadActions = {
  run: null,
  terminal: null,
  numbered: false,
  wrap: true,
  toggleNumbered: () => undefined,
  toggleWrap: () => undefined,
};

const ids = (actions: CodeHeadActions): string[] => codeHeadItems(actions).map((item) => item.id);

test("plain code offers line numbers and wrap", () => {
  assert.deepEqual(ids(base), ["numbers", "wrap"]);
});

test("shell code adds run and terminal first", () => {
  const shell = { ...base, run: () => undefined, terminal: () => undefined };

  assert.deepEqual(ids(shell), ["run", "terminal", "numbers", "wrap"]);
});

test("toggles show their state", () => {
  const items = codeHeadItems({ ...base, numbered: true });

  assert.equal(items.find((item) => item.id === "numbers")?.checked, true);
  assert.equal(items.find((item) => item.id === "wrap")?.checked, true);
});
