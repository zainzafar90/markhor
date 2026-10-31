import type { ChatsLoad } from "../../shell/use-workspace-index.ts";

export function deckContent<T>(
  load: ChatsLoad,
  state: (load: ChatsLoad) => T,
  content: () => T,
): T {
  if (load.kind !== "ready") {
    return state(load);
  }

  return content();
}
