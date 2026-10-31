import type { Block, BlockPage } from "../contract/run/block-contract.ts";
import type { MockConversation, MockJournal } from "./mock-journal.ts";

function firstAtOrAfter(blocks: readonly Block[], ordinal: number): number {
  let low = 0;
  let high = blocks.length;

  while (low < high) {
    const middle = (low + high) >> 1;

    if ((blocks[middle]?.ordinal ?? 0) < ordinal) {
      low = middle + 1;
    } else {
      high = middle;
    }
  }

  return low;
}

export function readPage(
  journal: MockJournal,
  conversation: MockConversation,
  before: number | null,
  limit: number,
): BlockPage {
  const end =
    before === null ? conversation.blocks.length : firstAtOrAfter(conversation.blocks, before);
  const start = Math.max(0, end - limit);
  const blocks = conversation.blocks.slice(start, end).toReversed();
  const run = before === null ? conversation.activeRun : null;

  return {
    environment_id: journal.environmentId,
    journal_generation: journal.generation,
    seq: journal.seq,
    blocks,
    next_before: start > 0 ? (blocks.at(-1)?.ordinal ?? null) : null,
    ...(run && { active_run: { run_id: run.runId, started_at: run.startedAt } }),
  };
}
