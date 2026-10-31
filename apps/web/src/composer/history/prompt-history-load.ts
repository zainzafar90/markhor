import type { Block } from "../../contract/run/block-contract.ts";
import type { TranscriptStore } from "../../transcript/store/transcript-store.ts";
import { recallStep, sentPrompts, type HistoryCursor, type HistoryStep } from "./prompt-history.ts";

type HistorySource = Pick<TranscriptStore, "blocks" | "phase" | "loadOlder">;

export function loadedPrompts(store: HistorySource): ReturnType<typeof sentPrompts> {
  function* loaded(): Generator<Block> {
    for (const id of store.blocks.order()) {
      const block = store.blocks.get(id);

      if (block) {
        yield block;
      }
    }
  }

  return sentPrompts(loaded());
}

export async function earlierPrompt(
  store: HistorySource,
  cursor: HistoryCursor | null,
  cancelled: () => boolean,
): Promise<HistoryStep> {
  while (!cancelled()) {
    const phase = store.phase();
    const count = store.blocks.order().length;

    if (
      phase.kind !== "ready" ||
      !phase.hasOlder ||
      phase.older.kind === "loading" ||
      store.blocks.newestAwaiting() !== null
    ) {
      return { kind: "stay" };
    }

    await store.loadOlder();

    if (cancelled() || store.blocks.order().length <= count) {
      return { kind: "stay" };
    }

    const next = recallStep(
      loadedPrompts(store),
      cursor,
      "back",
      store.blocks.newestAwaiting() !== null,
    );

    if (next.kind !== "stay") {
      return next;
    }
  }

  return { kind: "stay" };
}
