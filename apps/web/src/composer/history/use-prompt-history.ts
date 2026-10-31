import { useRef, useState, useSyncExternalStore } from "react";

import type { TranscriptStore } from "../../transcript/store/transcript-store.ts";
import type { ComposerText } from "../use-composer-text.ts";
import { caretEdges } from "./caret-line.ts";
import { recallStep, stillRecalled, type HistoryCursor } from "./prompt-history.ts";
import { earlierPrompt, loadedPrompts } from "./prompt-history-load.ts";

export type PromptHistory = {
  /* a recalled prompt is on screen, unedited */
  recalling: boolean;
  hasPrompts: boolean;
  canRecall(direction: "back" | "forward", box: HTMLTextAreaElement | null): boolean;
  step(direction: "back" | "forward", apply: (text: string) => void): void;
};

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
export function usePromptHistory(store: TranscriptStore, draft: ComposerText): PromptHistory {
  const text = draft.text;
  const [cursor, setCursor] = useState<HistoryCursor | null>(null);
  const loading = useRef(false);
  const live = stillRecalled(cursor, text);

  /* an edit ends history mode for good, even if the text returns */
  if (cursor !== live) {
    setCursor(live);
  }

  const hasLoaded = useSyncExternalStore(store.blocks.subscribeOrder, () => hasUserBlock(store));
  const phase = useSyncExternalStore(store.subscribePhase, store.phase);
  const hasPrompts = hasLoaded || (phase.kind === "ready" && phase.hasOlder);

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

  async function step(direction: "back" | "forward", apply: (text: string) => void): Promise<void> {
    if (loading.current) {
      return;
    }

    const revision = draft.revision();
    let next = recallStep(
      loadedPrompts(store),
      live,
      direction,
      store.blocks.newestAwaiting() !== null,
    );

    if (next.kind === "stay" && direction === "back") {
      loading.current = true;
      next = await earlierPrompt(store, live, () => draft.revision() !== revision);
      loading.current = false;
    }

    switch (next.kind) {
      case "show": {
        setCursor(next.cursor);
        apply(next.cursor.shown);
        return;
      }
      case "clear": {
        setCursor(null);
        apply("");
        return;
      }
      case "stay": {
        return;
      }
    }
  }

  return {
    recalling: live !== null,
    hasPrompts,
    canRecall,
    step: (direction, apply) => void step(direction, apply),
  };
}
