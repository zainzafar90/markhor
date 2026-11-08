import assert from "node:assert/strict";
import { test } from "node:test";

import { claimBanner } from "./banner-claim.ts";

function fakeLocks(): Pick<LockManager, "request"> {
  const held = new Set<string>();

  return {
    request: (async (name: string, _options: unknown, callback: (lock: Lock | null) => unknown) => {
      const free = !held.has(name);

      held.add(name);
      callback(free ? { name, mode: "exclusive" } : null);
    }) as LockManager["request"],
  };
}

test("two tabs asking for one event: only the first may show a banner", async () => {
  const locks = fakeLocks();

  assert.equal(await claimBanner("env:1:7", locks), true);
  assert.equal(await claimBanner("env:1:7", locks), false);
  assert.equal(await claimBanner("env:1:8", locks), true);
});
