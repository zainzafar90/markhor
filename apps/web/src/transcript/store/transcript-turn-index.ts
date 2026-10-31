import type { Block } from "../../contract/run/block-contract.ts";
import { isTurnPrompt } from "../../steer/steer-status.ts";

type Prompt = Extract<Block, { kind: "user_text" }>;

export function createTurnIndex(): {
  remember(block: Block): void;
  newest(): Prompt | null;
  clear(): void;
} {
  const prompts = new Map<string, Prompt>();
  let newest: Prompt | null | undefined;

  return {
    remember(block) {
      if (isTurnPrompt(block) && block.rewound === undefined) {
        prompts.set(block.block_id, block);
        newest = undefined;
      } else if (prompts.delete(block.block_id)) {
        newest = undefined;
      }
    },
    newest() {
      if (newest !== undefined) {
        return newest;
      }

      newest = null;

      for (const prompt of prompts.values()) {
        if (newest === null || prompt.ordinal > newest.ordinal) {
          newest = prompt;
        }
      }

      return newest;
    },
    clear() {
      prompts.clear();
      newest = null;
    },
  };
}
