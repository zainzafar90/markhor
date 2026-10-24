import assert from "node:assert/strict";

import type { RefreshTarget } from "./send-decision.ts";
import { createOutbox } from "./send-outbox.ts";
import { manualClock, memoryStorage, type ScriptedApi } from "./send-test-kit.ts";

export function setup(api: ScriptedApi) {
  const storage = memoryStorage();
  const clock = manualClock();
  const refreshes: RefreshTarget[] = [];
  let unauthorized = 0;
  const outbox = createOutbox({
    api,
    storage,
    clock,
    onUnauthorized: () => {
      unauthorized += 1;
    },
    onRefresh: (target) => refreshes.push(target),
  });

  return { outbox, storage, clock, refreshes, unauthorized: () => unauthorized };
}

export function onlyState(outbox: ReturnType<typeof createOutbox>): string {
  const entry = outbox.entries()[0];

  assert.equal(outbox.entries().length, 1);
  assert.ok(entry?.kind === "pending");
  return entry.state.kind;
}
