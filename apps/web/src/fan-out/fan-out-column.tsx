import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { GroupMemberView } from "../contract/chat-group-contract.ts";
import type { ConversationStatus, ConversationSummary } from "../contract/conversation-contract.ts";
import { HarnessMark } from "../harness/harness-mark.tsx";
import { FanOutColumnFacts } from "./fan-out-column-facts.tsx";
import { FanOutColumnReply } from "./fan-out-column-reply.tsx";
import { useMemberStore } from "./use-member-store.ts";

const STATUS_TEXT: Record<ConversationStatus, string> = {
  idle: "Done",
  queued: "Queued",
  running: "Running",
  paused: "Paused",
  needs_attention: "Needs you",
};

function StartFailed(props: { member: GroupMemberView }): ReactElement {
  return (
    <p className="fan-out-note" role="alert">
      This agent did not start: {props.member.failure ?? "no reason given"}
    </p>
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
      <FanOutColumnReply store={store} onOpen={props.onOpen} />
      <footer className="fan-out-foot">
        <FanOutColumnFacts chat={props.chat} startedAt={props.startedAt} />
        <div className="fan-out-actions">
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

export function FanOutColumn(props: {
  member: GroupMemberView;
  chat: ConversationSummary | null;
  startedAt: string;
  /* "1 of 3": phones show one column at a time */
  position: string;
  onOpen(id: string): void;
  onKeep(id: string, label: string): void;
}): ReactElement {
  const { member, chat } = props;

  return (
    <section className="fan-out-column" aria-label={member.label}>
      <header className="fan-out-column-head">
        <HarnessMark harness={member.harness} label="" size={15} />
        <h2 className="fan-out-column-title">{member.label}</h2>
        {chat !== null && <span className="fan-out-status-text">{STATUS_TEXT[chat.status]}</span>}
        <span className="fan-out-page-count">{props.position}</span>
      </header>
      {chat === null ? (
        <StartFailed member={member} />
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
