import type { ReactElement } from "react";

import { useActiveRunId } from "../view/transcript-hooks.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";
import type { ToolBlockData } from "./tool-detail-output.tsx";
import { ToolBlock } from "./tool-block.tsx";
import { useBackgroundTag } from "./use-background-tag.ts";

/* only the active run's pending call shimmers */
export function LiveToolBlock(props: {
  store: TranscriptStore;
  block: ToolBlockData;
}): ReactElement {
  const active = useActiveRunId(props.store);
  const live = props.block.run_id !== null && props.block.run_id === active;

  const tag = useBackgroundTag(props.store, props.block, live);

  return (
    <ToolBlock
      block={props.block}
      live={live}
      tag={tag}
      conversationId={props.store.conversationId}
    />
  );
}
