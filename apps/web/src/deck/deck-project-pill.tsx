import { useRef, useState, type ReactElement } from "react";

import type { MenuItem } from "../ui/menu.tsx";
import { Menu } from "../ui/menu.tsx";
import { DeckFilterIcon } from "./deck-icons.tsx";
import type { ProjectPick } from "./deck-project-pick.ts";

function sameProject(left: ProjectPick | null, right: ProjectPick): boolean {
  return left?.projectId === right.projectId && left.envKey === right.envKey;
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
        className="deck-ghost"
        data-active={props.pick === null ? undefined : "true"}
        aria-label={
          props.pick === null ? "Filter by project" : `Filter by project: ${props.pick.name}`
        }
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
