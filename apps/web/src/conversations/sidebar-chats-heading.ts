import type { ChatsLoad } from "../shell/use-workspace-index.ts";

/* the heading also carries load and empty notes */
export function showsChatsHeading(state: {
  count: number;
  load: ChatsLoad["kind"];
  empty: boolean;
}): boolean {
  return state.count > 0 || state.load !== "ready" || state.empty;
}
