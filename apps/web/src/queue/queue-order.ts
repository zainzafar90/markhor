import { useMemo, useSyncExternalStore } from "react";

import type { BlockIndex } from "../transcript/store/transcript-blocks.ts";

/* a string snapshot: stable between unrelated renders */
export function queuedKey(blocks: Pick<BlockIndex, "order" | "get">): string {
  return blocks
    .order()
    .flatMap((blockId) => {
      const block = blocks.get(blockId);

      return block?.kind === "user_text" && block.status === "queued" && block.command_id
        ? [block.command_id]
        : [];
    })
    .join(" ");
}

export function useQueueOrder(blocks: BlockIndex): readonly string[] {
  const key = useSyncExternalStore(blocks.subscribeOrder, () => queuedKey(blocks));

  return useMemo(() => (key === "" ? [] : key.split(" ")), [key]);
}

/* null target: to the back of the queue */
export function moveTarget(
  order: readonly string[],
  commandId: string,
  step: -1 | 1,
): { before: string | null } | null {
  const index = order.indexOf(commandId);
  const next = index + step;

  if (index < 0 || next < 0 || next >= order.length) {
    return null;
  }

  return { before: step === -1 ? (order[next] ?? null) : (order[next + 1] ?? null) };
}
