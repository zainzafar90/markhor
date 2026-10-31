import type { ReactElement } from "react";

import type { Block } from "../contract/run/block-contract.ts";
import { selectConversation } from "../conversations/use-selected-conversation.ts";
import "../styles/rewind.css";

type Seam = Extract<Block, { kind: "fork_seam" }>;

/* copied history is read-only; source keeps original */
export function ForkSeam(props: { block: Seam }): ReactElement {
  const { block } = props;

  return (
    <p className="fork-seam" role="note">
      <span>Forked from</span>
      <button
        type="button"
        className="link-button"
        onClick={() => selectConversation(block.source_conversation_id)}
      >
        {block.source_title}
      </button>
    </p>
  );
}
