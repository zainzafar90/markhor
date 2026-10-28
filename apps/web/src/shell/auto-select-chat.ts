import { useEffect } from "react";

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
  select: (id: string) => void,
): void {
  const target = autoSelectTarget(view, selected, firstChat);

  useEffect(() => {
    if (target !== null) {
      select(target);
    }
  }, [select, target]);
}
