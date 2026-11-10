import { chatLinkId } from "../../markdown/parse/chat-link/markdown-chat-link.ts";

export const CHAT_DRAG_TYPE = "application/x-markhor-chat";

const MAX_TITLE = 200;

function cleanTitle(title: string): string {
  const flat = title
    .replace(/[\p{Cc}[\]]/gu, " ")
    .replace(/\s+/g, " ")
    .trim();

  return flat === "" ? "Chat" : flat.slice(0, MAX_TITLE).replaceAll("\\", "\\\\");
}

export function chatSnippet(id: string, title: string, page: string): string | null {
  const here = new URL(page);

  here.search = `?c=${encodeURIComponent(id)}`;
  here.hash = "";

  return chatLinkId(here.href, page) === null ? null : `[${cleanTitle(title)}](${here.href}) `;
}

export function writeChatDrag(data: DataTransfer, id: string, title: string): void {
  data.effectAllowed = "copyMove";
  data.setData(CHAT_DRAG_TYPE, JSON.stringify({ id, title }));
}

export function carriesChat(data: DataTransfer | null): boolean {
  return data !== null && [...data.types].includes(CHAT_DRAG_TYPE);
}

export function droppedChatSnippet(data: DataTransfer | null, page: string): string | null {
  try {
    const parsed: unknown = JSON.parse(data?.getData(CHAT_DRAG_TYPE) ?? "");
    const { id, title } = parsed as { id?: unknown; title?: unknown };

    return typeof id === "string" && typeof title === "string"
      ? chatSnippet(id, title, page)
      : null;
  } catch {
    return null;
  }
}
