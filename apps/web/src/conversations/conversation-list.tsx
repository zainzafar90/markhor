import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { awaitsUser } from "../approvals/approval-attention.ts";
import type { ConversationStatus, ConversationSummary } from "../contract/conversation-contract.ts";
import type { Harness } from "../contract/harness-contract.ts";
import { HarnessBadge } from "../harness/harness-badge.tsx";
import { AttentionChip } from "./attention-chip.tsx";
import { ConversationRow } from "./conversation-row.tsx";
import type { CreationState } from "./use-conversation-creator.ts";
import { useConversationRename } from "./use-conversation-rename.ts";
import { useConversations } from "./use-conversations.ts";

const STATUS_LABEL: Record<ConversationStatus | "creating" | "failed", string> = {
  idle: "Idle",
  queued: "Queued",
  running: "Running",
  paused: "Queue paused",
  needs_attention: "Needs attention",
  creating: "Creating",
  failed: "Not created",
};

type Row = {
  id: string;
  title: string;
  status: keyof typeof STATUS_LABEL;
  harness: Harness | null;
  awaitsUser: boolean;
  known: boolean;
};

export function sidebarRows(
  list: readonly ConversationSummary[],
  creations: ReadonlyMap<string, CreationState>,
): Row[] {
  const known = new Set(list.map((item) => item.conversation_id));
  const pending = [...creations]
    .filter(([id]) => !known.has(id))
    .map(([id, state]): Row => ({
      id,
      title: "New chat",
      status: state.kind,
      harness: state.harness,
      awaitsUser: false,
      known: false,
    }));

  return [
    ...pending,
    ...list.map((item): Row => ({
      id: item.conversation_id,
      title: item.title,
      status: item.status,
      harness: item.harness,
      awaitsUser: awaitsUser(item),
      known: true,
    })),
  ];
}

export type ConversationListProps = {
  selected: string | null;
  creations: ReadonlyMap<string, CreationState>;
  onSelect(id: string): void;
};

export function ConversationList(props: ConversationListProps): ReactElement {
  const { preloader, sync } = useAppSession();
  const conversations = useConversations();
  const rename = useConversationRename();
  const rows = sidebarRows(conversations.data ?? [], props.creations);

  /* a chat still being created has no blocks yet */
  function preload(row: Row): void {
    if (row.status !== "creating" && row.status !== "failed") {
      preloader.hover(row.id);
    }
  }

  return (
    <>
      {conversations.isPending && <p className="sidebar-note">Loading conversations…</p>}
      {conversations.isError && (
        <div className="sidebar-note" role="alert">
          <p>Conversations failed to load: {conversations.error.message}</p>
          <button
            type="button"
            className="button small"
            onClick={() => void conversations.refetch()}
          >
            Try again
          </button>
        </div>
      )}
      {conversations.isSuccess && rows.length === 0 && (
        <p className="sidebar-note">No conversations yet.</p>
      )}
      <ul className="conversation-list">
        {rows.map((row) => (
          <li key={row.id} className="conversation-item">
            <ConversationRow
              id={row.id}
              title={row.title}
              current={row.id === props.selected}
              onRename={row.known ? (title) => rename(row.id, title) : null}
              onSelect={() => props.onSelect(row.id)}
              onPreload={() => preload(row)}
              onLeave={() => preloader.leave(row.id)}
            >
              <span className={`status-dot dot-${row.status}`} aria-hidden="true" />
              <span className="conversation-title">{row.title}</span>
              {row.awaitsUser && <AttentionChip store={sync.peek(row.id)} />}
              <HarnessBadge harness={row.harness} />
              {!row.awaitsUser && (
                <span className="visually-hidden">, {STATUS_LABEL[row.status]}</span>
              )}
            </ConversationRow>
          </li>
        ))}
      </ul>
    </>
  );
}
