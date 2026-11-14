import type { Block } from "../../contract/run/block-contract.ts";
import type { WaitingRun } from "./waiting-phase.ts";

type Prompt = Extract<Block, { kind: "user_text" }>;

const OUTPUT_KINDS: ReadonlySet<Block["kind"]> = new Set([
  "assistant_text",
  "reasoning",
  "tool",
  "approval",
  "question",
]);

export type TurnProgress = { hasOutput: boolean; ended: boolean };

type Reader = { order(): readonly string[]; get(blockId: string): Block | undefined };

/* newest first; stops at the prompt */
export function turnProgress(blocks: Reader, prompt: Prompt): TurnProgress {
  const order = blocks.order();

  for (let index = order.length - 1; index >= 0; index -= 1) {
    const block = blocks.get(order[index] ?? "");

    if (!block || block.ordinal <= prompt.ordinal) {
      break;
    }

    if (OUTPUT_KINDS.has(block.kind)) {
      return { hasOutput: true, ended: false };
    }

    if (block.kind === "run_status") {
      return { hasOutput: false, ended: true };
    }
  }

  return { hasOutput: false, ended: false };
}

export function runOf(activeRunId: string | null, progress: TurnProgress): WaitingRun {
  if (progress.ended) {
    return "ended";
  }

  return activeRunId === null ? "pending" : "started";
}
