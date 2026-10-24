import { useEffect, type ReactElement } from "react";

import type { SearchHit, SearchHitKind } from "../contract/search-contract.ts";
import type { ConversationSummary } from "../contract/conversation-contract.ts";
import { useConversations } from "../conversations/use-conversations.ts";
import { HarnessBadge } from "../harness/harness-badge.tsx";
import { HighlightedText } from "./highlighted-text.ts";
import type { SearchState } from "./search-client.ts";

const KIND_LABEL: Record<SearchHitKind, string> = {
  user_text: "You",
  assistant_text: "Reply",
  tool: "Tool",
};

type Group = { conversationId: string; hits: Array<{ hit: SearchHit; index: number }> };

/* keeps newest-first order inside and across groups */
export function groupHits(hits: readonly SearchHit[]): Group[] {
  const groups = new Map<string, Group>();

  hits.forEach((hit, index) => {
    const group = groups.get(hit.conversation_id) ?? {
      conversationId: hit.conversation_id,
      hits: [],
    };

    group.hits.push({ hit, index });
    groups.set(hit.conversation_id, group);
  });

  return [...groups.values()];
}

function countLabel(state: Exclude<SearchState, { kind: "idle" }>): string {
  switch (state.kind) {
    case "loading": {
      return "Searching…";
    }
    case "invalid": {
      return `Can't search: ${state.message}`;
    }
    case "failed": {
      return `Search failed: ${state.message}`;
    }
    case "results": {
      const count = state.hits.length;
      const conversations = groupHits(state.hits).length;

      if (count === 0) {
        return `No matches for “${state.query}”`;
      }

      return `${count} ${count === 1 ? "match" : "matches"} in ${conversations} ${conversations === 1 ? "chat" : "chats"}`;
    }
  }
}

export type SearchResultsProps = {
  state: Exclude<SearchState, { kind: "idle" }>;
  listId: string;
  active: number;
  optionId(index: number): string;
  onOpen(hit: SearchHit): void;
  onActive(index: number): void;
  onRetry(): void;
};

function GroupTitle(props: { id: string; summary: ConversationSummary | undefined }): ReactElement {
  return (
    <div className="search-group-title" id={props.id} role="presentation">
      <span className="conversation-title">{props.summary?.title ?? "Conversation"}</span>
      <HarnessBadge harness={props.summary?.harness ?? null} />
    </div>
  );
}

export function SearchResults(props: SearchResultsProps): ReactElement {
  const { state } = props;
  const conversations = useConversations();
  const hits = state.kind === "results" ? state.hits : [];
  const activeId = hits.length > 0 ? props.optionId(props.active) : null;

  useEffect(() => {
    if (activeId) {
      document.getElementById(activeId)?.scrollIntoView({ block: "nearest" });
    }
  }, [activeId]);

  return (
    <div className="search-results">
      <p className="sidebar-note" aria-live="polite">
        {countLabel(state)}
      </p>
      {state.kind === "failed" && (
        <button type="button" className="button small search-retry" onClick={props.onRetry}>
          Try again
        </button>
      )}
      <div className="search-list" role="listbox" id={props.listId} aria-label="Search results">
        {groupHits(hits).map((group) => {
          const titleId = `${props.listId}-group-${group.conversationId}`;
          const summary = conversations.data?.find(
            (item) => item.conversation_id === group.conversationId,
          );

          return (
            <div key={group.conversationId} role="group" aria-labelledby={titleId}>
              <GroupTitle id={titleId} summary={summary} />
              {group.hits.map(({ hit, index }) => (
                <div
                  key={hit.block_id}
                  id={props.optionId(index)}
                  role="option"
                  aria-selected={index === props.active}
                  className="search-hit"
                  onMouseDown={(event) => event.preventDefault()}
                  onMouseMove={() => props.onActive(index)}
                  onClick={() => props.onOpen(hit)}
                >
                  <span className="search-hit-kind">{KIND_LABEL[hit.kind]}</span>
                  <span className="search-hit-snippet">
                    <HighlightedText text={hit.snippet} query={state.query} />
                  </span>
                </div>
              ))}
            </div>
          );
        })}
      </div>
    </div>
  );
}
