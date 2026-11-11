import { useRef, type ReactElement } from "react";

import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import { useEnvironments } from "../environments/environments-context.tsx";
import { useAway } from "./away/away-store.ts";
import { DeckCard } from "./card/deck-card.tsx";
import { slotKey } from "./state/deck-model.ts";
import type { DeckPeekControls } from "./peek/use-deck-peek.ts";
import { useDeckMotion } from "./state/use-deck-motion.ts";
import { deckReorder } from "./state/use-deck-reorder.ts";

const HOTKEY_SLOTS = 6;

/* slots index the whole deck, not the filter */
function slotOf(all: readonly ChatRow[], row: ChatRow): number | null {
  const index = all.indexOf(row);

  return index === -1 || index >= HOTKEY_SLOTS ? null : index + 1;
}

export function DeckList(props: {
  /* all cards, so filtered views save full order */
  all: readonly ChatRow[];
  shown: readonly ChatRow[];
  selected: string | null;
  now: number;
  onOpen(id: string): void;
  onShelve(row: ChatRow): void;
  peek: DeckPeekControls;
  onCreate(): void;
  /* null when no project filter is on */
  onClearFilter: (() => void) | null;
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
        <p className="sidebar-note">
          {props.onClearFilter === null
            ? "No chats on the deck. Start one, or bring one back from the shelf."
            : "No deck chats in this project."}
        </p>
        <button
          type="button"
          className="button small"
          onClick={props.onClearFilter ?? props.onCreate}
        >
          {props.onClearFilter === null ? "New chat" : "Show all projects"}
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
            onMenuOpen={props.peek.close}
          />
        );
      })}
    </ul>
  );
}
