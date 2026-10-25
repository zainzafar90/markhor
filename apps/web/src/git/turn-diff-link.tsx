import { createContext, useCallback, type ReactElement, type ReactNode } from "react";

import { setDiffScope } from "./diff-scope-store.ts";

/* null outside an open chat: the turn row stays text */
export const TurnDiffLinkContext = createContext<((runId: string) => void) | null>(null);

/* a turn row opens the diff pane scoped to that turn */
export function TurnDiffLinkProvider(props: {
  conversationId: string;
  onOpenDiff(): void;
  children: ReactNode;
}): ReactElement {
  const { conversationId, onOpenDiff } = props;
  const open = useCallback(
    (runId: string): void => {
      setDiffScope(conversationId, { kind: "turn", runId, through: { kind: "same" } });
      onOpenDiff();
    },
    [conversationId, onOpenDiff],
  );

  return <TurnDiffLinkContext value={open}>{props.children}</TurnDiffLinkContext>;
}
