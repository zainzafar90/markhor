import type { ReactElement } from "react";

import { ConnectionDot } from "../connection/connection-status.tsx";
import { useShortcutHint } from "../shortcuts/use-shortcut-hint.ts";
import type { ChatsLoad } from "../shell/use-workspace-index.ts";
import { ConversationList } from "./conversation-list.tsx";
import { ProjectFilter, type ProjectFilterState } from "./project-filter.tsx";
import { SearchIcon } from "../art/icon.tsx";
import { PlusIcon, SidebarRail } from "./sidebar-rail.tsx";
import type { SidebarGroups } from "./sidebar-groups.ts";
import type { SidebarItem } from "./sidebar-items.ts";
import { BulkBar } from "../sidebar/bulk/bulk-bar.tsx";
import { UpdateNoticesGate } from "../shell/chunks/conditional-gates.tsx";

export type SidebarProps = {
  items: readonly SidebarItem[];
  groups: SidebarGroups;
  load: ChatsLoad;
  settingsOpen: boolean;
  archivedOpen: boolean;
  filter: ProjectFilterState;
  onChats(): void;
  onSettings(): void;
  onSearch(): void;
  onArchived(): void;
  onCreate(): void;
};

export function ConversationSidebar(props: SidebarProps): ReactElement {
  const newChat = useShortcutHint("chat.new");
  const palette = useShortcutHint("palette.open");
  const rail = {
    settingsOpen: props.settingsOpen,
    archivedOpen: props.archivedOpen,
    onChats: props.onChats,
    onSearch: props.onSearch,
    onSettings: props.onSettings,
    onArchived: props.onArchived,
  };

  return (
    <>
      <SidebarRail {...rail} className="sidebar-rail" />
      <nav className="sidebar" aria-label="Chats">
        <div className="sidebar-head">
          <span className="brand">Markhor</span>
          <ConnectionDot />
          <SidebarRail {...rail} className="drawer-modes" compact />
        </div>
        <div className="sidebar-chats">
          <button
            type="button"
            className="sidebar-action"
            aria-keyshortcuts={newChat?.aria}
            onClick={props.onCreate}
          >
            <PlusIcon />
            <span>New chat</span>
            {newChat && (
              <kbd className="kbd" aria-hidden="true">
                {newChat.cap}
              </kbd>
            )}
          </button>
          <button
            type="button"
            className="sidebar-action"
            aria-haspopup="dialog"
            aria-keyshortcuts={palette?.aria}
            onClick={props.onSearch}
          >
            <SearchIcon />
            <span>Search</span>
            {palette && (
              <kbd className="kbd" aria-hidden="true">
                {palette.cap}
              </kbd>
            )}
          </button>
          {props.filter.open && <ProjectFilter filter={props.filter} />}
          <ConversationList items={props.items} load={props.load} />
          <BulkBar groups={props.groups} />
        </div>
        <UpdateNoticesGate />
      </nav>
    </>
  );
}
