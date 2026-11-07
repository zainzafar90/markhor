import assert from "node:assert/strict";
import { test } from "node:test";

import { loadOnce } from "./load-once.ts";

test("repeated calls return the identical promise and load once", async () => {
  let calls = 0;
  const load = loadOnce(async () => {
    calls += 1;

    return { calls };
  });

  assert.equal(load(), load());
  await load();
  assert.equal(calls, 1);
});

test("a failed load is dropped so the next call retries", async () => {
  let calls = 0;
  const load = loadOnce(async () => {
    calls += 1;

    if (calls === 1) {
      throw new Error("offline");
    }

    return calls;
  });

  await assert.rejects(load(), /offline/);
  assert.equal(await load(), 2);
});
