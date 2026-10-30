/* worker-only: importing app modules would split the bundle */

import { readChatId } from "./push-notice-read.ts";

export const OPEN_CHAT_MESSAGE = "markhor.open-chat";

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

export const ACK_MS = 1_500;

export type OpenTarget = {
  focus(): Promise<unknown>;
  postMessage(message: unknown, transfer: Transferable[]): void;
  navigate(url: string): Promise<unknown>;
};

/* true once the page answers on the port */
function heardBack(target: OpenTarget, conversationId: string, ms: number): Promise<boolean> {
  const channel = new MessageChannel();

  return new Promise<boolean>((resolve) => {
    const timer = setTimeout(() => resolve(false), ms);

    channel.port1.addEventListener("message", () => {
      clearTimeout(timer);
      resolve(true);
    });
    /* addEventListener ports stay paused until started */
    channel.port1.start();

    target.postMessage({ type: OPEN_CHAT_MESSAGE, conversationId }, [channel.port2]);
  }).finally(() => channel.port1.close());
}

/* a page that never answers is sent to the chat's URL */
export async function openInWindow(
  target: OpenTarget,
  conversationId: string | null,
  ms: number = ACK_MS,
): Promise<void> {
  const focused = await target.focus().then(
    () => true,
    () => false,
  );

  if (conversationId === null) {
    return;
  }

  if (focused && (await heardBack(target, conversationId, ms))) {
    return;
  }

  await target.navigate(chatPath(conversationId));
}
