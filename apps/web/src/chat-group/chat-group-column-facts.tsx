import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import { turnListQuery } from "../git/use-turn-diffs.ts";
import { useNow } from "../conversations/use-now.ts";
import { ChatUsageRow } from "../usage/chat-usage-row.tsx";
import { columnDiffText } from "./chat-group-diff-text.ts";
import { isMemberActive, runningTimeText, tookTimeText } from "./chat-group-member-time.ts";

function useDiffText(conversationId: string): string {
  const session = useAppSession();
  const query = useQuery(turnListQuery(session, conversationId));

  if (query.data === undefined) {
    return query.isError ? "Changes unavailable" : "Reading changes…";
  }

  return query.data.kind === "ok" ? columnDiffText(query.data.turns) : "Changes unavailable";
}

function TimeRow(props: { text: string | null }): ReactElement | null {
  if (props.text === null) {
    return null;
  }

  return (
    <div className="detail-row">
      <dt className="label">Time</dt>
      <dd className="tabular">{props.text}</dd>
    </div>
  );
}

/* only running chats tick each second */
function RunningTime(props: { startedAt: string }): ReactElement {
  const now = useNow(1_000);

  return <TimeRow text={runningTimeText(props.startedAt, now)} />;
}

export function ChatGroupColumnFacts(props: {
  chat: ConversationSummary;
  startedAt: string;
}): ReactElement {
  const { chat } = props;
  const diff = useDiffText(chat.conversation_id);

  return (
    <dl className="chat-group-facts">
      <div className="detail-row">
        <dt className="label">Changes</dt>
        <dd>{diff}</dd>
      </div>
      <ChatUsageRow conversationId={chat.conversation_id} listed />
      {isMemberActive(chat.status) ? (
        <RunningTime startedAt={props.startedAt} />
      ) : (
        <TimeRow text={tookTimeText(props.startedAt, chat.last_activity_at)} />
      )}
    </dl>
  );
}
