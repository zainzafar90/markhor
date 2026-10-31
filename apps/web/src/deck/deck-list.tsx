import { useRef, type ReactElement } from "react";

import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import { useEnvironments } from "../environments/environments-context.tsx";
import { useAway } from "./away-store.ts";
import { DeckCard } from "./deck-card.tsx";
import { slotKey } from "./deck-model.ts";
import type { DeckPeekControls } from "./use-deck-peek.ts";
import { useDeckMotion } from "./use-deck-motion.ts";
import { deckReorder } from "./use-deck-reorder.ts";

const HOTKEY_SLOTS = 6;

/* ⌘1–⌘6 walk the whole deck, not the filtered view */
function slotOf(all: readonly ChatRow[], row: ChatRow): number | null {
  const index = all.indexOf(row);

  return index === -1 || index >= HOTKEY_SLOTS ? null : index + 1;
}

export function DeckList(props: {
  /* every card, so a filtered view still saves the whole order */
  all: readonly ChatRow[];
  shown: readonly ChatRow[];
  selected: string | null;
  now: number;
  onOpen(id: string): void;
  onShelve(row: ChatRow): void;
  peek: DeckPeekControls;
  onCreate(): void;
}): ReactElement {
  const { sessions } = useEnvironments();
  const reorder = deckReorder(props.all);
  const list = useRef<HTMLUListElement>(null);
  const away = useAway();
  const reasons = new Map(
    away.kind === "away" ? away.entries.map((entry) => [entry.key, entry.reason]) : [],
  );
  const remoteLabel = (envKey: string): string | null => {
    const session = sessions.find((each) => each.environment.key === envKey);

    return session === undefined || session.environment.current ? null : session.environment.label;
  };

  useDeckMotion(list, props.shown.map(slotKey).join());

  if (props.shown.length === 0) {
    return (
      <div className="deck-empty">
        <svg className="deck-empty-ridge" viewBox="0 0 200 48" aria-hidden="true">
          <path d="M0 42L28 34L52 40L84 18L104 28L134 6L170 30L200 24" />
          <circle cx="52" cy="40" r="3" />
        </svg>
        <p className="sidebar-note">
          Nothing on the ledge. Start a chat, or bring one back from the shelf.
        </p>
        <button type="button" className="button primary" onClick={props.onCreate}>
          New chat
        </button>
      </div>
    );
  }

  return (
    <ul ref={list} className="deck-list">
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
            slot={slotOf(props.all, row)}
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
