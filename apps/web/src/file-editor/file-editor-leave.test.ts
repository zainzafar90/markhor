import assert from "node:assert/strict";
import { test } from "node:test";

import { askToLeave, holdLeave } from "./file-editor-leave.ts";

test("leaving with no editor open needs no answer", async () => {
  assert.equal(await askToLeave(), true);
});

test("a clean editor lets you leave without asking", async () => {
  let asked = 0;
  const release = holdLeave({
    dirty: () => false,
    ask: async () => {
      asked += 1;

      return false;
    },
  });

  assert.equal(await askToLeave(), true);
  assert.equal(asked, 0);

  release();
});

test("a dirty editor decides, and keep editing stops the leave", async () => {
  const release = holdLeave({ dirty: () => true, ask: async () => false });

  assert.equal(await askToLeave(), false);

  release();
});

test("save or discard lets the leave go ahead", async () => {
  const release = holdLeave({ dirty: () => true, ask: async () => true });

  assert.equal(await askToLeave(), true);

  release();
});

test("a released editor no longer holds the leave", async () => {
  const release = holdLeave({ dirty: () => true, ask: async () => false });

  release();

  assert.equal(await askToLeave(), true);
});

test("an older editor releasing does not drop the newer one", async () => {
  const first = holdLeave({ dirty: () => true, ask: async () => false });
  const second = holdLeave({ dirty: () => true, ask: async () => false });

  first();

  assert.equal(await askToLeave(), false);

  second();
});
