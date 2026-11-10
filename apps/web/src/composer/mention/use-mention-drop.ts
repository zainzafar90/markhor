import { useState, type DragEvent } from "react";

import { insertIntoComposer } from "../composer-insert.ts";
import { carriesChat, droppedChatSnippet } from "../chat/chat-drag.ts";
import { carriesMention, mentionSnippet } from "./mention-drag.ts";

type Drop = {
  onDragOver(event: DragEvent<HTMLElement>): void;
  onDragLeave(event: DragEvent<HTMLElement>): void;
  onDrop(event: DragEvent<HTMLElement>): void;
};

export function useMentionDrop(
  conversationId: string,
  files: { dragging: boolean; drop: Drop },
): { dragging: boolean; drop: Drop } {
  const [over, setOver] = useState(false);

  return {
    dragging: over || files.dragging,
    drop: {
      onDragOver(event) {
        if (carriesMention(event.dataTransfer) || carriesChat(event.dataTransfer)) {
          event.preventDefault();
          setOver(true);
          return;
        }

        files.drop.onDragOver(event);
      },
      onDragLeave(event) {
        const next = event.relatedTarget;

        if (!(next instanceof Node) || !event.currentTarget.contains(next)) {
          setOver(false);
        }

        files.drop.onDragLeave(event);
      },
      onDrop(event) {
        const snippet =
          mentionSnippet(event.dataTransfer) ??
          droppedChatSnippet(event.dataTransfer, window.location.href);

        setOver(false);

        if (snippet === null) {
          files.drop.onDrop(event);
          return;
        }

        event.preventDefault();
        insertIntoComposer(conversationId, snippet);
      },
    },
  };
}
