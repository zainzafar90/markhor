import type { ReactElement } from "react";

import { BlockRow } from "./block-row.tsx";
import { ToolGroup, ToolGroupMember } from "./tool-group.tsx";
import type { TranscriptRow } from "./transcript-rows.ts";
import type { TranscriptStore } from "./transcript-store.ts";

export function RowBody(props: {
  store: TranscriptStore;
  row: TranscriptRow;
  onToggle(headId: string): void;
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
  }
}

export function isFocused(row: TranscriptRow | undefined, focus: string | null): boolean {
  return row !== undefined && row.kind !== "group" && row.blockId === focus;
}
