import { useRef, useState, type ReactElement } from "react";

import { CaretIcon, DotsIcon } from "../../art/icon.tsx";
import type { SectionActions } from "../../sidebar/use-section-actions.ts";
import { sectionDragProps } from "../../sidebar/use-section-drag.ts";
import { Menu, type MenuItem } from "../../ui/menu.tsx";
import { useSidebarActions } from "../sidebar-actions.ts";
import { sectionFoldKey } from "./sidebar-project-items.ts";
import { TitleEditor } from "../title-editor.tsx";
import type { SidebarItem } from "../sidebar-items.ts";

type SectionItem = Extract<SidebarItem, { kind: "section" }>;

function menuItems(item: SectionItem, sections: SectionActions, rename: () => void): MenuItem[] {
  const { up, down } = item.move;
  const { id } = item.section;

  return [
    { id: "rename", label: "Rename", run: rename },
    {
      id: "move-up",
      label: "Move up",
      disabled: up === null,
      run: () => up !== null && sections.move(id, up, "before"),
    },
    {
      id: "move-down",
      label: "Move down",
      disabled: down === null,
      run: () => down !== null && sections.move(id, down, "after"),
    },
    {
      id: "delete",
      label: "Delete section",
      hint: "Keeps projects",
      run: () => sections.remove(id),
    },
  ];
}

export function SectionHeading(props: { item: SectionItem }): ReactElement {
  const actions = useSidebarActions();
  const [editing, setEditing] = useState(false);
  const [open, setOpen] = useState(false);
  const toggle = useRef<HTMLButtonElement>(null);
  const more = useRef<HTMLButtonElement>(null);
  const { item } = props;
  const { id, name } = item.section;
  const items = menuItems(item, actions.sections, () => setEditing(true));

  if (editing) {
    return (
      <div className="project-head section-head">
        <TitleEditor
          initial={name}
          label="Section name"
          className="section-editor"
          onSave={(next) => actions.sections.rename(id, next)}
          onDone={(refocus) => {
            setEditing(false);

            if (refocus) {
              requestAnimationFrame(() => toggle.current?.focus());
            }
          }}
        />
      </div>
    );
  }

  return (
    <div
      className="project-head section-head"
      {...sectionDragProps(id, {
        onMoveSection: actions.sections.move,
        onAssign: actions.sections.assign,
      })}
    >
      <button
        ref={toggle}
        type="button"
        className="project-toggle"
        aria-expanded={!item.collapsed}
        onClick={() => actions.setCollapsed(sectionFoldKey(id), !item.collapsed)}
      >
        <span className="project-name">{name}</span>
        <span className="tabular section-count">{item.count}</span>
        <span className="project-caret section-caret">
          <CaretIcon />
        </span>
      </button>
      <button
        ref={more}
        type="button"
        className="icon-button small project-action"
        aria-label={`More for section ${name}`}
        aria-haspopup="menu"
        aria-expanded={open}
        onClick={() => setOpen(true)}
      >
        <DotsIcon size={16} />
      </button>
      {open && (
        <Menu
          label={`Actions for section ${name}`}
          items={items}
          anchor={more}
          onClose={(refocus) => {
            setOpen(false);

            if (refocus) {
              more.current?.focus();
            }
          }}
        />
      )}
    </div>
  );
}
