import type { ReactElement } from "react";

import { lazyPane } from "../ui/lazy-pane.tsx";
import { useChatGroupContext } from "./chat-group-context.tsx";
import { ChatGroupStatus } from "./chat-group-status.tsx";

const ChatGroupEditor = lazyPane(
  () => import("./chat-group-editor.tsx"),
  (module) => module.ChatGroupEditor,
);

export function ChatGroupStrip(): ReactElement | null {
  const chatGroup = useChatGroupContext();

  if (chatGroup === null) {
    return null;
  }

  return (
    <>
      {chatGroup.on && <ChatGroupEditor chatGroup={chatGroup} />}
      <ChatGroupStatus send={chatGroup.send} />
    </>
  );
}
