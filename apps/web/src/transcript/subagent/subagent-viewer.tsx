import { createContext, type ReactElement } from "react";

import type { TranscriptStore } from "../store/transcript-store.ts";
import { useBlock } from "../view/transcript-hooks.ts";
import { SubagentDialog } from "./subagent-dialog.tsx";
import { subagentOfBlock } from "./subagent-of-block.ts";

/* host outlives transient tool rows */
export const SubagentViewerContext = createContext<((blockId: string) => void) | null>(null);

export function SubagentViewer(props: {
  store: TranscriptStore;
  blockId: string;
  onClose(): void;
}): ReactElement | null {
  const block = useBlock(props.store, props.blockId);
  const facts = subagentOfBlock(block);

  return facts === undefined ? null : (
    <SubagentDialog
      facts={facts}
      runId={block?.run_id ?? null}
      conversationId={props.store.conversationId}
      onClose={props.onClose}
    />
  );
}
