import type { ReactElement, ReactNode } from "react";

import { ArchiveIcon, Icon } from "../art/icon.tsx";
import { useShortcutHint } from "../shortcuts/use-shortcut-hint.ts";
import { Tooltip } from "../ui/tooltip.tsx";

export type RailProps = {
  settingsOpen: boolean;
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

export function SettingsIcon(): ReactElement {
  return (
    <Icon>
      <path d="M4 7h9M17 7h3M4 17h3M11 17h9" />
      <circle cx="15" cy="7" r="2" />
      <circle cx="9" cy="17" r="2" />
    </Icon>
  );
}

function RailButton(props: {
  label: string;
  pressed?: boolean;
  keys?: { aria: string; cap: string };
  onClick(): void;
  children: ReactNode;
}): ReactElement {
  return (
    <Tooltip label={props.label} keycap={props.keys?.cap}>
      <button
        type="button"
        className="rail-button"
        aria-label={props.label}
        aria-pressed={props.pressed}
        aria-keyshortcuts={props.keys?.aria}
        onClick={props.onClick}
      >
        {props.children}
      </button>
    </Tooltip>
  );
}

/* the rail on desktop; the drawer header on phones */
export function SidebarRail(
  props: RailProps & { className: string; compact?: boolean },
): ReactElement {
  const palette = useShortcutHint("palette.open");

  return (
    <div className={props.className} role="toolbar" aria-label="Sidebar modes">
      {!props.compact && (
        <>
          <RailButton label="Chats" pressed={!props.settingsOpen} onClick={props.onChats}>
            <ChatIcon />
          </RailButton>
          <RailButton
            label="Search and commands"
            keys={palette ?? undefined}
            onClick={props.onSearch}
          >
            <SearchIcon />
          </RailButton>
        </>
      )}
      <span className="rail-spacer" />
      <RailButton label="Archived chats" pressed={props.archivedOpen} onClick={props.onArchived}>
        <ArchiveIcon />
      </RailButton>
      <RailButton label="Settings" pressed={props.settingsOpen} onClick={props.onSettings}>
        <SettingsIcon />
      </RailButton>
    </div>
  );
}
