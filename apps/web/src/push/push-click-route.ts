/* worker-only: importing app modules would split the bundle */

import { readChatId } from "./push-notice-read.ts";

export const OPEN_CHAT_MESSAGE = "zenro.open-chat";

export type WindowLike = { focused: boolean; visibilityState: string };

/* the app reads ?c= on load */
export function chatPath(conversationId: unknown): string {
  const id = readChatId(conversationId);

  return id === null ? "/" : `/?c=${id}`;
}

/* reuse an open window before opening one */
export function pickWindow<T extends WindowLike>(windows: readonly T[]): T | null {
  return (
    windows.find((window) => window.focused) ??
    windows.find((window) => window.visibilityState === "visible") ??
    windows[0] ??
    null
  );
}

/* data stored on the shown notification */
export function clickedChat(data: unknown): string | null {
  if (typeof data !== "object" || data === null || !("conversationId" in data)) {
    return null;
  }

  return readChatId(data.conversationId);
}
