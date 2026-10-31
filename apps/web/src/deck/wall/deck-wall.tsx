import { useLayoutEffect, useRef, useState, type ReactElement } from "react";

import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { EmptyTile, WallTile } from "./deck-wall-tile.tsx";
import { wallCounts, wallSlots, selectWall, type WallSelection } from "./deck-wall-model.ts";
import { slotKey } from "../state/deck-model.ts";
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
  const root = useRef<HTMLDialogElement>(null);
  const [stored, setStored] = useState<WallSelection>(() => {
    const card = cards.find((row) => row.id === props.openId) ?? cards[0];

    return { key: card === undefined ? null : slotKey(card), order: cards.map(slotKey) };
  });
  const selection = selectWall(cards.map(slotKey), stored);
  const selected = selection.order.indexOf(selection.key ?? "");
  const chosen = cards[selected];
  const empty = Array.from({ length: wallSlots(cards.length) - cards.length }, (_, index) => index);

  if (selection !== stored) {
    setStored(selection);
  }

  useLayoutEffect(() => {
    const element = root.current;

    element?.showModal();
    element?.querySelector<HTMLElement>("[data-selected]")?.focus();

    return () => element?.close();
  }, []);

  useWallKeys(root, {
    selected,
    cards: cards.length,
    onSelect: (index) => setStored({ ...selection, key: selection.order[index] ?? null }),
    onOpen: () => {
      if (chosen !== undefined) {
        props.onOpen(chosen.id);
      }
    },
    onClose: props.onClose,
  });

  return (
    <dialog
      ref={root}
      className="deck-wall"
      aria-label="Deck, wall view"
      onCancel={(event) => {
        event.preventDefault();
        props.onClose();
      }}
    >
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
            onSelect={() => setStored({ ...selection, key: slotKey(row) })}
            onOpen={() => props.onOpen(row.id)}
          />
        ))}
        {empty.map((index) => (
          <EmptyTile key={`empty-${index}`} />
        ))}
      </ul>
    </dialog>
  );
}
