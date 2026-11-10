import { use, useRef, useState, type HTMLAttributes, type ReactElement } from "react";

import { uuidV7 } from "../api/uuid-v7.ts";
import { ReplyCommentBox } from "../markdown/reply-comment/reply-comment-box.tsx";
import { CommentTargetContext } from "../reply-comments/comment-target-context.ts";
import { capQuote } from "../reply-comments/reply-comment-format.ts";
import { rangeComment } from "../reply-comments/reply-comment-range.ts";
import { requestCommentSend, replyTray } from "../reply-comments/use-reply-comments.ts";
import { LineExtensionContext } from "./diff-line-extension.ts";
import type { PatchLine } from "./diff-patch.ts";
import "../styles/diff-comment.css";

type Picked = { anchor: number; head: number };

type LineComment = {
  enabled: boolean;
  covers(index: number): boolean;
  /* first tap starts, next extends, same line closes */
  pick(index: number): void;
  /* the box, after the last picked row */
  box(index: number): ReactElement | null;
  marked?: (index: number) => boolean;
  rowProps?: (index: number) => HTMLAttributes<HTMLDivElement>;
};

export function useLineComment(path: string, lines: readonly PatchLine[]): LineComment {
  const conversationId = use(CommentTargetContext);
  const extension = use(LineExtensionContext);
  const [picked, setPicked] = useState<Picked | null>(null);
  const [error, setError] = useState<string | null>(null);
  /* survives layout remounts of the box */
  const draft = useRef("");
  const last = picked === null ? -1 : Math.max(picked.anchor, picked.head);
  const first = picked === null ? -1 : Math.min(picked.anchor, picked.head);

  function close(): void {
    draft.current = "";
    setPicked(null);
    setError(null);
  }

  async function save(comment: string, send: boolean): Promise<void> {
    const range = picked && rangeComment(lines, picked.anchor, picked.head);

    if (conversationId === null || !range) {
      return;
    }

    const result = await replyTray.add(conversationId, {
      id: uuidV7(),
      quote: capQuote(range.quote),
      comment: comment.trim(),
      source: { path, from: range.from, to: range.to },
    });

    if (result.kind !== "added") {
      setError(result.message);
      return;
    }

    close();

    if (send) {
      window.setTimeout(() => requestCommentSend(conversationId), 0);
    }
  }

  function pick(index: number): void {
    setError(null);
    setPicked((prev) => {
      if (prev === null) {
        draft.current = "";
        return { anchor: index, head: index };
      }

      return prev.anchor === index && prev.head === index ? null : { ...prev, head: index };
    });
  }

  return {
    enabled: extension !== null || conversationId !== null,
    covers: (index) => index >= first && index <= last,
    pick,
    box(index) {
      const range =
        picked && index === last ? rangeComment(lines, picked.anchor, picked.head) : null;

      if (!picked || !range) {
        return null;
      }

      return (
        <div className="diff-comment-slot" role="row">
          {extension ? (
            extension.renderBox({
              path,
              lines,
              ...picked,
              quote: range.quote,
              draft: draft.current,
              onDraft: (text) => {
                draft.current = text;
              },
              close,
            })
          ) : (
            <ReplyCommentBox
              quote={range.quote}
              error={error}
              draft={draft.current}
              onDraft={(text) => {
                draft.current = text;
              }}
              onSave={save}
              onCancel={close}
            />
          )}
        </div>
      );
    },
    marked: extension ? (index) => extension.marked(path, lines[index]) : undefined,
    rowProps: extension
      ? (index) =>
          extension.hold(
            () => pick(index),
            () => {
              setError(null);
              setPicked({ anchor: index, head: index });
            },
          )
      : undefined,
  };
}
