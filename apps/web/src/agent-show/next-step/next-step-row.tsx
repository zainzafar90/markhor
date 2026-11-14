import type { ReactElement } from "react";

import type { Block } from "../../contract/run/block-contract.ts";
import type { TranscriptStore } from "../../transcript/store/transcript-store.ts";
import { LiveToolBlock } from "../../transcript/tool/tool-block-live.tsx";
import { readNextStep } from "../show-tool-output.ts";
import "../agent-show.css";

type ToolBlockData = Extract<Block, { kind: "tool" }>;

/* the box above the composer has the buttons */
export function NextStepRow(props: { store: TranscriptStore; block: ToolBlockData }): ReactElement {
  const step = readNextStep(props.block);

  if (step === null) {
    return <LiveToolBlock store={props.store} block={props.block} />;
  }

  return (
    <p className="next-step-row" data-find-text="">
      <span className="next-step-row-label">Suggested next step</span>
      <span className="next-step-row-text">{step.question ?? step.recap}</span>
    </p>
  );
}
