import { useState } from "react";

import { describeFailure } from "../api/markhor-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import { useOfflineReason } from "../connection/use-offline-reason.ts";
import { useFlash } from "../markdown/blocks/use-flash.ts";

export type BookmarkAction =
  | { kind: "idle" }
  | { kind: "working" }
  | { kind: "failed"; message: string };

export type BookmarkToggle = {
  action: BookmarkAction;
  /* why the button is off, or null */
  blocked: string | null;
  /* said for a moment after a tap on an off button */
  note: string | null;
  toggle(): void;
};

/* the server owns the mark; the change arrives back as an event */
export function useBookmarkToggle(
  conversationId: string,
  blockId: string,
  bookmarked: boolean,
): BookmarkToggle {
  const session = useAppSession();
  const [action, setAction] = useState<BookmarkAction>({ kind: "idle" });
  const [note, say] = useFlash<string>();
  const blocked = useOfflineReason();

  async function toggle(): Promise<void> {
    if (blocked !== null) {
      say(blocked);
      return;
    }

    setAction({ kind: "working" });

    const result = await session.api.setBookmark(conversationId, {
      block_id: blockId,
      bookmarked: !bookmarked,
    });

    setAction(
      result.kind === "ok"
        ? { kind: "idle" }
        : { kind: "failed", message: describeFailure(result) },
    );
  }

  return { action, blocked, note, toggle: () => void toggle() };
}
