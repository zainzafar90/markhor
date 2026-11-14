import { Suspense, type ReactElement } from "react";

import { NextStepRow } from "./next-step/next-step-row.tsx";
import { ShowFileCard } from "./show-file-card.tsx";
import { NEXT_STEP_TOOL, SHOW_FILE_TOOL } from "./show-tool-output.ts";
import type { Block } from "../contract/run/block-contract.ts";
import { isPlanToolName } from "../plans/plan-card-model.ts";
import { LiveToolBlock } from "../transcript/tool/tool-block-live.tsx";
import { PlanCard } from "../transcript/store/block-row-lazy.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";

export function ToolBody(props: {
  store: TranscriptStore;
  block: Extract<Block, { kind: "tool" }>;
}): ReactElement {
  const { store, block } = props;

  if (isPlanToolName(block.name)) {
    return (
      <Suspense fallback={null}>
        <PlanCard store={store} block={block} />
      </Suspense>
    );
  }

  if (block.name === SHOW_FILE_TOOL) {
    return <ShowFileCard store={store} block={block} />;
  }

  if (block.name === NEXT_STEP_TOOL) {
    return <NextStepRow store={store} block={block} />;
  }

  return <LiveToolBlock store={store} block={block} />;
}
