import { useCallback, useState } from "react";

/* per chat, until the app closes */
const choices = new Map<string, boolean>();

export function isActivityExpanded(conversationId: string): boolean {
  return choices.get(conversationId) ?? false;
}

export function rememberActivityExpanded(conversationId: string, expanded: boolean): void {
  choices.set(conversationId, expanded);
}

export function useActivityExpanded(conversationId: string): [boolean, () => void] {
  const [expanded, setExpanded] = useState(() => isActivityExpanded(conversationId));
  const toggle = useCallback(() => {
    const next = !isActivityExpanded(conversationId);

    rememberActivityExpanded(conversationId, next);
    setExpanded(next);
  }, [conversationId]);

  return [expanded, toggle];
}
