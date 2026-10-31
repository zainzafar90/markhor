import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../../api/uuid-v7.ts";
import type { StashSummary } from "../../contract/conversation/draft-stash-contract.ts";
import { createMockApi } from "../../mock/mock-api.ts";
import { memoryStorage } from "../../send/send-record.ts";
import { restoreStashedDraft } from "./stash-restore.ts";
import { pendingRestores } from "./stash-restore-storage.ts";

async function fixture() {
  const api = createMockApi({ stepDelayMs: 0 });
  const storage = memoryStorage();
  const saved = await api.saveStash({ stash_id: uuidV7(), text: "keep this text" });

  assert.equal(saved.kind, "ok");

  if (saved.kind !== "ok") {
    throw new Error("fixture could not stash a draft");
  }

  const entry: StashSummary = saved.value.entry;

  return {
    api,
    storage,
    entry,
    environmentKey: "paired",
    conversationId: "chat",
    canReceive: () => true,
    reportUnauthorized: () => {},
  };
}

test("a lost reply remains recoverable after the restore controller is recreated", async () => {
  const options = await fixture();
  const applied: string[] = [];
  const apply = (text: string): void => {
    applied.push(text);
  };

  options.api.setNetwork({ mode: "drop_after_commit" });
  await assert.rejects(restoreStashedDraft({ ...options, apply }));
  assert.deepEqual(applied, []);
  assert.deepEqual(pendingRestores(options.storage, "paired", "chat"), [options.entry]);
  options.api.setNetwork({ mode: "online" });
  await restoreStashedDraft({ ...options, apply });

  assert.deepEqual(applied, ["keep this text"]);
  assert.deepEqual(pendingRestores(options.storage, "paired", "chat"), []);
});

test("failed draft persistence keeps the server result available to its owner", async () => {
  const options = await fixture();

  await assert.rejects(
    restoreStashedDraft({
      ...options,
      apply: () => {
        throw new Error("storage is full");
      },
    }),
    /storage is full/,
  );

  const applied: string[] = [];

  await restoreStashedDraft({
    ...options,
    apply: (text) => {
      applied.push(text);
    },
  });
  assert.deepEqual(applied, ["keep this text"]);
});

test("a lost acknowledgement reply retries acknowledgement without applying the text twice", async () => {
  const options = await fixture();
  const applied: string[] = [];

  await assert.rejects(
    restoreStashedDraft({
      ...options,
      apply: (text) => {
        applied.push(text);
        options.api.setNetwork({ mode: "drop_after_commit" });
      },
    }),
  );
  options.api.setNetwork({ mode: "online" });
  await restoreStashedDraft({
    ...options,
    apply: (text) => {
      applied.push(text);
    },
  });

  assert.deepEqual(applied, ["keep this text"]);
  assert.deepEqual(pendingRestores(options.storage, "paired", "chat"), []);
});

test("blocked recovery storage prevents claiming a draft that cannot be recovered", async () => {
  const options = await fixture();
  const storage = {
    ...options.storage,
    setItem: () => {
      throw new Error("blocked");
    },
  };

  await assert.rejects(restoreStashedDraft({ ...options, storage, apply: () => {} }), /blocked/);

  const listed = await options.api.listStash();

  assert.equal(listed.kind, "ok");

  if (listed.kind === "ok") {
    assert.deepEqual(listed.value.entries, [options.entry]);
  }
});

test("restore recovery belongs to its original chat and environment", async () => {
  const options = await fixture();

  options.api.setNetwork({ mode: "drop_after_commit" });
  await assert.rejects(restoreStashedDraft({ ...options, apply: () => {} }));

  assert.deepEqual(pendingRestores(options.storage, "primary", "chat"), []);
  assert.deepEqual(pendingRestores(options.storage, "paired", "other-chat"), []);
});

test("a closed composer leaves the claim replayable instead of applying stale text", async () => {
  const options = await fixture();
  const take = options.api.takeStash;
  const delivery = Promise.withResolvers<void>();
  const ready = Promise.withResolvers<void>();
  let current = true;
  const applied: string[] = [];

  options.api.takeStash = async (...args) => {
    const result = await take(...args);

    ready.resolve();
    await delivery.promise;
    return result;
  };

  const pending = restoreStashedDraft({
    ...options,
    canReceive: () => current,
    apply: (text) => {
      applied.push(text);
    },
  });

  await ready.promise;
  current = false;
  delivery.resolve();
  await assert.rejects(pending, /Open this chat again/);
  assert.equal(applied.length, 0);
  await restoreStashedDraft({
    ...options,
    apply: (text) => {
      applied.push(text);
    },
  });
  assert.deepEqual(applied, ["keep this text"]);
});
