import { useState, type ReactElement } from "react";

import { BackIcon } from "../../art/icon.tsx";
import { useConversations } from "../../conversations/use-conversations.ts";
import { selectConversation } from "../../conversations/use-selected-conversation.ts";
import { CommentTargetContext } from "../../reply-comments/comment-target-context.ts";
import { SelectField } from "../../ui/select-field.tsx";
import { PrDetailView } from "../detail/pr-detail-view.tsx";
import { projectPrChats } from "./pr-project-chats.ts";
import { PrStackView } from "./stack/pr-stack-view.tsx";
import type { PrStack } from "../../contract/git/stack/pull-request-stack-contract.ts";

export function PrProjectDetail(props: {
  projectId: string;
  number: number;
  envLabel: string;
  online: boolean;
  stack: PrStack | null;
  onOpenPr(number: number): void;
  onBack(): void;
}): ReactElement {
  const query = useConversations();
  const chats = projectPrChats(query.data ?? [], props.projectId);
  const [chosen, setChosen] = useState("");
  const conversationId = chats.find((chat) => chat.conversation_id === chosen)?.conversation_id;

  return (
    <section className="pr-list-detail" aria-label="Pull request detail">
      <button type="button" className="button small quiet" onClick={props.onBack}>
        <BackIcon size={12} /> Back to the list
      </button>
      <PrStackView stack={props.stack} current={props.number} onOpen={props.onOpenPr} />
      <div className="pr-toolbar">
        <div className="pr-field">
          <span>Chat for agent actions</span>
          <SelectField
            label="Chat for agent actions"
            value={conversationId ?? ""}
            choices={[
              { value: "", label: "Choose a project chat" },
              ...chats.map((chat) => ({ value: chat.conversation_id, label: chat.title })),
            ]}
            onChange={setChosen}
          />
        </div>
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
