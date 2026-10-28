import { useEffect, useRef, useState, type ReactElement } from "react";

import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import { EmptyTile, WallTile } from "./deck-wall-tile.tsx";
import { wallCounts, wallSlots } from "./deck-wall-model.ts";
import { useWallKeys } from "./use-wall-keys.ts";
import "./deck-wall.css";

/* every Deck card as a large tile; only the selected one takes a reply */
export function DeckWall(props: {
  cards: readonly ChatRow[];
  /* the open chat starts selected */
  openId: string | null;
  now: number;
  onOpen(id: string): void;
  onClose(): void;
}): ReactElement {
  const { cards } = props;
  const root = useRef<HTMLDivElement>(null);
  const [selected, setSelected] = useState(() =>
    Math.max(
      0,
      cards.findIndex((card) => card.id === props.openId),
    ),
  );
  const chosen = cards[selected];
  const empty = Array.from({ length: wallSlots(cards.length) - cards.length }, (_, index) => index);

  useEffect(() => root.current?.focus(), []);

  useWallKeys(root, {
    selected,
    cards: cards.length,
    onSelect: setSelected,
    onOpen: () => {
      if (chosen !== undefined) {
        props.onOpen(chosen.id);
      }
    },
    onClose: props.onClose,
  });

  return (
    <div ref={root} className="deck-wall" role="dialog" aria-label="Deck, wall view" tabIndex={-1}>
      <header className="wall-head">
        <h1 className="wall-title">Deck, wall view</h1>
        <p className="wall-counts tabular">{wallCounts(cards)}</p>
        <p className="wall-hint">
          <kbd>Arrows</kbd> move · <kbd>↵</kbd> reply · <kbd>⌘O</kbd> open
        </p>
        <button type="button" className="wall-back" onClick={props.onClose}>
          Back to focus <kbd>esc</kbd>
        </button>
      </header>
      <ul className="wall-grid">
        {cards.map((row, index) => (
          <WallTile
            key={`${row.envKey}:${row.id}`}
            row={row}
            selected={index === selected}
            now={props.now}
            onSelect={() => setSelected(index)}
            onOpen={() => props.onOpen(row.id)}
          />
        ))}
        {empty.map((index) => (
          <EmptyTile key={`empty-${index}`} />
        ))}
      </ul>
    </div>
  );
}
