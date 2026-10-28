import type { ReactElement } from "react";

import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import { useEnvironments } from "../environments/environments-context.tsx";
import { useAway } from "./away-store.ts";
import { DeckCard } from "./deck-card.tsx";
import { slotKey } from "./deck-model.ts";
import type { DeckPeekControls } from "./use-deck-peek.ts";
import { deckReorder } from "./use-deck-reorder.ts";

export function DeckList(props: {
  /* every card, so a filtered view still saves the whole order */
  all: readonly ChatRow[];
  shown: readonly ChatRow[];
  selected: string | null;
  now: number;
  onOpen(id: string): void;
  onShelve(row: ChatRow): void;
  peek: DeckPeekControls;
}): ReactElement {
  const { sessions } = useEnvironments();
  const reorder = deckReorder(props.all);
  const away = useAway();
  const reasons = new Map(
    away.kind === "away" ? away.entries.map((entry) => [entry.key, entry.reason]) : [],
  );
  const remoteLabel = (envKey: string): string | null => {
    const session = sessions.find((each) => each.environment.key === envKey);

    return session === undefined || session.environment.current ? null : session.environment.label;
  };

  if (props.shown.length === 0) {
    return <p className="sidebar-note">Nothing live. Start a chat or open one from the shelf.</p>;
  }

  return (
    <ul className="deck-list">
      {props.shown.map((row) => {
        const key = slotKey(row);

        return (
          <DeckCard
            key={key}
            row={row}
            current={row.id === props.selected}
            now={props.now}
            remote={remoteLabel(row.envKey)}
            away={reasons.get(key) ?? null}
            onOpen={() => props.onOpen(row.id)}
            onShelve={() => props.onShelve(row)}
            onMove={(step) => reorder.move(key, step)}
            onDragStart={reorder.start(key)}
            onDragOver={reorder.over}
            onDrop={reorder.drop(key)}
            onPeekEnter={(card) => props.peek.enter(row.id, card)}
            onPeekLeave={props.peek.leave}
            onPeekKey={(card) => props.peek.keyOpen(row.id, card)}
          />
        );
      })}
    </ul>
  );
}
