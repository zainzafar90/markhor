import { useRef, useState, type ReactElement } from "react";

import type { MenuItem } from "../ui/menu.tsx";
import { Menu } from "../ui/menu.tsx";
import type { ProjectPick } from "./deck-project-pick.ts";

export type DeckViewKind = "deck" | "shelf";

function Pill(props: {
  label: string;
  count?: number;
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
      {props.count !== undefined && <span className="deck-pill-count tabular">{props.count}</span>}
    </button>
  );
}

function ProjectPill(props: {
  options: readonly ProjectPick[];
  pick: ProjectPick | null;
  onPick(pick: ProjectPick | null): void;
}): ReactElement | null {
  const [open, setOpen] = useState(false);
  const anchor = useRef<HTMLButtonElement>(null);

  if (props.options.length < 2) {
    return null;
  }

  const items: MenuItem[] = [
    {
      id: "all",
      label: "All projects",
      checked: props.pick === null,
      run: () => props.onPick(null),
    },
    ...props.options.map((option) => ({
      id: `${option.envKey}:${option.projectId}`,
      label: option.name,
      checked: props.pick?.projectId === option.projectId && props.pick.envKey === option.envKey,
      run: () => props.onPick(option),
    })),
  ];

  return (
    <>
      <button
        ref={anchor}
        type="button"
        className="deck-pill"
        aria-haspopup="menu"
        aria-expanded={open}
        aria-pressed={props.pick !== null}
        onClick={() => setOpen(true)}
      >
        {props.pick?.name ?? "Projects"}
      </button>
      {open && (
        <Menu
          label="Filter by project"
          items={items}
          anchor={anchor}
          onClose={() => setOpen(false)}
        />
      )}
    </>
  );
}

export function DeckViewPills(props: {
  view: DeckViewKind;
  deckCount: number;
  shelfCount: number;
  options: readonly ProjectPick[];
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
        pressed={props.view === "shelf"}
        onClick={() => props.onView("shelf")}
      />
      <ProjectPill options={props.options} pick={props.pick} onPick={props.onPick} />
    </div>
  );
}
