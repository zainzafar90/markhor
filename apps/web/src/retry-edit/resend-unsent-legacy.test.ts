import assert from "node:assert/strict";
import { test } from "node:test";

import { memoryStorage } from "../send/send-test-kit.ts";
import { createUnsentStore } from "./resend-unsent-store.ts";

test("an older tab's second edit survives a previous legacy migration", () => {
  const storage = memoryStorage();

  storage.setItem("markhor.resend-unsent:c1", "first edit");
  createUnsentStore(storage).list("c1");
  storage.setItem("markhor.resend-unsent:c1", "second edit");

  const list = createUnsentStore(storage).list("c1");

  assert.deepEqual(list.map((item) => item.text).toSorted(), ["first edit", "second edit"]);
  assert.equal(storage.getItem("markhor.resend-unsent:c1"), null);
  assert.equal(createUnsentStore(storage).list("c1").length, 2);
});

test("the same legacy plaintext reappearing does not duplicate its pending send", () => {
  const storage = memoryStorage();

  storage.setItem("markhor.resend-unsent:c1", "same edit");

  const first = createUnsentStore(storage).list("c1")[0];

  storage.setItem("markhor.resend-unsent:c1", "same edit");

  const next = createUnsentStore(storage).list("c1");

  assert.equal(next.length, 1);
  assert.equal(next[0]?.sendId, first?.sendId);
});

test("two migrations that both observe an absent legacy record keep both edits", () => {
  const base = memoryStorage();
  let interleave = true;
  const storage = {
    ...base,
    get length() {
      return base.length;
    },
    getItem(key: string): string | null {
      const value = base.getItem(key);

      if (key === "markhor.resend-unsent:c1:legacy" && value === null && interleave) {
        interleave = false;
        base.setItem("markhor.resend-unsent:c1", "second edit");
        createUnsentStore(base).list("c1");
      }

      return value;
    },
  };

  base.setItem("markhor.resend-unsent:c1", "first edit");
  createUnsentStore(storage).list("c1");

  assert.deepEqual(
    createUnsentStore(base)
      .list("c1")
      .map((item) => item.text)
      .toSorted(),
    ["first edit", "second edit"],
  );
});
