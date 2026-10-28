import { useRef, useState, type ReactElement } from "react";

import type { MenuItem } from "../ui/menu.tsx";
import { Menu } from "../ui/menu.tsx";
import { DeckFilterIcon } from "./deck-icons.tsx";
import type { ProjectPick } from "./deck-project-pick.ts";
import { DeckProjectIcon } from "./deck-project-icon.tsx";

function sameProject(left: ProjectPick | null, right: ProjectPick): boolean {
  return left?.projectId === right.projectId && left.envKey === right.envKey;
}

/* the open chat's project; pressed once it filters the Deck */
export function DeckProjectPill(props: {
  focus: ProjectPick | null;
  pick: ProjectPick | null;
  onPick(pick: ProjectPick | null): void;
}): ReactElement | null {
  const shown = props.pick ?? props.focus;

  if (shown === null) {
    return null;
  }

  return (
    <button
      type="button"
      className="deck-pill"
      aria-pressed={props.pick !== null}
      onClick={() => props.onPick(props.pick === null ? shown : null)}
    >
      <DeckProjectIcon projectId={shown.projectId} name={shown.name} />
      {shown.name}
    </button>
  );
}

export function DeckFilterButton(props: {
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
      checked: sameProject(props.pick, option),
      run: () => props.onPick(option),
    })),
  ];

  return (
    <>
      <button
        ref={anchor}
        type="button"
        className="deck-pill deck-pill-icon"
        aria-label="Filter by project"
        aria-haspopup="menu"
        aria-expanded={open}
        onClick={() => setOpen(true)}
      >
        <DeckFilterIcon />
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
