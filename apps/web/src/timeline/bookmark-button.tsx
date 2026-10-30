import type { ReactElement } from "react";

import { Icon } from "../art/icon.tsx";
import type { BookmarkToggle } from "./use-bookmark-toggle.ts";

/* the mark stays on a bookmarked prompt; a tap removes it */
export function BookmarkMark(props: { bookmark: BookmarkToggle }): ReactElement {
  const { action, blocked, toggle } = props.bookmark;

  return (
    <button
      type="button"
      className="message-row-button"
      aria-label="Remove bookmark"
      aria-pressed
      aria-busy={action.kind === "working" || undefined}
      aria-disabled={blocked !== null || undefined}
      title={blocked ?? "Remove bookmark"}
      data-bookmarked
      onClick={action.kind === "working" ? undefined : toggle}
    >
      <Icon size={14}>
        <path d="M7 4h10a1 1 0 0 1 1 1v15l-6-4-6 4V5a1 1 0 0 1 1-1z" fill="currentColor" />
      </Icon>
    </button>
  );
}
