import type { ReactElement } from "react";

import type { MenuItem } from "../ui/menu.tsx";
import { ArchiveIcon, FolderIcon, Icon, MoveIcon, PanelIcon } from "./icon.tsx";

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
};

/* every row of a menu gets a 16px line icon */
export function withMenuIcons(items: readonly MenuItem[]): MenuItem[] {
  return items.map((item) => ({ ...item, icon: item.icon ?? BY_ID[item.id] }));
}
