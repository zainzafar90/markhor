import type { ReactElement } from "react";

import { BotIcon } from "../../art/kind-icons.tsx";
import { useConversations } from "../../conversations/use-conversations.ts";
import { HarnessMark } from "../../harness/harness-mark.tsx";

const SIZE = 16;

/* parent chat's harness; bot icon if unknown */
export function SubagentMark(props: { conversationId: string | undefined }): ReactElement {
  const chats = useConversations().data;
  const chat = chats?.find((item) => item.conversation_id === props.conversationId);

  if (chat?.harness == null) {
    return <BotIcon size={SIZE} />;
  }

  return <HarnessMark harness={chat.harness} acpAgent={chat.acp_agent} label="" size={SIZE} />;
}
