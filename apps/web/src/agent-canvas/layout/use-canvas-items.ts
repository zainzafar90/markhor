import { useMemo, useState } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import { useArtifacts } from "../../agent-show/artifacts/use-artifacts.ts";
import type { TranscriptStore } from "../../transcript/store/transcript-store.ts";
import { canvasItemsOf, NO_PLACEMENTS, placeItems, type CanvasItem } from "./canvas-items.ts";

/* the chat's transcript, shared with the chat view */
export function useChatStore(conversationId: string): TranscriptStore {
  const { sync } = useAppSession();

  return useMemo(() => sync.view(conversationId), [sync, conversationId]);
}

export function useCanvasItems(store: TranscriptStore, conversationId: string): CanvasItem[] {
  const list = useArtifacts(store, { conversationId, projectId: null });
  const [memory, setMemory] = useState(NO_PLACEMENTS);
  const placed = useMemo(() => placeItems(canvasItemsOf(list.shown), memory), [list.shown, memory]);

  /* places only grow */
  if (placed.memory.size !== memory.size) {
    setMemory(placed.memory);
  }

  return placed.items;
}
