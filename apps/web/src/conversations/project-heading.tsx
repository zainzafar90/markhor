import { useRef, useState, type ReactElement } from "react";

import { CaretIcon, DotsIcon } from "../art/icon.tsx";
import { ProjectGlyph } from "../projects/icon/project-glyph.tsx";
import { Menu, type MenuItem } from "../ui/menu.tsx";
import { useLongPress } from "../ui/use-long-press.ts";
import { useSidebarActions } from "./sidebar-actions.ts";
import type { ProjectGroup } from "./sidebar-groups.ts";
import { PlusIcon } from "./sidebar-rail.tsx";
import { sectionMenuItems } from "./sections/project-section-menu.ts";
import { useSections } from "../sidebar/sidebar-section-store.ts";
import { toggleProjectPin, useProjectPins } from "../sidebar/pins/sidebar-project-pins.ts";
import { projectDragProps } from "../sidebar/use-project-drag.ts";

type OpenMenu = "none" | "new" | "more" | "all";

export function ProjectHeading(props: {
  group: ProjectGroup;
  collapsed: boolean;
  move: { up: string | null; down: string | null };
}): ReactElement {
  const actions = useSidebarActions();
  const sections = useSections();
  const pinned = useProjectPins().includes(props.group.key);
  const [menu, setMenu] = useState<OpenMenu>("none");
  const toggle = useRef<HTMLButtonElement>(null);
  const newButton = useRef<HTMLButtonElement>(null);
  const moreButton = useRef<HTMLButtonElement>(null);
  const hold = useLongPress(() => setMenu("all"));
  const { group } = props;
  const name = group.project.name;
  const newItems: MenuItem[] = [
    {
      id: "new-chat",
      label: "New chat",
      hint: "In folder",
      disabled: group.offline,
      run: () => actions.newChat(group, "in_folder"),
    },
    {
      id: "new-worktree-chat",
      label: "New worktree chat",
      hint: "Worktree",
      disabled: group.offline,
      run: () => actions.newChat(group, "worktree"),
    },
  ];
  const { up, down } = props.move;
  const moveItems: MenuItem[] = [
    {
      id: "move-up",
      label: "Move up",
      disabled: up === null,
      run: () => up !== null && actions.moveProject(group.key, up, "before"),
    },
    {
      id: "move-down",
      label: "Move down",
      disabled: down === null,
      run: () => down !== null && actions.moveProject(group.key, down, "after"),
    },
  ];
  const sectionItems = sectionMenuItems(group.key, actions.sections, sections);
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
    {
      id: "pin-project",
      label: pinned ? "Unpin project" : "Pin project",
      run: () => {
        if (!toggleProjectPin(group.key)) {
          console.warn("markhor: project pin not saved");
        }
      },
    },
    ...moveItems,
    ...sectionItems,
  ];

  const anchors = { new: newButton, more: moreButton, all: toggle };
  const itemsFor = { new: newItems, more: moreItems, all: [...newItems, ...moreItems] };
  const place = [group.envLabel, group.project.path].filter(Boolean).join(" · ");

  return (
    <div
      className="project-head"
      data-offline={group.offline ? "true" : undefined}
      {...projectDragProps(group.key, actions.moveProject)}
    >
      <button
        ref={toggle}
        type="button"
        className="project-toggle"
        aria-expanded={!props.collapsed}
        title={place}
        {...hold}
        onClick={() => actions.setCollapsed(group.key, !props.collapsed)}
      >
        <ProjectGlyph envKey={group.envKey} projectId={group.project.project_id} />
        <span className="project-name">{name}</span>
        {group.envLabel && <span className="env-tag">{group.envLabel}</span>}
        {group.offline && <span className="row-word">Offline</span>}
        <span className="project-caret">
          <CaretIcon />
        </span>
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
          items={itemsFor[menu]}
          anchor={anchors[menu]}
          onClose={(refocus) => {
            setMenu("none");

            if (refocus) {
              anchors[menu].current?.focus();
            }
          }}
        />
      )}
    </div>
  );
}
