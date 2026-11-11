import {
  memo,
  useMemo,
  useState,
  useSyncExternalStore,
  type CSSProperties,
  type ReactElement,
} from "react";

import { BlockRow } from "../store/block-row.tsx";
import { useActiveRunId, useBlock } from "../view/transcript-hooks.ts";
import { staggers, type HeadSlot } from "../view/transcript-rows.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";
import { SubagentViewer, SubagentViewerContext } from "../subagent/subagent-viewer.tsx";
import { StepThumbs } from "./step-thumbs.tsx";
import { summarySource } from "./tool-summary-source.ts";
import { useGroupImages } from "./use-step-images.ts";

function useSummary(store: TranscriptStore, members: readonly string[]): string {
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
  const { store, headId, slot } = props;
  const head = useBlock(store, headId);
  const activeRunId = useActiveRunId(store);
  const summary = useSummary(store, slot.members);
  const images = useGroupImages(store, slot.members);
  const live = slot.atEnd && activeRunId !== null && head?.run_id === activeRunId;

  const newest = slot.members.at(-1);
  const [viewing, setViewing] = useState<string | null>(null);

  return (
    <div className="tool-group">
      <div className={images.length === 0 ? undefined : "step-line"}>
        <button
          type="button"
          className="tool-group-head"
          aria-expanded={props.open}
          onClick={() => props.onToggle(headId)}
        >
          <span className="tool-chevron" aria-hidden="true" />
          <span className="tool-group-summary">{summary}</span>
        </button>
        {!props.open && <StepThumbs paths={images} />}
      </div>
      {live && !props.open && newest !== undefined && (
        <div className="tool-group-latest">
          <SubagentViewerContext.Provider value={setViewing}>
            <BlockRow store={store} blockId={newest} />
          </SubagentViewerContext.Provider>
        </div>
      )}
      {viewing !== null && (
        <SubagentViewer store={store} blockId={viewing} onClose={() => setViewing(null)} />
      )}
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
