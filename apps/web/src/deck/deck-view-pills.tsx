import type { ReactElement, ReactNode } from "react";

import { DeckLayersIcon } from "./deck-icons.tsx";
import type { ProjectPick } from "./deck-project-pick.ts";
import { DeckFilterButton, DeckProjectPill } from "./deck-project-pill.tsx";

export type DeckViewKind = "deck" | "shelf";

function Pill(props: {
  label: string;
  count: number;
  icon?: ReactNode;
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
      {props.icon}
      {props.label}
      <span className="deck-pill-count tabular">{props.count}</span>
    </button>
  );
}

export function DeckViewPills(props: {
  view: DeckViewKind;
  deckCount: number;
  shelfCount: number;
  options: readonly ProjectPick[];
  focus: ProjectPick | null;
  pick: ProjectPick | null;
  onView(view: DeckViewKind): void;
  onPick(pick: ProjectPick | null): void;
}): ReactElement {
  return (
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
        icon={<DeckLayersIcon />}
        pressed={props.view === "shelf"}
        onClick={() => props.onView("shelf")}
      />
      <DeckProjectPill focus={props.focus} pick={props.pick} onPick={props.onPick} />
      <DeckFilterButton options={props.options} pick={props.pick} onPick={props.onPick} />
    </div>
  );
}
