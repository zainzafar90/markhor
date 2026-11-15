import type { ReactElement } from "react";

import { useShortcutHint } from "../shortcuts/use-shortcut-hint.ts";
import { Tooltip } from "../ui/tooltip.tsx";
import { DeckPlusIcon, DeckSearchIcon } from "./deck-icons.tsx";
import type { ProjectPick } from "./card/deck-project-pick.ts";
import { DeckFilterButton } from "./card/deck-project-pill.tsx";

export type DeckViewKind = "deck" | "shelf";

function Pill(props: {
  label: string;
  count: number;
  /* moved only because the deck was full */
  full?: number;
  pressed: boolean;
  onClick(): void;
}): ReactElement {
  return (
    <button
      type="button"
      className="deck-pill"
      aria-pressed={props.pressed}
      onClick={props.onClick}
    >
      {props.label}
      <span className="deck-pill-count tabular">{props.count}</span>
      {props.full !== undefined && props.full > 0 && (
        <span className="deck-pill-count tabular" title="Moved because the Deck is full">
          {props.full} full
        </span>
      )}
    </button>
  );
}

/* one row: views, filter, search, new chat */
export function DeckToolbar(props: {
  view: DeckViewKind;
  deckCount: number;
  shelfCount: number;
  fullCount: number;
  options: readonly ProjectPick[];
  pick: ProjectPick | null;
  target: ProjectPick | null;
  onView(view: DeckViewKind): void;
  onPick(pick: ProjectPick | null): void;
  onSearch(): void;
  onCreate(): void;
}): ReactElement {
  const palette = useShortcutHint("palette.open");
  const newChat = useShortcutHint("chat.new");

  return (
    <header className="deck-header" data-menu-bar>
      <div className="deck-pills" role="group" aria-label="Deck view">
        <Pill
          label="Deck"
          count={props.deckCount}
          pressed={props.view === "deck"}
          onClick={() => props.onView("deck")}
        />
        <Pill
          label="Shelf"
          count={props.shelfCount}
          full={props.fullCount}
          pressed={props.view === "shelf"}
          onClick={() => props.onView("shelf")}
        />
      </div>
      <DeckFilterButton
        options={props.options}
        pick={props.pick}
        target={props.target}
        onPick={props.onPick}
      />
      <Tooltip label="Search" keycap={palette?.cap}>
        <button
          type="button"
          className="deck-ghost deck-ghost-first"
          aria-label="Search"
          aria-haspopup="dialog"
          aria-keyshortcuts={palette?.aria}
          onClick={props.onSearch}
        >
          <DeckSearchIcon />
        </button>
      </Tooltip>
      <Tooltip label="New chat" keycap={newChat?.cap}>
        <button
          type="button"
          className="deck-ghost"
          aria-label="New chat"
          aria-keyshortcuts={newChat?.aria}
          onClick={props.onCreate}
        >
          <DeckPlusIcon />
        </button>
      </Tooltip>
    </header>
  );
}
