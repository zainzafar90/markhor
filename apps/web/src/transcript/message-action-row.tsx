import { useLayoutEffect, useRef, type ReactElement, type ReactNode } from "react";

import type { Block } from "../contract/block-contract.ts";
import { exactTime } from "../conversations/relative-time.ts";
import { RewindForkButtons } from "../rewind/rewind-buttons.tsx";
import { ShareFromHereButton } from "../share/share-from-here-button.tsx";
import { BookmarkButton } from "../timeline/bookmark-button.tsx";
import { MessageCopyButton } from "./message-copy-button.tsx";
import type { TranscriptStore } from "./transcript-store.ts";
import { useMessageTime } from "./use-message-time.ts";
import "../styles/message-row.css";

type UserBlock = Extract<Block, { kind: "user_text" }>;

/* the quiet row under a sent message; its space is always reserved */
export function MessageActionRow(props: {
  conversationId: string;
  store: TranscriptStore;
  block: UserBlock;
  /* the newest prompt, or tapped open on a phone */
  shown: boolean;
  /* retry and edit, ahead of copy */
  children?: ReactNode;
}): ReactElement {
  const { block } = props;
  const label = useMessageTime(block.sent_at);
  const row = useRef<HTMLDivElement>(null);
  const renders = useRef(0);

  /* S21 reads it: renders per streamed token */
  useLayoutEffect(() => {
    renders.current += 1;
    row.current?.setAttribute("data-renders", String(renders.current));
  });

  return (
    <div ref={row} className="message-row" data-shown={props.shown || undefined}>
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
      <BookmarkButton
        conversationId={props.conversationId}
        blockId={block.block_id}
        bookmarked={block.bookmarked === true}
      />
      <RewindForkButtons store={props.store} block={block} />
      <ShareFromHereButton ordinal={block.ordinal} />
    </div>
  );
}
