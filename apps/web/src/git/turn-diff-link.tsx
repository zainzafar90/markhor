import { createContext, useCallback, type ReactElement, type ReactNode } from "react";

import { setDiffScope } from "./diff-scope-store.ts";

/* null outside an open chat; row stays text */
export const TurnDiffLinkContext = createContext<((runId: string, file?: string) => void) | null>(
  null,
);

/* null outside an open chat */
export const DiffFileOpenContext = createContext<((file: string) => void) | null>(null);

export function TurnDiffLinkProvider(props: {
  conversationId: string;
  onOpenDiff(): void;
  children: ReactNode;
}): ReactElement {
  const { conversationId, onOpenDiff } = props;
  const open = useCallback(
    (runId: string, file?: string): void => {
      setDiffScope(conversationId, {
        kind: "turn",
        runId,
        through: { kind: "same" },
        ...(file === undefined ? {} : { file }),
      });
      onOpenDiff();
    },
    [conversationId, onOpenDiff],
  );

  const openFile = useCallback(
    (file: string): void => {
      setDiffScope(conversationId, { kind: "all", file });
      onOpenDiff();
    },
    [conversationId, onOpenDiff],
  );

  return (
    <TurnDiffLinkContext value={open}>
      <DiffFileOpenContext value={openFile}>{props.children}</DiffFileOpenContext>
    </TurnDiffLinkContext>
  );
}
