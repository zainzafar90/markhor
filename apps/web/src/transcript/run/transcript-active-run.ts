import type { Block, BlockPage, QueueSkipReason } from "../../contract/run/block-contract.ts";
import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import type { BlockIndex } from "../store/transcript-blocks.ts";
import { createRunClock, type RunClock } from "./transcript-run-clock.ts";

/* remembers which run each command started */
export type RunTracker = {
  clock: RunClock;
  trackBlocks(changed: readonly Block[]): void;
  trackPage(page: BlockPage): void;
  trackEvent(event: MarkhorEvent, changed: readonly Block[]): void;
  activeRunId(blocks: BlockIndex): string | null;
  /* newest page only; why queued sends wait */
  queueSkip(): QueueSkipReason | null;
  setQueueSkip(reason: QueueSkipReason | null): void;
  clear(): void;
};

/* newest prompt decides; steers and cancels do not */
function findActiveRunId(blocks: BlockIndex, runs: ReadonlyMap<string, string>): string | null {
  const block = blocks.newestPrompt();

  if (!block) {
    return null;
  }

  const isActive = block.status === "running" || block.status === "dispatching";

  return isActive && block.command_id ? (runs.get(block.command_id) ?? null) : null;
}

export function createRunTracker(): RunTracker {
  const runs = new Map<string, string>();
  const clock = createRunClock();
  let seeded: string | null = null;
  let skip: QueueSkipReason | null = null;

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
    trackPage(page) {
      trackBlocks(page.blocks);
      skip = page.queue_skip ?? null;

      if (page.active_run) {
        clock.seed(page.active_run);
        seeded = page.active_run.run_id;
      }
    },
    trackEvent(event, changed) {
      if (event.type === "run.started" && event.command_id && event.run_id) {
        runs.set(event.command_id, event.run_id);
      }

      clock.track(event);
      trackBlocks(changed);
    },
    activeRunId(blocks) {
      const found = findActiveRunId(blocks, runs);

      /* prompt may sit outside the loaded page */
      const unseen = blocks.newestPrompt() === null && clock.timing(seeded ?? "")?.endedAt === null;

      return found ?? (unseen ? seeded : null);
    },
    queueSkip: () => skip,
    setQueueSkip(reason) {
      skip = reason;
    },
    clear() {
      runs.clear();
      seeded = null;
      skip = null;
    },
  };
}
