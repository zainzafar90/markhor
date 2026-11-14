import type { Block } from "../contract/run/block-contract.ts";
import { NEXT_STEP_TOOL, readNextStep, type NextStep } from "./show-tool-output.ts";

type Lookup = { get(blockId: string): Block | undefined };

export type ClosingStep = { blockId: string; step: NextStep };

function liveBlocks(order: readonly string[], lookup: Lookup): readonly Block[] {
  return order.flatMap((id) => {
    const block = lookup.get(id);

    return block === undefined || block.rewound !== undefined ? [] : [block];
  });
}

function newestRunEnd(blocks: readonly Block[]): Extract<Block, { kind: "run_status" }> | null {
  const ended = blocks.filter((block) => block.kind === "run_status");

  return ended.at(-1) ?? null;
}

/* the last next_step of the newest turn, only while it is still the last word */
export function closingStep(
  order: readonly string[],
  lookup: Lookup,
  activeRunId: string | null,
): ClosingStep | null {
  const blocks = liveBlocks(order, lookup);
  const end = newestRunEnd(blocks);

  if (activeRunId !== null || end === null || end.status !== "completed" || end.run_id === null) {
    return null;
  }

  const last = blocks.findLast(
    (block) => block.kind === "tool" && block.run_id === end.run_id && block.name === NEXT_STEP_TOOL,
  );
  const step = last?.kind === "tool" ? readNextStep(last) : null;

  if (last === undefined || step === null) {
    return null;
  }

  const sentAfter = blocks.slice(blocks.indexOf(last)).some((block) => block.kind === "user_text");

  return sentAfter ? null : { blockId: last.block_id, step };
}
