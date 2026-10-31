import { useMemo, type ReactElement } from "react";

import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { findQuotedReply, type ReplyRef } from "./reply-comment-find.ts";
import type { ReplyComment } from "./reply-comment-format.ts";
import { parseComments } from "./reply-comment-parse.ts";
import "../styles/reply-comments.css";

function repliesBefore(store: TranscriptStore, blockId: string): ReplyRef[] {
  const order = store.blocks.order();
  const end = order.indexOf(blockId);
  const found: ReplyRef[] = [];

  for (const id of order.slice(0, end < 0 ? 0 : end)) {
    const block = store.blocks.get(id);

    if (block?.kind === "assistant_text") {
      found.push({ blockId: id, ordinal: block.ordinal, text: block.text });
    }
  }

  return found;
}

function opening(quote: string): string {
  return quote.split("\n").find((line) => line.trim() !== "") ?? "";
}

function CommentItem(props: {
  item: ReplyComment;
  target: { blockId: string; ordinal: number } | null;
  onJump(target: { blockId: string; ordinal: number }): void;
}): ReactElement {
  const { item, target } = props;
  const label = item.source ? `${item.source.path}:${item.source.from} ` : "";
  const quote = `${label}${opening(item.quote)}`;

  return (
    <li className="reply-sent-item">
      {target ? (
        <button
          type="button"
          className="reply-sent-quote"
          title="Jump to the reply"
          onClick={() => props.onJump(target)}
        >
          {quote}
        </button>
      ) : (
        <span className="reply-sent-quote" title={item.quote}>
          {quote}
        </span>
      )}
      {item.comment !== "" && <span className="reply-sent-note">{item.comment}</span>}
    </li>
  );
}

/* a sent message with our fixed block shows as a list; else plain text */
export function UserBubbleText(props: {
  store: TranscriptStore;
  blockId: string;
  text: string;
}): ReactElement {
  const { store, blockId, text } = props;
  const parsed = useMemo(() => parseComments(text), [text]);
  const targets = useMemo(() => {
    if (!parsed) {
      return [];
    }

    const replies = repliesBefore(store, blockId);

    return parsed.items.map((item) => (item.source ? null : findQuotedReply(replies, item.quote)));
  }, [parsed, store, blockId]);

  if (!parsed) {
    return <>{text}</>;
  }

  return (
    <>
      {parsed.body}
      <ul className="reply-sent-list" aria-label="Comments on earlier replies">
        {parsed.items.map((item, index) => (
          <CommentItem
            key={item.id}
            item={item}
            target={targets[index] ?? null}
            onJump={(target) => void store.jumpTo(target)}
          />
        ))}
      </ul>
    </>
  );
}
