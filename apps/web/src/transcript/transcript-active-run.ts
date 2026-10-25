import type { Block } from "../contract/block-contract.ts";
import type { ZenroEvent } from "../contract/event-contract.ts";
import { isSteerStatus } from "../steer/steer-status.ts";
import type { BlockIndex } from "./transcript-blocks.ts";
import { createRunClock, type RunClock } from "./transcript-run-clock.ts";

/* remembers which run each command started */
export type RunTracker = {
  clock: RunClock;
  trackBlocks(changed: readonly Block[]): void;
  trackEvent(event: ZenroEvent, changed: readonly Block[]): void;
  activeRunId(blocks: BlockIndex): string | null;
  clear(): void;
};

/* newest prompt decides; steers ride inside it */
function findActiveRunId(blocks: BlockIndex, runs: ReadonlyMap<string, string>): string | null {
  const order = blocks.order();

  for (let index = order.length - 1; index >= 0; index -= 1) {
    const block = blocks.get(order[index] ?? "");

    if (block?.kind !== "user_text" || block.status === "queued" || isSteerStatus(block.status)) {
      continue;
    }

    const isActive = block.status === "running" || block.status === "dispatching";

    return isActive && block.command_id ? (runs.get(block.command_id) ?? null) : null;
  }

  return null;
}

export function createRunTracker(): RunTracker {
  const runs = new Map<string, string>();
  const clock = createRunClock();

  function trackBlocks(changed: readonly Block[]): void {
    for (const block of changed) {
      if (block.command_id !== null && block.run_id !== null) {
        runs.set(block.command_id, block.run_id);
      }
    }
  }

  return {
    clock,
    trackBlocks,
    trackEvent(event, changed) {
      if (event.type === "run.started" && event.command_id && event.run_id) {
        runs.set(event.command_id, event.run_id);
      }

      clock.track(event);
      trackBlocks(changed);
    },
    activeRunId: (blocks) => findActiveRunId(blocks, runs),
    clear: () => runs.clear(),
  };
}
