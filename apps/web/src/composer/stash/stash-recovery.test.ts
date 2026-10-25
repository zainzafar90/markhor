import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../../api/uuid-v7.ts";
import { createMockApi } from "../../mock/mock-api.ts";

test("a dropped restore reply replays for its owner while another device loses", async () => {
  const api = createMockApi({ stepDelayMs: 0 });
  const stashId = uuidV7();
  const requestId = uuidV7();

  assert.equal((await api.saveStash({ stash_id: stashId, text: "saved text" })).kind, "ok");
  api.setNetwork({ mode: "drop_after_commit" });
  assert.equal((await api.takeStash(stashId, requestId)).kind, "unknown");
  api.setNetwork({ mode: "online" });

  const other = await api.takeStash(stashId, uuidV7());
  const replay = await api.takeStash(stashId, requestId);

  assert.equal(other.kind, "rejected");
  assert.equal(replay.kind, "ok");

  if (replay.kind === "ok") {
    assert.equal(replay.value.text, "saved text");
  }
});

test("a stale eviction approval cannot consume the next oldest draft", async () => {
  const api = createMockApi({ stepDelayMs: 0 });
  const oldest = uuidV7();

  await api.saveStash({ stash_id: oldest, text: "original victim" });

  for (let at = 1; at < 20; at += 1) {
    await api.saveStash({ stash_id: uuidV7(), text: `draft ${at}` });
  }

  const saved = await api.saveStash({ stash_id: uuidV7(), text: "device B" }, oldest);
  const before = await api.listStash();
  const stale = await api.saveStash({ stash_id: uuidV7(), text: "device A" }, oldest);

  assert.equal(saved.kind, "ok");
  assert.equal(stale.kind, "rejected");
  assert.deepEqual(await api.listStash(), before);
});
