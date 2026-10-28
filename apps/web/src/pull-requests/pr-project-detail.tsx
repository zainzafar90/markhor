import { useState, type ReactElement } from "react";

import { useConversations } from "../conversations/use-conversations.ts";
import { selectConversation } from "../conversations/use-selected-conversation.ts";
import { CommentTargetContext } from "../reply-comments/comment-target-context.ts";
import { PrDetailView } from "./pr-detail-view.tsx";
import { projectPrChats } from "./pr-project-chats.ts";

export function PrProjectDetail(props: {
  projectId: string;
  number: number;
  envLabel: string;
  online: boolean;
  onBack(): void;
}): ReactElement {
  const query = useConversations();
  const chats = projectPrChats(query.data ?? [], props.projectId);
  const [chosen, setChosen] = useState("");
  const conversationId = chats.find((chat) => chat.conversation_id === chosen)?.conversation_id;

  return (
    <section className="pr-list-detail" aria-label="Pull request detail">
      <button type="button" className="button small quiet" onClick={props.onBack}>
        ← Back to the list
      </button>
      <div className="pr-toolbar">
        <label>
          Chat for agent actions{" "}
          <select
            className="input"
            value={conversationId ?? ""}
            onChange={(event) => setChosen(event.target.value)}
          >
            <option value="">Choose a project chat</option>
            {chats.map((chat) => (
              <option key={chat.conversation_id} value={chat.conversation_id}>
                {chat.title}
              </option>
            ))}
          </select>
        </label>
        {conversationId && (
          <button
            type="button"
            className="button small"
            onClick={() => selectConversation(conversationId)}
          >
            Open chat
          </button>
        )}
      </div>
      {query.isPending && <p className="panel-muted">Reading project chats…</p>}
      {query.isError && <p role="alert">Couldn't read project chats. {query.error.message}</p>}
      {query.isSuccess && chats.length === 0 && (
        <p className="panel-muted">Create a chat in this project to hand work to an agent.</p>
      )}
      <CommentTargetContext value={conversationId ?? null}>
        <PrDetailView {...props} head={null} conversationId={conversationId ?? null} />
      </CommentTargetContext>
    </section>
  );
}
