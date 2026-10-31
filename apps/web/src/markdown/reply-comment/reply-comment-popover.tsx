import { useEffect, useLayoutEffect, useRef, useState, type ReactElement } from "react";

import { uuidV7 } from "../../api/uuid-v7.ts";
import { requestCommentSend, replyTray } from "../../reply-comments/use-reply-comments.ts";
import type { TranscriptStore } from "../../transcript/store/transcript-store.ts";
import { ReplyCommentBox } from "./reply-comment-box.tsx";
import { placePopover } from "./reply-comment-place.ts";
import type { ReplySelection } from "./reply-comment-selection.ts";
import { useReplySelection } from "./use-reply-selection.ts";

/* the touch gap clears the selection handles */
const MOUSE = { size: { width: 168, height: 32 }, gap: 6 };
const TOUCH = { size: { width: 190, height: 44 }, gap: 28 };
const BOX_SIZE = { width: 340, height: 170 };

function isTouch(): boolean {
  return window.matchMedia("(pointer: coarse)").matches;
}

function spot(target: ReplySelection, editing: boolean): { left: number; top: number } {
  const mode = isTouch() ? TOUCH : MOUSE;
  const view = { width: window.innerWidth, height: window.innerHeight };

  return placePopover(target.box, editing ? BOX_SIZE : mode.size, view, mode.gap);
}

function Buttons(props: {
  error: string | null;
  onComment(): void;
  onQuote(): void;
}): ReactElement {
  return (
    <div className="reply-popover" role="toolbar" aria-label="Reply selection">
      <button type="button" className="reply-popover-button" onClick={props.onComment}>
        Comment
      </button>
      <button type="button" className="reply-popover-button" onClick={props.onQuote}>
        Quote
      </button>
      {props.error !== null && (
        <p role="alert" className="message-error">
          {props.error}
        </p>
      )}
    </div>
  );
}

/* Comment and Quote beside a selection in one finished reply */
export function ReplyCommentPopover(props: { store: TranscriptStore }): ReactElement | null {
  const conversationId = props.store.conversationId;
  const [editing, setEditing] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const root = useRef<HTMLDivElement>(null);
  const { target, clear } = useReplySelection(props.store, editing);

  function finish(): void {
    setEditing(false);
    setError(null);
    clear();
  }

  /* keep the quote even if the system drops the selection */
  function save(comment: string, send: boolean): void {
    if (!target) {
      return;
    }

    const result = replyTray.add(conversationId, {
      id: uuidV7(),
      quote: target.quote,
      comment: comment.trim(),
      source: null,
    });

    if (result.kind !== "added") {
      setError(result.message);
      return;
    }

    document.getSelection()?.removeAllRanges();
    finish();

    if (send) {
      window.setTimeout(() => requestCommentSend(conversationId), 0);
    }
  }

  useLayoutEffect(() => {
    if (!target) {
      return;
    }

    const at = spot(target, editing);

    root.current?.style.setProperty("--x", `${at.left}px`);
    root.current?.style.setProperty("--y", `${at.top}px`);
  }, [target, editing]);

  useEffect(() => {
    if (!editing) {
      return;
    }

    function onDown(event: PointerEvent): void {
      if (event.target instanceof Node && !root.current?.contains(event.target)) {
        finish();
      }
    }

    document.addEventListener("pointerdown", onDown, true);
    return () => document.removeEventListener("pointerdown", onDown, true);
  });

  if (!target) {
    return null;
  }

  return (
    <div
      ref={root}
      className={editing ? "reply-layer reply-layer-box" : "reply-layer"}
      onPointerDown={(event) => {
        if (!editing) {
          event.preventDefault();
        }
      }}
    >
      {editing ? (
        <ReplyCommentBox quote={target.quote} error={error} onSave={save} onCancel={finish} />
      ) : (
        <Buttons error={error} onComment={() => setEditing(true)} onQuote={() => save("", false)} />
      )}
    </div>
  );
}
