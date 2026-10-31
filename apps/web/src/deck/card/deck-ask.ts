import type { Block } from "../../contract/run/block-contract.ts";
import type { ChatAsk } from "../../status/chat-ask.ts";

export type DeckAsk = ChatAsk;

function askOf(block: Block): DeckAsk | null {
  if (block.kind === "approval" && block.status === "pending") {
    return { kind: "approval", approvalId: block.approval_id, summary: block.summary };
  }

  if (block.kind === "question" && block.status === "pending") {
    return { kind: "question", summary: block.questions[0]?.question ?? "Has a question" };
  }

  return null;
}

/* the newest unanswered approval or question */
export function pendingAsk(blocks: readonly Block[]): DeckAsk | null {
  const newest = blocks
    .filter((block) => askOf(block) !== null)
    .toSorted((left, right) => right.ordinal - left.ordinal)[0];

  return newest === undefined ? null : askOf(newest);
}
