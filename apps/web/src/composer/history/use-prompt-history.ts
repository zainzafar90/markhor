import { useState, useSyncExternalStore } from "react";

import type { Block } from "../../contract/block-contract.ts";
import type { TranscriptStore } from "../../transcript/transcript-store.ts";
import { caretEdges } from "./caret-line.ts";
import {
  recallStep,
  sentPrompts,
  stillRecalled,
  type HistoryCursor,
} from "./prompt-history.ts";

export type PromptHistory = {
  /* a recalled prompt is on screen, unedited */
  recalling: boolean;
  hasPrompts: boolean;
  canRecall(direction: "back" | "forward", box: HTMLTextAreaElement | null): boolean;
  /* the text to show, or null to stay */
  step(direction: "back" | "forward"): string | null;
};

function* loaded(store: TranscriptStore): Generator<Block> {
  for (const id of store.blocks.order()) {
    const block = store.blocks.get(id);

    if (block) {
      yield block;
    }
  }
}

/* newest first: the last user block is near the end */
function hasUserBlock(store: TranscriptStore): boolean {
  const order = store.blocks.order();

  for (let at = order.length - 1; at >= 0; at -= 1) {
    if (store.blocks.get(order[at] ?? "")?.kind === "user_text") {
      return true;
    }
  }

  return false;
}

/* built from the chat's own sent messages, on demand */
export function usePromptHistory(store: TranscriptStore, text: string): PromptHistory {
  const [cursor, setCursor] = useState<HistoryCursor | null>(null);
  const live = stillRecalled(cursor, text);

  /* an edit ends history mode for good, even if the text returns */
  if (cursor !== live) {
    setCursor(live);
  }

  const hasPrompts = useSyncExternalStore(store.blocks.subscribeOrder, () => hasUserBlock(store));

  function canRecall(direction: "back" | "forward", box: HTMLTextAreaElement | null): boolean {
    if (store.blocks.newestAwaiting() !== null) {
      return false;
    }

    if (direction === "back" && text === "") {
      return hasPrompts;
    }

    if (live === null || box === null) {
      return false;
    }

    const edges = caretEdges(box);

    return direction === "back" ? edges.first : edges.last;
  }

  function step(direction: "back" | "forward"): string | null {
    const next = recallStep(
      sentPrompts(loaded(store)),
      live,
      direction,
      store.blocks.newestAwaiting() !== null,
    );

    switch (next.kind) {
      case "show": {
        setCursor(next.cursor);
        return next.cursor.shown;
      }
      case "clear": {
        setCursor(null);
        return "";
      }
      case "stay": {
        return null;
      }
    }
  }

  return { recalling: live !== null, hasPrompts, canRecall, step };
}
