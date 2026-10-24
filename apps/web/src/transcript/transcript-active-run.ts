import type { BlockIndex } from "./transcript-blocks.ts";

/* newest user block that is not just queued decides */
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
