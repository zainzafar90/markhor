import assert from "node:assert/strict";
import { test } from "node:test";

import { createDraftWrites } from "./pr-draft-writes.ts";

test("discard waits for an in-flight autosave before deleting the draft", async () => {
  const writes = createDraftWrites();
  const operations: string[] = [];
  let release!: () => void;
  const saving = new Promise<void>((resolve) => (release = resolve));
  const save = writes.run(async () => {
    await saving;
    operations.push("save");
  });
  const discard = writes.run(async () => {
    operations.push("discard");
  });

  await Promise.resolve();
  assert.deepEqual(operations, []);
  release();
  await Promise.all([save, discard]);
  assert.deepEqual(operations, ["save", "discard"]);
});

test("submit follows autosave and clears pending saves before they run", async () => {
  const writes = createDraftWrites();
  const operations: string[] = [];
  let held: string | null = "draft";
  let release!: () => void;
  const saving = new Promise<void>((resolve) => (release = resolve));
  const save = writes.run(async () => {
    await saving;
    operations.push("save");
  });
  const submit = writes.run(async () => {
    operations.push("submit");
    held = null;
  });
  const lateSave = writes.run(async () => {
    if (held !== null) {
      operations.push("recreated draft");
    }
  });

  await Promise.resolve();
  assert.deepEqual(operations, []);
  release();
  await Promise.all([save, submit, lateSave]);
  assert.deepEqual(operations, ["save", "submit"]);
});

test("a failed write remains rejected without blocking a later discard", async () => {
  const writes = createDraftWrites();
  const failed = writes.run(async () => {
    throw new Error("network failure");
  });
  const discard = writes.run(async () => "discarded");

  await assert.rejects(failed, /network failure/);
  assert.equal(await discard, "discarded");
});
