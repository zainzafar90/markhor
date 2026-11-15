import { hasCanvas } from "../layout/canvas-items.ts";
import { useCanvasItems, useChatStore } from "../layout/use-canvas-items.ts";

export function useCanvasAvailable(conversationId: string): boolean {
  const store = useChatStore(conversationId);

  return hasCanvas(useCanvasItems(store, conversationId));
}
