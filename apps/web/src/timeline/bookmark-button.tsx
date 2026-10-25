import type { ReactElement } from "react";

import { Icon } from "../art/icon.tsx";
import { useBookmarkToggle } from "./use-bookmark-toggle.ts";

function BookmarkIcon(props: { filled: boolean }): ReactElement {
  return (
    <Icon size={14}>
      <path
        d="M7 4h10a1 1 0 0 1 1 1v15l-6-4-6 4V5a1 1 0 0 1 1-1z"
        fill={props.filled ? "currentColor" : "none"}
      />
    </Icon>
  );
}

/* marks this prompt on the timeline strip, on every device */
export function BookmarkButton(props: {
  conversationId: string;
  blockId: string;
  bookmarked: boolean;
}): ReactElement {
  const { action, blocked, note, toggle } = useBookmarkToggle(
    props.conversationId,
    props.blockId,
    props.bookmarked,
  );
  const label = props.bookmarked ? "Remove bookmark" : "Bookmark";

  return (
    <>
      <button
        type="button"
        className="message-row-button"
        aria-label={label}
        aria-pressed={props.bookmarked}
        aria-busy={action.kind === "working" || undefined}
        aria-disabled={blocked !== null || undefined}
        title={blocked ?? label}
        data-bookmarked={props.bookmarked || undefined}
        onClick={action.kind === "working" ? undefined : toggle}
      >
        <BookmarkIcon filled={props.bookmarked} />
      </button>
      {note !== null && <span className="message-row-note">{note}</span>}
      {action.kind === "failed" && (
        <span className="message-error" role="alert">
          {action.message}
        </span>
      )}
    </>
  );
}
