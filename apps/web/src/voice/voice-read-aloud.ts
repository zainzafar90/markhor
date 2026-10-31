import { openChatId } from "../conversations/use-selected-conversation.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import type { TranscriptSource } from "../transcript/store/transcript-store-types.ts";
import { watchReading } from "./voice-read-guards.ts";
import { createReader } from "./voice-reader.ts";
import type { ReadOwner } from "./voice-reader-types.ts";
import { settledDocument } from "./voice-reply-docs.ts";
import { speakableBlock, speakableReply, type Segment } from "./voice-speakable.ts";
import { highlightReading } from "./voice-reading-highlight.ts";
import { currentSpeed } from "./voice-speed-store.ts";
import { pickSynthesizer } from "./voice-synth-source.ts";
import { createReplyRequest } from "./voice-reply-request.ts";
import { completeReplyBlocks } from "./voice-reply-pages.ts";

/* one reader per device: one reading at a time */
export const reader = createReader({ synth: pickSynthesizer, rate: currentSpeed });

reader.subscribe(() => {
  highlightReading(reader.state());
});

function watch(store: TranscriptStore, owner: ReadOwner, stop: () => void): () => void {
  return watchReading({
    owner,
    blocks: store.blocks,
    target: window,
    chatOnScreen: openChatId,
    stop,
  });
}

export async function replySegments(
  store: TranscriptStore,
  runId: string,
  source: TranscriptSource,
): Promise<Segment[]> {
  const blocks = await completeReplyBlocks(source, store.conversationId, runId, store.blocks);
  const parts = await Promise.all(
    blocks.map(async (block) =>
      speakableBlock(await settledDocument(`voice:${block.block_id}`, block.text), block.block_id),
    ),
  );

  return speakableReply(parts);
}

type ReplyRequest = { store: TranscriptStore; source: TranscriptSource };

const requestReply = createReplyRequest({
  reader,
  prepare: (input: ReplyRequest, runId) => replySegments(input.store, runId, input.source),
  watch: (input: ReplyRequest, owner, stop) => watch(input.store, owner, stop),
});

/* reads finished replies; newer clicks win */
export function readReply(
  store: TranscriptStore,
  runId: string,
  source: TranscriptSource,
): Promise<void> {
  return requestReply({ store, source }, { conversationId: store.conversationId, runId });
}
