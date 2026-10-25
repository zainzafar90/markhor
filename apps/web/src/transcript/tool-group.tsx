import {
  useState,
  useSyncExternalStore,
  type CSSProperties,
  type ReactElement,
  type ReactNode,
} from "react";

import { useActiveRunId, useBlock } from "./transcript-hooks.ts";
import type { TranscriptStore } from "./transcript-store.ts";
import type { GroupSlot } from "./tool-groups.ts";
import { summarizeTools } from "./tool-summary.ts";

type HeadSlot = Extract<GroupSlot, { kind: "head" }>;

/* open groups stay open when rows scroll out */
const openGroups = new Set<string>();

function useSummary(store: TranscriptStore, members: readonly string[]): string {
  return useSyncExternalStore(store.blocks.subscribeAny, () =>
    summarizeTools(members.map((id) => store.blocks.get(id))),
  );
}

function rowStyle(index: number): CSSProperties & { "--row": number } {
  return { "--row": index };
}

export function ToolGroup(props: {
  store: TranscriptStore;
  headId: string;
  slot: HeadSlot;
  renderMember(blockId: string): ReactNode;
}): ReactElement {
  const { store, headId, slot } = props;
  const head = useBlock(store, headId);
  const activeRunId = useActiveRunId(store);
  const summary = useSummary(store, slot.members);
  const [open, setOpen] = useState(() => openGroups.has(headId));
  /* rows shown at open stagger; later ones reveal quickly */
  const [staggered, setStaggered] = useState(0);
  const live = slot.atEnd && activeRunId !== null && head?.run_id === activeRunId;

  function toggle(): void {
    if (open) {
      openGroups.delete(headId);
    } else {
      openGroups.add(headId);
      setStaggered(slot.members.length);
    }

    setOpen(!open);
  }

  return (
    <div className="tool-group" data-live={live || undefined}>
      <button type="button" className="tool-group-head" aria-expanded={open} onClick={toggle}>
        <span className="tool-chevron" aria-hidden="true" />
        <span className="tool-group-summary">{summary}</span>
      </button>
      {open && (
        <div className="tool-group-rows" data-entering={staggered > 0 || undefined}>
          {slot.members.map((id, index) => (
            <div
              key={id}
              className="tool-group-row"
              style={rowStyle(index < staggered ? index : 0)}
            >
              {props.renderMember(id)}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
