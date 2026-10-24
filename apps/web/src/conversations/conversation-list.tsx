import { useId, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { CRACKED_GARDEN, StateArt, ZEN_GARDEN } from "../art/state-art.tsx";
import { ConversationRow } from "./conversation-row.tsx";
import { ConversationRowSignal } from "./conversation-row-signal.tsx";
import { rowSignal } from "./sidebar-row-signal.ts";
import type { SidebarRow, SidebarSections } from "./sidebar-rows.ts";
import { useConversationRename } from "./use-conversation-rename.ts";
import { useConversations } from "./use-conversations.ts";

export type ConversationListProps = {
  selected: string | null;
  sections: SidebarSections;
  settledOpen: boolean;
  now: number;
  onSettledOpen(open: boolean): void;
  onSelect(id: string): void;
};

function RowItems(props: ConversationListProps & { rows: readonly SidebarRow[] }): ReactElement {
  const { preloader } = useAppSession();
  const rename = useConversationRename();

  /* a chat still being created has no blocks yet */
  function preload(row: SidebarRow): void {
    if (row.known) {
      preloader.hover(row.id);
    }
  }

  return (
    <>
      {props.rows.map((row) => (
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
            <span className="conversation-title">{row.title}</span>
            <ConversationRowSignal signal={rowSignal(row)} now={props.now} />
          </ConversationRow>
        </li>
      ))}
    </>
  );
}

function SettledFold(props: ConversationListProps): ReactElement | null {
  const listId = useId();
  const { settled } = props.sections;

  if (settled.length === 0) {
    return null;
  }

  return (
    <li className="settled">
      <button
        type="button"
        className="settled-toggle"
        aria-expanded={props.settledOpen}
        aria-controls={listId}
        onClick={() => props.onSettledOpen(!props.settledOpen)}
      >
        <span>
          Settled <span className="tabular">({settled.length})</span>
        </span>
        <span className="settled-rule" aria-hidden="true" />
        <svg
          className="settled-caret"
          viewBox="0 0 16 16"
          width="12"
          height="12"
          aria-hidden="true"
        >
          <path d="M6 4l4 4-4 4" fill="none" stroke="currentColor" strokeWidth="1.6" />
        </svg>
      </button>
      <ul id={listId} className="conversation-list-nested" hidden={!props.settledOpen}>
        {props.settledOpen && <RowItems {...props} rows={settled} />}
      </ul>
    </li>
  );
}

export function ConversationList(props: ConversationListProps): ReactElement {
  const conversations = useConversations();
  const { active, settled } = props.sections;
  const empty = active.length === 0 && settled.length === 0;

  return (
    <>
      {conversations.isPending && <p className="sidebar-note">Loading chats…</p>}
      {conversations.isError && (
        <StateArt art={CRACKED_GARDEN} className="sidebar-state" role="alert">
          <p>Chats didn't load: {conversations.error.message}</p>
          <button
            type="button"
            className="button small"
            onClick={() => void conversations.refetch()}
          >
            Try again
          </button>
        </StateArt>
      )}
      {conversations.isSuccess && empty && (
        <StateArt art={ZEN_GARDEN} className="sidebar-state">
          <p>Nothing here yet. Start a chat.</p>
        </StateArt>
      )}
      <ul className="conversation-list">
        <RowItems {...props} rows={active} />
        <SettledFold {...props} />
      </ul>
    </>
  );
}
