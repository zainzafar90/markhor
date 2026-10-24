import type { ReactElement } from "react";

import { ArchiveIcon, Icon } from "../art/icon.tsx";

export type SidebarMode = "chats" | "settings";

export type RailProps = {
  mode: SidebarMode;
  onChats(): void;
  onSearch(): void;
  onSettings(): void;
  archivedOpen: boolean;
  onArchived(): void;
};

export function ChatIcon(): ReactElement {
  return (
    <Icon>
      <path d="M21 12a8 8 0 0 1-11.6 7.1L4 20l1-4.6A8 8 0 1 1 21 12z" />
    </Icon>
  );
}

export function SearchIcon(): ReactElement {
  return (
    <Icon>
      <circle cx="11" cy="11" r="7" />
      <path d="M20 20l-3.5-3.5" />
    </Icon>
  );
}

export function PlusIcon(): ReactElement {
  return (
    <Icon>
      <path d="M12 5v14M5 12h14" />
    </Icon>
  );
}

function SettingsIcon(): ReactElement {
  return (
    <Icon>
      <path d="M4 7h9M17 7h3M4 17h3M11 17h9" />
      <circle cx="15" cy="7" r="2" />
      <circle cx="9" cy="17" r="2" />
    </Icon>
  );
}

/* the rail on desktop; the drawer header on phones */
export function SidebarRail(props: RailProps & { className: string }): ReactElement {
  return (
    <div className={props.className} role="toolbar" aria-label="Sidebar modes">
      <button
        type="button"
        className="rail-button"
        aria-label="Chats"
        title="Chats"
        aria-pressed={props.mode === "chats"}
        onClick={props.onChats}
      >
        <ChatIcon />
      </button>
      <button
        type="button"
        className="rail-button"
        aria-label="Search"
        title="Search"
        onClick={props.onSearch}
      >
        <SearchIcon />
      </button>
      <span className="rail-spacer" />
      <button
        type="button"
        className="rail-button"
        aria-label="Archived chats"
        title="Archived chats"
        aria-pressed={props.archivedOpen}
        onClick={props.onArchived}
      >
        <ArchiveIcon />
      </button>
      <button
        type="button"
        className="rail-button"
        aria-label="Settings"
        title="Settings"
        aria-pressed={props.mode === "settings"}
        onClick={props.onSettings}
      >
        <SettingsIcon />
      </button>
    </div>
  );
}
