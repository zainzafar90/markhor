import type { ReactElement } from "react";

import { relativeTime } from "../conversations/relative-time.ts";
import { useConversations } from "../conversations/use-conversations.ts";
import { useNow } from "../conversations/use-now.ts";
import { StatusRing } from "../status/status-ring.tsx";
import { agentChildren, childStatus } from "./details-model.ts";
import { DetailsSection } from "./details-section.tsx";

/* chats this chat's agent started */
export function DetailsAgents(props: {
  conversationId: string;
  onOpen(id: string): void;
}): ReactElement | null {
  const chats = useConversations().data;
  const now = useNow();
  const children = chats === undefined ? [] : agentChildren(chats, props.conversationId);

  if (children.length === 0) {
    return null;
  }

  return (
    <DetailsSection title="Background agents">
      <ul className="details-list">
        {children.map((chat) => (
          <li key={chat.conversation_id}>
            <button
              type="button"
              className="details-row"
              onClick={() => props.onOpen(chat.conversation_id)}
            >
              <StatusRing status={childStatus(chat)} />
              <span className="details-row-text details-name">{chat.title}</span>
              <time className="details-time tabular">
                {relativeTime(chat.last_activity_at, now)}
              </time>
            </button>
          </li>
        ))}
      </ul>
    </DetailsSection>
  );
}
