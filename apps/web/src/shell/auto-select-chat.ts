import { useEffect } from "react";

import { autoSelectConversation } from "../conversations/use-selected-conversation.ts";
import type { MainView } from "./use-main-view.ts";

/* selecting a chat clears the URL's view */
export function autoSelectTarget(
  view: MainView,
  selected: string | null,
  firstChat: string | undefined,
): string | null {
  return view.kind === "chat" && selected === null ? (firstChat ?? null) : null;
}

export function useAutoSelectChat(
  view: MainView,
  selected: string | null,
  firstChat: string | undefined,
): void {
  const target = autoSelectTarget(view, selected, firstChat);

  useEffect(() => {
    if (target !== null) {
      autoSelectConversation(target);
    }
  }, [target]);
}
