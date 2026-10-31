import { apiValue } from "../api/api-value.ts";
import type { BlockPage } from "../contract/run/block-contract.ts";
import { createBlockIndex, type BlockIndex } from "../transcript/store/transcript-blocks.ts";
import type { TranscriptSource } from "../transcript/store/transcript-store-types.ts";
import { replyBlocks, type AssistantBlock } from "./voice-reply-source.ts";

function cachedReply(
  blocks: Pick<BlockIndex, "get" | "order">,
  runId: string,
): AssistantBlock[] | null {
  const reply = replyBlocks(blocks, runId);
  const first = reply[0];

  if (first === undefined || first.command_id === null) {
    return null;
  }

  const loaded = blocks.order().map((id) => blocks.get(id));
  const started = loaded.some(
    (block) =>
      block?.kind === "user_text" &&
      block.command_id === first.command_id &&
      block.ordinal < first.ordinal,
  );
  const ended = loaded.some(
    (block) =>
      block?.kind === "run_status" && block.run_id === runId && block.ordinal > first.ordinal,
  );

  return started && ended ? reply : null;
}

export async function completeReplyBlocks(
  source: TranscriptSource,
  conversationId: string,
  runId: string,
  cached?: Pick<BlockIndex, "get" | "order">,
): Promise<AssistantBlock[]> {
  const complete = cached === undefined ? null : cachedReply(cached, runId);

  if (complete !== null) {
    return complete;
  }

  const blocks = createBlockIndex();
  let before: number | null = null;
  let generation: number | null = null;

  for (;;) {
    const page: BlockPage = await apiValue(
      { reportUnauthorized: source.onUnauthorized },
      source.getBlocks(conversationId, before),
    );

    if (generation !== null && page.journal_generation !== generation) {
      throw new Error("The reply changed while loading. Try reading again");
    }

    generation = page.journal_generation;
    blocks.prepend(
      page.blocks.filter((block) => block.kind === "assistant_text" && block.run_id === runId),
    );

    const reply = replyBlocks(blocks, runId);
    const first = reply[0];
    const hasStart =
      first !== undefined &&
      page.blocks.some(
        (block) =>
          block.ordinal < first.ordinal &&
          ((block.kind === "user_text" &&
            block.command_id !== null &&
            block.command_id === first.command_id) ||
            (block.run_id !== null && block.run_id !== runId)),
      );

    if (hasStart || page.next_before === null) {
      return reply;
    }

    if (page.next_before === before) {
      throw new Error("The older reply could not be loaded");
    }

    before = page.next_before;
  }
}
