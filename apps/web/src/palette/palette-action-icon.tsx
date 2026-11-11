import type { ReactElement } from "react";

import { Icon } from "../art/icon.tsx";
import type { ActionId, PaletteMenu } from "./palette-item.ts";

type IconKey = ActionId | Exclude<PaletteMenu, "root">;

const PATHS: Record<IconKey, readonly string[]> = {
  "new-chat": ["M12 5v14M5 12h14"],
  "new-project": [
    "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
    "M12 10v6M9 13h6",
  ],
  "open-folder": ["M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"],
  archived: ["M4 7h16v3H4zM6 10v9h12v-9M10 14h4"],
  usage: ["M5 20V12M12 20V5M19 20v-5"],
  schedule: ["M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18z", "M12 7v5l3 2"],
  agents: [
    "M5 8h14a1 1 0 0 1 1 1v8a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V9a1 1 0 0 1 1-1zM12 4v4M9 13v1M15 13v1",
  ],
  connections: ["M4 5h16v6H4zM4 13h16v6H4zM8 8h.01M8 16h.01"],
  prs: ["M7 6v12M17 18v-7a3 3 0 0 0-3-3h-3", "M7 6h.01M17 18h.01M7 18h.01"],
  settings: [
    "M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z",
    "M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M18.4 5.6l-2.1 2.1M7.7 16.3l-2.1 2.1",
  ],
  worktrees: [
    "M6 4v10M6 14a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM18 10a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM18 10c0 4-6 3-12 4",
  ],
  "worktree-settings": ["M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z", "M12 3v3M12 18v3M3 12h3M18 12h3"],
  "project-settings": ["M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z", "M12 3v3M12 18v3M3 12h3M18 12h3"],
  "new-worktree-chat": [
    "M6 4v10M6 14a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM18 10a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM18 10c0 4-6 3-12 4",
  ],
  "toggle-panel": ["M4 5h16v14H4zM14 5v14"],
  "reopen-closed": ["M4 12a8 8 0 1 0 3-6.2M4 4v5h5"],
  "tab-terminal": ["M4 5h16v14H4zM8 10l3 2-3 2M13 15h3"],
  "tab-diff": ["M12 5v10M7 10h10M7 19h10"],
  "tab-preview": [
    "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18",
  ],
  "tab-files": ["M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z", "M14 3v5h5"],
  "switch-model": ["M7 7h11l-3-3M17 17H6l3 3"],
  "switch-agent": [
    "M5 8h14a1 1 0 0 1 1 1v8a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V9a1 1 0 0 1 1-1zM12 4v4M9 13v1M15 13v1",
  ],
  "compact-context": ["M5 9l4 3-4 3M19 9l-4 3 4 3"],
  "find-in-chat": ["M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM20 20l-4-4"],
  "share-chat": ["M12 15V4M8 8l4-4 4 4M5 13v6h14v-6"],
  "move-chat": ["M5 12h14M13 6l6 6-6 6"],
  "capture-window": ["M4 8V5h3M17 5h3v3M20 16v3h-3M7 19H4v-3M9 9h6v6H9z"],
  "project-search": ["M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM20 20l-4-4"],
  "close-side-chat": ["M6 6l12 12M18 6L6 18"],
  "new-chat-in": ["M12 5v14M5 12h14"],
  theme: [
    "M12 3a9 9 0 1 0 0 18c1.5 0 2-1 1.5-2.2-.6-1.3.2-2.3 1.5-2.3H17a4 4 0 0 0 4-4C21 7 17 3 12 3z",
  ],
  files: ["M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z", "M14 3v5h5"],
  bookmarks: ["M7 4h10v16l-5-4-5 4z"],
};

/* 16px slot keeps action labels aligned */
export function PaletteActionIcon(props: { id: IconKey }): ReactElement {
  return (
    <span className="palette-icon" aria-hidden="true">
      <Icon size={16}>
        {PATHS[props.id].map((d) => (
          <path key={d} d={d} />
        ))}
      </Icon>
    </span>
  );
}
