import type { ReactElement } from "react";

import { ConnectionDot } from "../connection/connection-status.tsx";
import type { SearchHit } from "../contract/search-contract.ts";
import type { HarnessChoice } from "../harness/use-harness-picker.ts";
import { SidebarSearch } from "../search/sidebar-search.tsx";
import type { ChatsLoad } from "../shell/use-workspace-index.ts";
import { ConversationList } from "./conversation-list.tsx";
import { ProjectFilter, type ProjectFilterState } from "./project-filter.tsx";
import { PlusIcon, SidebarRail, type SidebarMode } from "./sidebar-rail.tsx";
import type { SidebarItem } from "./sidebar-items.ts";
import { SidebarSettings } from "./sidebar-settings.tsx";

const IS_MAC = /Mac|iPhone|iPad/.test(globalThis.navigator?.userAgent ?? "");

export type SidebarProps = {
  items: readonly SidebarItem[];
  load: ChatsLoad;
  harness: HarnessChoice;
  mode: SidebarMode;
  archivedOpen: boolean;
  searchFocusRequest: number;
  filter: ProjectFilterState;
  onMode(mode: SidebarMode): void;
  onSearch(): void;
  onArchived(): void;
  onCreate(): void;
  onOpenHit(hit: SearchHit): void;
  onOpenWorktrees(envKey: string): void;
};

export function ConversationSidebar(props: SidebarProps): ReactElement {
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
            aria-keyshortcuts={IS_MAC ? "Meta+N" : "Control+N"}
            onClick={props.onCreate}
          >
            <PlusIcon />
            <span>New chat</span>
            <kbd className="kbd" aria-hidden="true">
              {IS_MAC ? "⌘N" : "Ctrl N"}
            </kbd>
          </button>
          <SidebarSearch focusRequest={props.searchFocusRequest} onOpenHit={props.onOpenHit}>
            {props.filter.open && <ProjectFilter filter={props.filter} />}
            <ConversationList items={props.items} load={props.load} />
          </SidebarSearch>
        </div>
        {props.mode === "settings" && (
          <SidebarSettings
            picker={props.harness.picker}
            onChoose={props.harness.choose}
            onOpenWorktrees={props.onOpenWorktrees}
          />
        )}
      </nav>
    </>
  );
}
