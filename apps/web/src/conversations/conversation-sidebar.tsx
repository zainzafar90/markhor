import type { ReactElement } from "react";

import { ConnectionDot } from "../connection/connection-status.tsx";
import type { HarnessChoice } from "../harness/use-harness-picker.ts";
import { useShortcutHint } from "../shortcuts/use-shortcut-hint.ts";
import type { ChatsLoad } from "../shell/use-workspace-index.ts";
import { ConversationList } from "./conversation-list.tsx";
import { ProjectFilter, type ProjectFilterState } from "./project-filter.tsx";
import { PlusIcon, SearchIcon, SidebarRail, type SidebarMode } from "./sidebar-rail.tsx";
import type { SidebarItem } from "./sidebar-items.ts";
import { SidebarSettings } from "./sidebar-settings.tsx";

export type SidebarProps = {
  items: readonly SidebarItem[];
  load: ChatsLoad;
  harness: HarnessChoice;
  mode: SidebarMode;
  archivedOpen: boolean;
  filter: ProjectFilterState;
  onMode(mode: SidebarMode): void;
  onSearch(): void;
  onArchived(): void;
  onCreate(): void;
  onOpenWorktrees(envKey: string): void;
};

export function ConversationSidebar(props: SidebarProps): ReactElement {
  const newChat = useShortcutHint("chat.new");
  const palette = useShortcutHint("palette.open");
  const rail = {
    mode: props.mode,
    archivedOpen: props.archivedOpen,
    onChats: () => props.onMode("chats"),
    onSearch: props.onSearch,
    onSettings: () => props.onMode("settings"),
    onArchived: props.onArchived,
  };

  return (
    <>
      <SidebarRail {...rail} className="sidebar-rail" />
      <nav className="sidebar" aria-label="Chats">
        <div className="sidebar-head">
          <span className="brand">Zenro</span>
          <ConnectionDot />
          <SidebarRail {...rail} className="drawer-modes" />
        </div>
        <div className="sidebar-chats" hidden={props.mode !== "chats"}>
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
        </div>
        {props.mode === "settings" && (
          <SidebarSettings
            picker={props.harness.picker}
            acpAgents={props.harness.acpAgents}
            onChoose={props.harness.choose}
            onOpenWorktrees={props.onOpenWorktrees}
          />
        )}
      </nav>
    </>
  );
}
