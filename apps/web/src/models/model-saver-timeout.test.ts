import assert from "node:assert/strict";
import { test } from "node:test";

import { shownModel } from "./model-change.ts";
import { modelSaver } from "./model-saver.ts";
import { rig, settle, tick } from "./model-saver-test-rig.ts";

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

test("an unchanged re-read after a timeout replays the write so a skipped pick survives", async () => {
  const r = await rig("haiku", "unchanged");
  const saver = modelSaver(() => r.deps);

  saver.choose("opus");
  await tick();
  saver.choose("haiku");
  r.saves[0]?.reply({ kind: "unknown", reason: "timeout" });
  await settle();
  r.releaseReads();
  await settle();
  assert.deepEqual(saver.change(), { kind: "saving", model: "haiku" });
  assert.deepEqual(
    r.saves.map((save) => [save.model, save.expected]),
    [
      ["opus", 0],
      ["opus", 0],
    ],
    "the same write replays from the same base",
  );
  r.saves[1]?.reply(r.commit("opus"));
  await settle();
  r.releaseReads();
  await settle();
  assert.deepEqual([r.saves[2]?.model, r.saves[2]?.expected], ["haiku", 10]);
  r.saves[2]?.reply(r.commit("haiku"));
  await settle();
  r.releaseReads();
  await settle();
  assert.deepEqual(r.cached(), { model: "haiku", revision: 20 });
  assert.deepEqual(saver.change(), { kind: "idle" });
  r.stop();
});

test("a replay that also times out stays paused for the next pick", async () => {
  const r = await rig("haiku", "replay-timeout");
  const saver = modelSaver(() => r.deps);

  saver.choose("opus");
  await tick();
  r.saves[0]?.reply({ kind: "unknown", reason: "timeout" });
  await settle();
  r.releaseReads();
  await settle();
  r.saves[1]?.reply({ kind: "unknown", reason: "timeout" });
  await settle();
  assert.equal(saver.change().kind, "failed");
  assert.equal(r.saves.length, 2, "no write loop past a second timeout");
  r.commit("opus");
  saver.choose("haiku");
  await settle();
  assert.equal(r.saves.length, 2, "re-reads before writing again");
  r.releaseReads();
  await settle();
  assert.deepEqual([r.saves[2]?.model, r.saves[2]?.expected], ["haiku", 10]);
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
  assert.deepEqual(
    [r.saves[1]?.model, r.saves[1]?.expected],
    ["opus", 0],
    "unchanged: replay first",
  );
  r.saves[1]?.reply(r.commit("opus"));
  await settle();
  r.releaseReads();
  await settle();
  assert.deepEqual([r.saves[2]?.model, r.saves[2]?.expected], ["sonnet", 10]);
  r.stop();
});
