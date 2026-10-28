import type { ChatsLoad } from "../shell/use-workspace-index.ts";

export function deckContent<T>(
  mode: string,
  load: ChatsLoad,
  state: (load: ChatsLoad) => T,
  content: () => T,
): T | null {
  if (mode === "settings") {
    return null;
  }

  if (load.kind !== "ready") {
    return state(load);
  }

  return content();
}
