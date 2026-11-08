/* worker-only: importing app modules would split the bundle */

import { readChatId, type NoticeOpens } from "./push-notice-read.ts";

export const OPEN_CHAT_MESSAGE = "markhor.open-chat";

type WindowLike = { focused: boolean; visibilityState: string };

/* the app reads ?c= on load */
export function chatPath(conversationId: unknown): string {
  const id = readChatId(conversationId);

  return id === null ? "/" : `/?c=${id}`;
}

/* the app reads view and env on load */
export function schedulePath(origin: string): string {
  return `/?${new URLSearchParams({ view: "schedule", env: origin })}`;
}

export function clickedView(data: unknown): NoticeOpens {
  const opens = typeof data === "object" && data !== null && "opens" in data ? data.opens : null;

  return opens === "schedule" ? "schedule" : "chat";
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

const ACK_MS = 1_500;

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

/* unresponsive pages are sent to the chat URL */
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

/* schedule has no chat to message: focus, then navigate */
export async function openScheduleInWindow(target: OpenTarget, path: string): Promise<void> {
  await target.focus().catch((error: unknown) => {
    console.error("markhor: could not focus the window for the schedule", error);
  });
  await target.navigate(path);
}
