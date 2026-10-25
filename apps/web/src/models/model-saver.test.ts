import assert from "node:assert/strict";
import { test } from "node:test";

import { sendModel, shownModel } from "./model-change.ts";
import { modelSaver } from "./model-saver.ts";
import { chatModelSaver } from "./model-saver-owner.ts";
import { rejected, rig, settle, tick } from "./model-saver-test-rig.ts";

test("a remount reuses the chat's saver so an old queue cannot revive", async () => {
  const r = await rig("haiku", "remount");
  const mount = () => chatModelSaver("remount", r.deps);

  mount().choose("opus");
  await tick();
  mount().choose("fable");
  mount().choose("sonnet");
  r.saves[0]?.reply(r.commit("opus"));
  await settle();
  r.releaseReads();
  await settle();
  r.saves[1]?.reply(r.commit("sonnet"));
  await settle();
  r.releaseReads();
  await settle();
  assert.deepEqual(
    r.saves.map((save) => save.model),
    ["opus", "sonnet"],
  );
  assert.equal(r.saves[1]?.expected, 10, "sent from the saved revision");
  assert.deepEqual(r.cached(), { model: "sonnet", revision: 20 });
  assert.deepEqual(mount().change(), { kind: "idle" });
  r.stop();
});

test("a late own reply cannot hide a newer save when the reconcile read fails", async () => {
  const r = await rig("haiku", "late");
  const saver = modelSaver(() => r.deps);

  saver.choose("opus");
  await tick();

  const late = r.commit("opus");

  r.commit("sonnet");
  void r.client.invalidateQueries({ queryKey: r.listKey });
  await tick();
  r.releaseReads();
  await tick();
  r.saves[0]?.reply(late);
  await settle();
  r.reads.splice(0).forEach((read) => read.fail());
  await settle();

  const saved = r.cached()?.model ?? null;

  assert.deepEqual(r.cached(), { model: "sonnet", revision: 20 });
  assert.equal(r.client.getQueryState(r.listKey)?.status, "error");
  assert.deepEqual(saver.change(), { kind: "idle" });
  assert.equal(sendModel(saved, saver.change()), "sonnet");
  r.stop();
});

test("a timeout pauses the queued pick until a re-read resolves it", async () => {
  const r = await rig("haiku", "timeout");
  const saver = modelSaver(() => r.deps);

  saver.choose("opus");
  await tick();
  saver.choose("sonnet");
  r.commit("opus");
  r.saves[0]?.reply({ kind: "unknown", reason: "timeout" });
  await settle();
  assert.equal(r.saves.length, 1, "nothing sent past an unknown outcome");
  assert.deepEqual(saver.change(), { kind: "saving", model: "sonnet" });
  r.releaseReads();
  await settle();
  assert.equal(r.saves[1]?.model, "sonnet");
  assert.equal(r.saves[1]?.expected, 10, "sent from the re-read revision");
  r.saves[1]?.reply(r.commit("sonnet"));
  await settle();
  r.releaseReads();
  await settle();
  assert.deepEqual(r.cached(), { model: "sonnet", revision: 20 });
  r.stop();
});

test("a failed re-read keeps writes paused until the next pick re-reads", async () => {
  const r = await rig("haiku", "paused");
  const saver = modelSaver(() => r.deps);

  saver.choose("opus");
  await tick();
  r.saves[0]?.reply({ kind: "unknown", reason: "timeout" });
  await settle();
  r.reads.splice(0).forEach((read) => read.fail());
  await settle();
  assert.equal(saver.change().kind, "failed");
  assert.equal(shownModel(r.cached()?.model ?? "", saver.change()), "haiku");
  saver.choose("sonnet");
  await settle();
  assert.equal(r.saves.length, 1, "re-reads before writing again");
  r.releaseReads();
  await settle();
  assert.equal(r.saves[1]?.model, "sonnet");
  r.stop();
});

test("a conflict drops the queued pick and shows the server's model", async () => {
  const r = await rig("haiku", "conflict");
  const saver = modelSaver(() => r.deps);

  saver.choose("opus");
  await tick();
  saver.choose("fable");
  r.commit("sonnet");
  r.saves[0]?.reply(rejected(409, "settings_conflict"));
  await settle();
  r.releaseReads();
  await settle();
  assert.equal(r.saves.length, 1);
  assert.deepEqual(r.cached(), { model: "sonnet", revision: 10 });
  assert.deepEqual(saver.change(), {
    kind: "failed",
    message: "Model not changed: it was changed elsewhere first.",
  });
  r.stop();
});

test("a list read older than the write cannot overwrite the saved pick", async () => {
  const r = await rig("haiku", "older");
  const saver = modelSaver(() => r.deps);

  void r.client.invalidateQueries({ queryKey: r.listKey });
  await tick();
  saver.choose("opus");
  await tick();
  r.saves[0]?.reply(r.commit("opus"));
  await settle();
  r.releaseReads();
  await settle();
  assert.deepEqual(r.cached(), { model: "opus", revision: 10 });
  r.stop();
});

test("re-picking the model in flight sends nothing more", async () => {
  const r = await rig("haiku", "repick");
  const saver = modelSaver(() => r.deps);

  saver.choose("opus");
  await tick();
  saver.choose("fable");
  saver.choose("opus");
  r.saves[0]?.reply(r.commit("opus"));
  await settle();
  assert.equal(r.saves.length, 1);
  assert.deepEqual(saver.change(), { kind: "idle" });
  r.stop();
});
