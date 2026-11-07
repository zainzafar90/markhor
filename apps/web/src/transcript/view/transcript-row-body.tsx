import type { ReactElement } from "react";

import { RewoundRow } from "../../rewind/rewound-row.tsx";
import { BlockRow } from "../store/block-row.tsx";
import { TurnEnd, TurnFoldRow } from "../fold/turn-fold-row.tsx";
import { ToolGroup, ToolGroupMember } from "../tool/tool-group.tsx";
import { ownBlockId, type TranscriptRow } from "./transcript-rows.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";

export function RowBody(props: {
  store: TranscriptStore;
  row: TranscriptRow;
  onToggle(headId: string): void;
  onShow(spanKey: string): void;
  onToggleTurn(runId: string): void;
}): ReactElement {
  const { store, row } = props;

  switch (row.kind) {
    case "block": {
      return <BlockRow store={store} blockId={row.blockId} />;
    }
    case "group": {
      return (
        <ToolGroup
          store={store}
          headId={row.headId}
          slot={row.slot}
          open={row.open}
          onToggle={props.onToggle}
        />
      );
    }
    case "member": {
      return (
        <ToolGroupMember
          store={store}
          blockId={row.blockId}
          index={row.index}
          openedAt={row.openedAt}
        />
      );
    }
    case "rewound": {
      return <RewoundRow store={store} span={row.span} open={row.open} onToggle={props.onShow} />;
    }
    case "turn": {
      return (
        <TurnFoldRow store={store} fold={row.fold} open={row.open} onToggle={props.onToggleTurn} />
      );
    }
    case "turn_end": {
      return <TurnEnd store={store} runId={store.blocks.get(row.blockId)?.run_id ?? null} />;
    }
    case "folded": {
      return (
        <div className="rewound-block">
          <BlockRow store={store} blockId={row.blockId} />
        </div>
      );
    }
  }
}

export function isFocused(row: TranscriptRow | undefined, focus: string | null): boolean {
  return row !== undefined && focus !== null && ownBlockId(row) === focus;
}
