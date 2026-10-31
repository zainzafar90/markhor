import type { Block } from "../../contract/run/block-contract.ts";
import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import { questionBlockId } from "../../contract/run/question-contract.ts";
import type { BlockIndex } from "../store/transcript-blocks.ts";

type FoldLookup = Pick<BlockIndex, "get" | "nextOrdinal">;

export function foldQuestionAsked(
  event: Extract<MarkhorEvent, { type: "run.question_asked" }>,
  lookup: FoldLookup,
): Block[] {
  const blockId = questionBlockId(event.data.question_id);

  if (lookup.get(blockId)) {
    return [];
  }

  const block: Block = {
    block_id: blockId,
    ordinal: lookup.nextOrdinal(),
    command_id: event.command_id,
    run_id: event.run_id,
    kind: "question",
    ...event.data,
    status: "pending",
    answers: [],
  };

  return [block];
}

export function foldQuestionAnswered(
  event: Extract<MarkhorEvent, { type: "run.question_answered" }>,
  lookup: FoldLookup,
): Block[] {
  const block = lookup.get(questionBlockId(event.data.question_id));

  if (block?.kind !== "question" || block.status === event.data.status) {
    return [];
  }

  return [{ ...block, status: event.data.status, answers: event.data.answers }];
}
