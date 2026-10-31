import { createElement, type ReactElement } from "react";

import type { Block } from "../../contract/run/block-contract.ts";

export function NoticeRow(props: { block: Extract<Block, { kind: "notice" }> }): ReactElement {
  const folderChanged = props.block.block_id.startsWith("folder:");

  return createElement(
    "p",
    {
      className: folderChanged ? "folder-divider" : "run-notice",
      role: folderChanged ? "note" : "status",
    },
    props.block.text,
  );
}
