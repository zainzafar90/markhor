import { useRef, useState, type ReactElement } from "react";

import { useSidebarActions } from "../../conversations/sidebar-actions.ts";
import { withMenuIcons } from "../../art/menu-icons.tsx";
import type { MenuItem } from "../../ui/menu.tsx";
import { Menu } from "../../ui/menu.tsx";
import { FolderIcon } from "../../art/icon.tsx";
import { DeckFilterIcon } from "../deck-icons.tsx";
import { DeckProjectIcon } from "./deck-project-icon.tsx";
import type { ProjectPick } from "./deck-project-pick.ts";

function sameProject(left: ProjectPick | null, right: ProjectPick): boolean {
  return left?.projectId === right.projectId && left.envKey === right.envKey;
}

type Actions = ReturnType<typeof useSidebarActions>;

function projectActions(target: ProjectPick | null, actions: Actions): MenuItem[] {
  const hint = target === null ? "Pick a project" : undefined;

  return [
    {
      id: "project-settings",
      divided: true,
      label: "Project settings…",
      hint,
      disabled: target === null,
      run: () =>
        target && actions.openProjectDialog("project-settings", target.envKey, target.projectId),
    },
    {
      id: "new-worktree-chat",
      label: "New worktree chat",
      hint,
      disabled: target === null,
      run: () =>
        target && actions.openProjectDialog("new-worktree", target.envKey, target.projectId),
    },
  ];
}

export function DeckFilterButton(props: {
  options: readonly ProjectPick[];
  pick: ProjectPick | null;
  target: ProjectPick | null;
  onPick(pick: ProjectPick | null): void;
}): ReactElement | null {
  const [open, setOpen] = useState(false);
  const anchor = useRef<HTMLButtonElement>(null);
  const bar = useRef<HTMLElement | null>(null);
  const actions = useSidebarActions();

  if (props.options.length === 0) {
    return null;
  }

  const items: MenuItem[] = [
    {
      id: "all",
      label: "All projects",
      icon: <FolderIcon size={16} />,
      checked: props.pick === null,
      run: () => props.onPick(null),
    },
    ...props.options.map((option) => ({
      id: `${option.envKey}:${option.projectId}`,
      label: option.name,
      icon: <DeckProjectIcon projectId={option.projectId} name={option.name} />,
      checked: sameProject(props.pick, option),
      run: () => props.onPick(option),
    })),
    ...projectActions(props.target, actions),
    { id: "add-project", label: "Add project…", run: actions.newProject },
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
        onClick={() => {
          /* menu spans the sidebar, not past its edge */
          bar.current = anchor.current?.closest("[data-menu-bar]") ?? anchor.current;
          setOpen(true);
        }}
      >
        <DeckFilterIcon />
      </button>
      {open && (
        <Menu
          label="Filter by project"
          items={withMenuIcons(items)}
          anchor={bar}
          align="start"
          onClose={() => setOpen(false)}
        />
      )}
    </>
  );
}
