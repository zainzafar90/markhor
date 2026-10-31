import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrDraftKey } from "./pr-draft-queries.ts";
import { draftWrites } from "./pr-draft-writes.ts";

const KEY: PrDraftKey = { projectId: "project", number: 12, kind: "review", threadId: null };

test("a remounted draft waits for the old mount's autosave before discarding", async () => {
  const oldMount = draftWrites("environment", KEY);
  const newMount = draftWrites("environment", KEY);
  const operations: string[] = [];
  let release!: () => void;
  const saving = new Promise<void>((resolve) => (release = resolve));
  const save = oldMount.run(async () => {
    await saving;
    operations.push("save");
  });
  const discard = newMount.run(async () => {
    operations.push("discard");
  });

  await Promise.resolve();
  await Promise.resolve();
  assert.equal(operations.length, 0);
  release();
  await Promise.all([save, discard]);
  assert.deepEqual(operations, ["save", "discard"]);
});

test("draft writes do not block another environment, project, PR, kind or thread", async () => {
  const held = draftWrites("isolated", KEY);
  let release!: () => void;
  const waiting = new Promise<void>((resolve) => (release = resolve));
  const blocked = held.run(() => waiting);
  const separate = [
    draftWrites("another", KEY),
    draftWrites("isolated", { ...KEY, projectId: "another" }),
    draftWrites("isolated", { ...KEY, number: 13 }),
    draftWrites("isolated", { ...KEY, kind: "comment" }),
    draftWrites("isolated", { ...KEY, threadId: "thread" }),
  ];

  await Promise.all(separate.map((writes) => writes.run(async () => true)));
  release();
  await blocked;
});

test("an old queue handle rejoins the shared queue after its earlier writes finish", async () => {
  const oldMount = draftWrites("reused", KEY);

  await oldMount.run(async () => true);

  const newMount = draftWrites("reused", KEY);
  const operations: string[] = [];
  let release!: () => void;
  const waiting = new Promise<void>((resolve) => (release = resolve));
  const send = newMount.run(async () => {
    await waiting;
    operations.push("submit");
  });
  const lateSave = oldMount.run(async () => {
    operations.push("save");
  });

  await Promise.resolve();
  await Promise.resolve();
  assert.equal(operations.length, 0);
  release();
  await Promise.all([send, lateSave]);
  assert.deepEqual(operations, ["submit", "save"]);
});
