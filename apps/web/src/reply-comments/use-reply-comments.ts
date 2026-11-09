import { useSyncExternalStore } from "react";

import type { ReplyComment } from "./reply-comment-format.ts";
import { createTrayStore } from "./reply-comment-store.ts";

/* per device, like the text draft */
export const replyTray = createTrayStore({
  getItem: (key) => localStorage.getItem(key),
  setItem: (key, value) => localStorage.setItem(key, value),
  removeItem: (key) => localStorage.removeItem(key),
});

window.addEventListener("storage", (event) => replyTray.changed(event.key));

/* a failed removal leaves the comment shown */
export function dropComments(conversationId: string, ids: readonly string[]): void {
  replyTray.remove(conversationId, ...ids).catch((failure: unknown) => {
    console.error("markhor: could not remove reply comments", failure);
  });
}

export function useReplyComments(conversationId: string): readonly ReplyComment[] {
  return useSyncExternalStore(
    (listener) => replyTray.subscribe(conversationId, listener),
    () => replyTray.read(conversationId),
  );
}

type Sender = () => void;

/* mounted composer per chat, for Save and send */
const senders = new Map<string, Sender>();

export function registerCommentSender(conversationId: string, send: Sender): () => void {
  senders.set(conversationId, send);

  return () => {
    if (senders.get(conversationId) === send) {
      senders.delete(conversationId);
    }
  };
}

/* false: no composer is open to send from */
export function requestCommentSend(conversationId: string): boolean {
  const send = senders.get(conversationId);

  if (!send) {
    return false;
  }

  send();
  return true;
}
