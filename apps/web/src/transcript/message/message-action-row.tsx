import { useLayoutEffect, useRef, useState, type ReactElement, type ReactNode } from "react";

import type { Block } from "../../contract/run/block-contract.ts";
import { exactTime } from "../../conversations/relative-time.ts";
import { AgentTurnMeta } from "../turn-agent/agent-turn-meta.tsx";
import { MessageCopyButton } from "./message-copy-button.tsx";
import { MessageMore } from "./message-more.tsx";
import type { TranscriptStore } from "../store/transcript-store.ts";
import { useMessageTime } from "./use-message-time.ts";
import "../../styles/message-row.css";

type UserBlock = Extract<Block, { kind: "user_text" }>;

/* row space always reserved; no layout shift */
export function MessageActionRow(props: {
  conversationId: string;
  store: TranscriptStore;
  block: UserBlock;
  /* the newest prompt: its time shows at rest */
  shown: boolean;
  /* tapped open on a phone: every action shows */
  revealed: boolean;
  /* retry and edit, ahead of copy */
  children?: ReactNode;
}): ReactElement {
  const { block } = props;
  const label = useMessageTime(block.sent_at);
  const row = useRef<HTMLDivElement>(null);
  const renders = useRef(0);
  const [menuOpen, setMenuOpen] = useState(false);

  /* bench reads it: renders per streamed token */
  useLayoutEffect(() => {
    renders.current += 1;
    row.current?.setAttribute("data-renders", String(renders.current));
  });

  return (
    <div
      ref={row}
      className="message-row"
      data-shown={props.shown || undefined}
      data-revealed={props.revealed || undefined}
      data-menu-open={menuOpen || undefined}
    >
      <AgentTurnMeta store={props.store} blockId={block.block_id} />
      {block.sent_at !== undefined && label !== null && (
        <time
          className="message-row-time"
          dateTime={block.sent_at}
          title={exactTime(block.sent_at)}
        >
          {label}
        </time>
      )}
      {props.children}
      <MessageCopyButton text={block.text} />
      <MessageMore store={props.store} block={block} onOpenChange={setMenuOpen} />
    </div>
  );
}
