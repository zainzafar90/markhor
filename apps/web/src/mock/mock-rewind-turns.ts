import type { Block } from "../contract/run/block-contract.ts";
import { isTurnPrompt } from "../steer/steer-status.ts";
import type { MockConversation } from "./mock-journal.ts";

type UserBlock = Extract<Block, { kind: "user_text" }>;

export function shownTurn(chat: MockConversation, blockId: string): UserBlock | undefined {
  const block = chat.blocks.find((each) => each.block_id === blockId);

  return isTurnPrompt(block) && block.rewound === undefined && block.command_id !== null
    ? block
    : undefined;
}

export function turnsFrom(chat: MockConversation, ordinal: number): number {
  return chat.blocks.filter(
    (block) => isTurnPrompt(block) && block.ordinal >= ordinal && !block.rewound,
  ).length;
}

export function newestUserOrdinal(chat: MockConversation): number {
  return Math.max(
    0,
    ...chat.blocks
      .filter((block) => block.kind === "user_text" && block.rewound === undefined)
      .map((block) => block.ordinal),
  );
}
