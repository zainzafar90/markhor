import type { Block } from "../contract/block-contract.ts";
import type { ZenroEvent } from "../contract/event-contract.ts";
import type { BlockIndex } from "./transcript-blocks.ts";

/* remembers which run each command started */
export function trackRuns(runs: Map<string, string>, changed: readonly Block[]): void {
  for (const block of changed) {
    if (block.command_id !== null && block.run_id !== null) {
      runs.set(block.command_id, block.run_id);
    }
  }
}

export function trackEventRuns(
  runs: Map<string, string>,
  event: ZenroEvent,
  changed: readonly Block[],
): void {
  if (event.type === "run.started" && event.command_id && event.run_id) {
    runs.set(event.command_id, event.run_id);
  }

  trackRuns(runs, changed);
}

/* newest non-queued user block decides */
export function findActiveRunId(
  blocks: BlockIndex,
  runs: ReadonlyMap<string, string>,
): string | null {
  const order = blocks.order();

  for (let index = order.length - 1; index >= 0; index -= 1) {
    const block = blocks.get(order[index] ?? "");

    if (block?.kind !== "user_text" || block.status === "queued") {
      continue;
    }

    const isActive = block.status === "running" || block.status === "dispatching";

    return isActive && block.command_id ? (runs.get(block.command_id) ?? null) : null;
  }

  return null;
}
