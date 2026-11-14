import type { ReactElement } from "react";

import type { MenuItem } from "../ui/menu.tsx";
import {
  ArchiveIcon,
  BranchIcon,
  ClockIcon,
  FolderIcon,
  Icon,
  MachineIcon,
  MoveIcon,
  PanelIcon,
  SearchIcon,
} from "./icon.tsx";
import { PlanIcon } from "./kind-icons.tsx";

const SIZE = 16;

function CopyGlyph(): ReactElement {
  return (
    <Icon size={SIZE}>
      <rect x="9" y="9" width="11" height="11" rx="2" />
      <path d="M5 15V6a2 2 0 0 1 2-2h8" />
    </Icon>
  );
}

function PencilGlyph(): ReactElement {
  return (
    <Icon size={SIZE}>
      <path d="M15 5l4 4L8 20H4v-4z" />
    </Icon>
  );
}

function TrashGlyph(): ReactElement {
  return (
    <Icon size={SIZE}>
      <path d="M4 7h16M10 7V4h4v3M6 7l1 13h10l1-13" />
    </Icon>
  );
}

function InfoGlyph(): ReactElement {
  return (
    <Icon size={SIZE}>
      <circle cx="12" cy="12" r="9" />
      <path d="M12 11v5M12 8h.01" />
    </Icon>
  );
}

function GearGlyph(): ReactElement {
  return (
    <Icon size={SIZE}>
      <circle cx="12" cy="12" r="3" />
      <path d="M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M18.4 5.6l-2.1 2.1M7.7 16.3l-2.1 2.1" />
    </Icon>
  );
}

function glyph(...paths: string[]): ReactElement {
  return (
    <Icon size={SIZE}>
      {paths.map((d) => (
        <path key={d} d={d} />
      ))}
    </Icon>
  );
}

export const PlusGlyph = (): ReactElement => glyph("M12 5v14M5 12h14");

const BY_ID: Record<string, ReactElement> = {
  copy: <CopyGlyph />,
  "copy-branch": <CopyGlyph />,
  "open-folder": <FolderIcon size={SIZE} />,
  rename: <PencilGlyph />,
  "move-local": <MoveIcon size={SIZE} />,
  "move-worktree": <MoveIcon size={SIZE} />,
  remove: <TrashGlyph />,
  details: <InfoGlyph />,
  "worktree-settings": <GearGlyph />,
  side: <PanelIcon size={SIZE} />,
  shelve: <ArchiveIcon size={SIZE} />,
  archive: <ArchiveIcon size={SIZE} />,
  add: <PlusGlyph />,
  "add-project": <PlusGlyph />,
  "project-settings": <GearGlyph />,
  "new-worktree-chat": <BranchIcon size={SIZE} />,
  "steer-mode:queue": glyph("M4 6h16M4 12h16M4 18h10"),
  "steer-mode:steer": glyph("M5 12h14M13 6l6 6-6 6"),
  "plan-mode": <PlanIcon size={SIZE} />,
  stash: glyph("M5 4h14v16H5zM9 9h6M9 13h6"),
  recall: glyph("M4 12a8 8 0 1 0 3-6.2M4 4v5h5"),
  screenshot: glyph("M4 8V5h3M17 5h3v3M20 16v3h-3M7 19H4v-3M9 9h6v6H9z"),
  "images-as-files": glyph("M4 5h16v14H4zM4 16l5-5 4 4 3-3 4 4"),
  machine: <MachineIcon size={SIZE} />,
  pin: glyph("M9 4h6l-1 6 3 3H7l3-3zM12 13v7"),
  wake: <ClockIcon size={SIZE} />,
  "mention-chat": glyph("M16 12a4 4 0 1 1-4-4v8a2 2 0 0 0 4 0 8 8 0 1 0-3 6"),
  "move-up": glyph("M12 19V5M6 11l6-6 6 6"),
  "move-down": glyph("M12 5v14M6 13l6 6 6-6"),
  find: <SearchIcon size={SIZE} />,
};

function iconFor(id: string): ReactElement | undefined {
  return BY_ID[id] ?? (id.startsWith("snooze") ? <ClockIcon size={SIZE} /> : undefined);
}

export function withMenuIcons(items: readonly MenuItem[]): MenuItem[] {
  return items.map((item) => ({ ...item, icon: item.icon ?? iconFor(item.id) }));
}
