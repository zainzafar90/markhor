import { openChatId } from "../conversations/use-selected-conversation.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { watchReading } from "./voice-read-guards.ts";
import { createReader } from "./voice-reader.ts";
import type { ReadOwner } from "./voice-reader-types.ts";
import { settledDocument } from "./voice-reply-docs.ts";
import { replyBlocks } from "./voice-reply-source.ts";
import { speakableBlock, speakableReply, type Segment } from "./voice-speakable.ts";
import { highlightReading } from "./voice-reading-highlight.ts";
import { currentSpeed } from "./voice-speed-store.ts";
import { pickSynthesizer } from "./voice-synth-source.ts";

/* one reader per device: one reading at a time */
export const reader = createReader({ synth: pickSynthesizer, rate: currentSpeed });

let unwatch: (() => void) | null = null;
let latest = 0;

reader.subscribe(() => {
  const state = reader.state();

  highlightReading(state);

  if (state.kind !== "reading") {
    unwatch?.();
    unwatch = null;
  }
});

function watch(store: TranscriptStore, owner: ReadOwner): void {
  unwatch?.();
  unwatch = watchReading({
    owner,
    blocks: store.blocks,
    target: window,
    chatOnScreen: openChatId,
    stop: () => reader.stop(),
  });
}

/* the speakable pieces of one finished run's reply */
export async function replySegments(store: TranscriptStore, runId: string): Promise<Segment[]> {
  const blocks = replyBlocks(store.blocks, runId);
  const parts = await Promise.all(
    blocks.map(async (block) =>
      speakableBlock(await settledDocument(`voice:${block.block_id}`, block.text), block.block_id),
    ),
  );

  return speakableReply(parts);
}

/* reads one finished run's reply; a newer click wins over a slow one */
export async function readReply(store: TranscriptStore, runId: string): Promise<void> {
  const owner: ReadOwner = { conversationId: store.conversationId, runId };
  const mine = (latest += 1);

  try {
    const segments = await replySegments(store, runId);

    if (mine !== latest) {
      return;
    }

    watch(store, owner);
    reader.start(owner, segments);
  } catch (error) {
    if (mine === latest) {
      reader.fail(owner, error instanceof Error ? error.message : "Could not read this reply");
    }
  }
}
