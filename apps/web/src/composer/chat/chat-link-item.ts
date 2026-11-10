import type { MenuItem } from "../../ui/menu.tsx";
import { insertIntoComposer } from "../composer-insert.ts";
import { chatSnippet } from "./chat-drag.ts";

/* keyboard path for dragging a chat in */
export function chatLinkItems(id: string, title: string, openId: string | null): MenuItem[] {
  const snippet = chatSnippet(id, title, window.location.href);

  if (openId === null || openId === id || snippet === null) {
    return [];
  }

  return [
    {
      id: "mention-chat",
      label: "Mention in open chat",
      run: () => insertIntoComposer(openId, snippet),
    },
  ];
}
