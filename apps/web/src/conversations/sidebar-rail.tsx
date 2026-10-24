import type { ReactElement, ReactNode } from "react";

export type SidebarMode = "chats" | "settings";

export type RailProps = {
  mode: SidebarMode;
  onChats(): void;
  onSearch(): void;
  onSettings(): void;
};

function Icon(props: { children: ReactNode }): ReactElement {
  return (
    <svg
      viewBox="0 0 24 24"
      width="18"
      height="18"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {props.children}
    </svg>
  );
}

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
      <circle cx="12" cy="12" r="3" />
      <path d="M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M5.6 18.4l2.1-2.1M16.3 7.7l2.1-2.1" />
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
