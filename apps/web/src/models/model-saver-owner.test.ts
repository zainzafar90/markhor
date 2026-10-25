import assert from "node:assert/strict";
import { test } from "node:test";

import { chatModelSaver } from "./model-saver-owner.ts";
import { rig, settle, tick } from "./model-saver-test-rig.ts";

const GRACE_MS = 5;

const pastGrace = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, GRACE_MS * 4));

test("an idle saver nobody watches is released after the grace period", async () => {
  const r = await rig("haiku", "idle");
  const mount = () => chatModelSaver("idle", r.deps, GRACE_MS);
  const first = mount();
  const stop = first.subscribe(() => undefined);

  stop();
  assert.equal(mount(), first, "kept within the grace period");
  await pastGrace();
  assert.notEqual(mount(), first);
  r.stop();
});

test("a watched saver is never released", async () => {
  const r = await rig("haiku", "watched");
  const mount = () => chatModelSaver("watched", r.deps, GRACE_MS);
  const first = mount();
  const stop = first.subscribe(() => undefined);

  await pastGrace();
  assert.equal(mount(), first);
  stop();
  r.stop();
});

test("an in-flight saver outlives the grace period and is released once settled", async () => {
  const r = await rig("haiku", "in-flight");
  const mount = () => chatModelSaver("in-flight", r.deps, GRACE_MS);
  const first = mount();
  const stop = first.subscribe(() => undefined);

  first.choose("opus");
  await tick();
  stop();
  await pastGrace();
  assert.equal(mount(), first, "a write in flight keeps its queue");
  r.saves[0]?.reply(r.commit("opus"));
  await settle();
  r.releaseReads();
  await settle();
  await pastGrace();
  assert.notEqual(mount(), first);
  r.stop();
});

test("an unresolved saver is kept so its unknown write still pauses picks", async () => {
  const r = await rig("haiku", "unresolved");
  const mount = () => chatModelSaver("unresolved", r.deps, GRACE_MS);
  const first = mount();
  const stop = first.subscribe(() => undefined);

  first.choose("opus");
  await tick();
  r.saves[0]?.reply({ kind: "unknown", reason: "timeout" });
  await settle();
  r.reads.splice(0).forEach((read) => read.fail());
  await settle();
  stop();
  await pastGrace();
  assert.equal(first.change().kind, "failed");
  assert.equal(mount(), first);
  r.stop();
});

test("the grace period counts from the last unsubscribe, not from creation", async () => {
  const r = await rig("haiku", "regrace");
  const grace = 40;
  const mount = () => chatModelSaver("regrace", r.deps, grace);
  const first = mount();
  const stop = first.subscribe(() => undefined);

  await new Promise((resolve) => setTimeout(resolve, 30));
  stop();
  await new Promise((resolve) => setTimeout(resolve, 20));
  assert.equal(mount(), first, "only 20 ms unwatched, inside the grace");
  r.stop();
});
