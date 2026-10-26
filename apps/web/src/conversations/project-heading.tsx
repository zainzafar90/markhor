import { useRef, useState, type ReactElement } from "react";

import { CaretIcon, DotsIcon, FolderIcon } from "../art/icon.tsx";
import { Menu, type MenuItem } from "../ui/menu.tsx";
import { useSidebarActions } from "./sidebar-actions.ts";
import type { ProjectGroup } from "./sidebar-groups.ts";
import { PlusIcon } from "./sidebar-rail.tsx";

type OpenMenu = "none" | "new" | "more";

export function ProjectHeading(props: { group: ProjectGroup; collapsed: boolean }): ReactElement {
  const actions = useSidebarActions();
  const [menu, setMenu] = useState<OpenMenu>("none");
  const newButton = useRef<HTMLButtonElement>(null);
  const moreButton = useRef<HTMLButtonElement>(null);
  const { group } = props;
  const name = group.project.name;
  const newItems: MenuItem[] = [
    {
      id: "new-chat",
      label: "New chat",
      hint: "In folder",
      run: () => actions.newChat(group, "in_folder"),
    },
    {
      id: "new-worktree-chat",
      label: "New worktree chat",
      hint: "Worktree",
      run: () => actions.newChat(group, "worktree"),
    },
  ];
  const moreItems: MenuItem[] = [
    {
      id: "project-settings",
      label: "Project settings",
      run: () => actions.openProjectSettings(group),
    },
    {
      id: "import-session",
      label: "Import session",
      hint: "From a terminal",
      disabled: group.offline,
      run: () => actions.importSession(group),
    },
    {
      id: "pull-requests",
      label: "Pull requests",
      run: () =>
        actions.openView({
          kind: "prs",
          envKey: group.envKey,
          projectId: group.project.project_id,
        }),
    },
    {
      id: "worktrees",
      label: "Worktrees",
      run: () =>
        actions.openView({
          kind: "worktrees",
          envKey: group.envKey,
          projectId: group.project.project_id,
        }),
    },
  ];

  return (
    <div className="project-head" data-offline={group.offline ? "true" : undefined}>
      <button
        type="button"
        className="project-toggle"
        aria-expanded={!props.collapsed}
        title={group.project.path}
        onClick={() => actions.setCollapsed(group.key, !props.collapsed)}
      >
        <span className="project-caret">
          <CaretIcon />
        </span>
        <FolderIcon size={15} />
        <span className="project-name">{name}</span>
        {props.collapsed && group.active.length + group.settled.length > 0 && (
          <span className="sidebar-count tabular">
            {group.active.length + group.settled.length}
          </span>
        )}
        {group.envLabel && <span className="env-tag">{group.envLabel}</span>}
        {group.offline && <span className="badge">Offline</span>}
      </button>
      <button
        ref={newButton}
        type="button"
        className="icon-button small project-action"
        aria-label={`New chat in ${name}`}
        aria-haspopup="menu"
        aria-expanded={menu === "new"}
        disabled={group.offline}
        onClick={() => setMenu("new")}
      >
        <PlusIcon />
      </button>
      <button
        ref={moreButton}
        type="button"
        className="icon-button small project-action"
        aria-label={`More for ${name}`}
        aria-haspopup="menu"
        aria-expanded={menu === "more"}
        onClick={() => setMenu("more")}
      >
        <DotsIcon size={16} />
      </button>
      {menu !== "none" && (
        <Menu
          key={menu}
          label={menu === "new" ? `New chat in ${name}` : `Actions for ${name}`}
          items={menu === "new" ? newItems : moreItems}
          anchor={menu === "new" ? newButton : moreButton}
          onClose={(refocus) => {
            setMenu("none");

            if (refocus) {
              (menu === "new" ? newButton : moreButton).current?.focus();
            }
          }}
        />
      )}
    </div>
  );
}
