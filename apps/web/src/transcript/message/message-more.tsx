import { useEffect, useRef, useState, type ReactElement } from "react";

import { DotsIcon } from "../../art/icon.tsx";
import type { Block } from "../../contract/run/block-contract.ts";
import { useRewindFork } from "../../rewind/rewind-fork-items.tsx";
import { useShareStart } from "../../share/share-open.ts";
import { BookmarkMark } from "../../timeline/bookmark-button.tsx";
import { useBookmarkToggle } from "../../timeline/use-bookmark-toggle.ts";
import { Menu, type MenuItem } from "../../ui/menu.tsx";
import type { TranscriptStore } from "../store/transcript-store.ts";

type UserBlock = Extract<Block, { kind: "user_text" }>;

export function MessageMore(props: {
  store: TranscriptStore;
  block: UserBlock;
  onOpenChange(open: boolean): void;
}): ReactElement {
  const { store, block, onOpenChange } = props;
  const [open, setOpen] = useState(false);

  useEffect(() => onOpenChange(open), [open, onOpenChange]);

  const trigger = useRef<HTMLButtonElement>(null);
  const share = useShareStart();
  const marked = block.bookmarked === true;
  const bookmark = useBookmarkToggle(store.conversationId, block.block_id, marked);
  const rewind = useRewindFork(store, block);
  const items: MenuItem[] = [
    {
      id: "bookmark",
      label: marked ? "Remove bookmark" : "Bookmark",
      disabled: bookmark.action.kind === "working",
      run: bookmark.toggle,
    },
    ...rewind.items,
  ];

  if (share !== null) {
    items.push({ id: "share", label: "Share from here", run: () => share(block.ordinal) });
  }

  return (
    <>
      {marked && <BookmarkMark bookmark={bookmark} />}
      <button
        ref={trigger}
        type="button"
        className="message-row-button"
        aria-label="More message actions"
        aria-haspopup="menu"
        aria-expanded={open}
        title="Bookmark, rewind, fork, share"
        onClick={() => setOpen(true)}
      >
        <DotsIcon size={14} />
      </button>
      {bookmark.note !== null && <span className="message-row-note">{bookmark.note}</span>}
      {bookmark.action.kind === "failed" && (
        <span className="message-error" role="alert">
          {bookmark.action.message}
        </span>
      )}
      {rewind.extra}
      {open && (
        <Menu
          label="More message actions"
          items={items}
          anchor={trigger}
          onClose={(refocus) => {
            setOpen(false);

            if (refocus) {
              trigger.current?.focus();
            }
          }}
        />
      )}
    </>
  );
}
