import {
  memo,
  useMemo,
  useState,
  useSyncExternalStore,
  type CSSProperties,
  type ReactElement,
} from "react";

import { AgentMark } from "../../art/agent-mark.tsx";
import { BlockRow } from "../store/block-row.tsx";
import { useActiveRunId, useBlock } from "../view/transcript-hooks.ts";
import { staggers, type HeadSlot } from "../view/transcript-rows.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";
import { StepKindIcon } from "../step/step-icon.tsx";
import { StepRow } from "../step/step-row.tsx";
import type { StepSummary } from "../step/step-summary.ts";
import { StepThumbs } from "../step-image/step-thumbs.tsx";
import { summarySource } from "./tool-summary-source.ts";
import { useGroupImages } from "../step-image/use-step-images.ts";

function useSummary(store: TranscriptStore, members: readonly string[]): StepSummary {
  const source = useMemo(() => summarySource(store.blocks, members), [store, members]);

  return useSyncExternalStore(source.subscribe, source.snapshot);
}

function rowStyle(index: number): CSSProperties & { "--row": number } {
  return { "--row": index };
}

export const ToolGroup = memo(function ToolGroup(props: {
  store: TranscriptStore;
  headId: string;
  slot: HeadSlot;
  open: boolean;
  onToggle(headId: string): void;
}): ReactElement {
  const { store, headId, slot, open } = props;
  const head = useBlock(store, headId);
  const activeRunId = useActiveRunId(store);
  const summary = useSummary(store, slot.members);
  const images = useGroupImages(store, slot.members);
  const working = slot.atEnd && activeRunId !== null && head?.run_id === activeRunId;
  const showCurrent = working && !open && summary.current !== "";

  return (
    <div className="tool-group">
      <div className="step-line" data-thumbs={images.length === 0 ? undefined : ""}>
        <StepRow
          icon={working ? <AgentMark state="working" /> : <StepKindIcon icon={summary.icon} />}
          open={open}
          onToggle={() => props.onToggle(headId)}
          failed={summary.failed}
          live={showCurrent}
        >
          <span className="step-count">{summary.text}</span>
          {showCurrent && <span className="step-current">{summary.current}</span>}
        </StepRow>
        {!open && <StepThumbs images={images} />}
      </div>
    </div>
  );
});

export const ToolGroupMember = memo(function ToolGroupMember(props: {
  store: TranscriptStore;
  blockId: string;
  index: number;
  openedAt: number;
}): ReactElement {
  const { index, openedAt } = props;
  /* decided at mount; late rows never animate */
  const [entering] = useState(() => staggers(index, openedAt, performance.now()));

  return (
    <div
      className="tool-group-row"
      data-entering={entering || undefined}
      style={entering ? rowStyle(index) : undefined}
    >
      <BlockRow store={props.store} blockId={props.blockId} />
    </div>
  );
});
