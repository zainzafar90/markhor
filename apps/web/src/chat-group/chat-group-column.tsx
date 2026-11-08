import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { GroupMemberView } from "../contract/conversation/chat-group-contract.ts";
import type {
  ConversationStatus,
  ConversationSummary,
} from "../contract/conversation/conversation-contract.ts";
import { HarnessMark } from "../harness/harness-mark.tsx";
import { ChatGroupColumnFacts } from "./chat-group-column-facts.tsx";
import { ChatGroupColumnReply } from "./chat-group-column-reply.tsx";
import type { GroupRetry } from "./use-chat-group-retry.ts";
import { useMemberStore } from "./use-member-store.ts";

const STATUS_TEXT: Record<ConversationStatus, string> = {
  idle: "Done",
  queued: "Queued",
  running: "Running",
  paused: "Paused",
  needs_attention: "Needs you",
  unknown: "Unknown",
};

function StartFailed(props: { member: GroupMemberView; retry: GroupRetry }): ReactElement {
  const { retry } = props;

  return (
    <>
      <p className="chat-group-note" role="alert">
        This agent did not start: {props.member.failure ?? "no reason given"}
      </p>
      {retry.problem !== null && <p className="form-error">{retry.problem}</p>}
      {retry.retry !== null && (
        <button type="button" className="button small" disabled={retry.busy} onClick={retry.retry}>
          {retry.busy ? "Retrying…" : "Retry"}
        </button>
      )}
    </>
  );
}

function LiveColumn(props: {
  member: GroupMemberView;
  chat: ConversationSummary;
  startedAt: string;
  onOpen(): void;
  onKeep(): void;
}): ReactElement {
  const session = useAppSession();
  const store = useMemberStore(session, props.chat.conversation_id);

  return (
    <>
      <ChatGroupColumnReply store={store} onOpen={props.onOpen} />
      <footer className="chat-group-foot">
        <ChatGroupColumnFacts chat={props.chat} startedAt={props.startedAt} />
        <div className="chat-group-actions">
          <button type="button" className="button" onClick={props.onOpen}>
            Open
          </button>
          <button type="button" className="button primary" onClick={props.onKeep}>
            Keep this one
          </button>
        </div>
      </footer>
    </>
  );
}

export function ChatGroupColumn(props: {
  member: GroupMemberView;
  chat: ConversationSummary | null;
  retry: GroupRetry;
  startedAt: string;
  /* phones show one column at a time */
  position: string;
  onOpen(id: string): void;
  onKeep(id: string, label: string): void;
}): ReactElement {
  const { member, chat } = props;

  return (
    <section className="chat-group-column" aria-label={member.label}>
      <header className="chat-group-column-head">
        <HarnessMark harness={member.harness} label="" size={15} />
        <h2 className="chat-group-column-title">{member.label}</h2>
        {chat !== null && (
          <span className="chat-group-status-text">{STATUS_TEXT[chat.status]}</span>
        )}
        <span className="chat-group-page-count">{props.position}</span>
      </header>
      {chat === null ? (
        <StartFailed member={member} retry={props.retry} />
      ) : (
        <LiveColumn
          member={member}
          chat={chat}
          startedAt={props.startedAt}
          onOpen={() => props.onOpen(member.conversation_id)}
          onKeep={() => props.onKeep(member.conversation_id, member.label)}
        />
      )}
    </section>
  );
}
