import type { ReactElement } from "react";

import { ConnectionDot } from "../connection/connection-status.tsx";
import type { Harness } from "../contract/harness-contract.ts";
import type { SearchHit } from "../contract/search-contract.ts";
import { chosenHarness } from "../harness/harness-choice.ts";
import type { HarnessChoice } from "../harness/use-harness-picker.ts";
import { SidebarSearch } from "../search/sidebar-search.tsx";
import { ConversationList } from "./conversation-list.tsx";
import { PlusIcon, SidebarRail, type SidebarMode } from "./sidebar-rail.tsx";
import type { SidebarSections } from "./sidebar-rows.ts";
import { SidebarSettings } from "./sidebar-settings.tsx";

const IS_MAC = /Mac|iPhone|iPad/.test(globalThis.navigator?.userAgent ?? "");

export type SidebarProps = {
  selected: string | null;
  sections: SidebarSections;
  settledOpen: boolean;
  now: number;
  harness: HarnessChoice;
  mode: SidebarMode;
  searchFocusRequest: number;
  onSettledOpen(open: boolean): void;
  onMode(mode: SidebarMode): void;
  onSearch(): void;
  onSelect(id: string): void;
  onCreate(harness: Harness | null): void;
  onOpenHit(hit: SearchHit): void;
};

export function ConversationSidebar(props: SidebarProps): ReactElement {
  const { picker, choose } = props.harness;
  const rail = {
    mode: props.mode,
    onChats: () => props.onMode("chats"),
    onSearch: props.onSearch,
    onSettings: () => props.onMode("settings"),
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
            onClick={() => props.onCreate(chosenHarness(picker))}
          >
            <PlusIcon />
            <span>New chat</span>
            <kbd className="kbd" aria-hidden="true">
              {IS_MAC ? "⌘N" : "Ctrl N"}
            </kbd>
          </button>
          <SidebarSearch focusRequest={props.searchFocusRequest} onOpenHit={props.onOpenHit}>
            <ConversationList
              selected={props.selected}
              sections={props.sections}
              settledOpen={props.settledOpen}
              now={props.now}
              onSettledOpen={props.onSettledOpen}
              onSelect={props.onSelect}
            />
          </SidebarSearch>
        </div>
        {props.mode === "settings" && <SidebarSettings picker={picker} onChoose={choose} />}
      </nav>
    </>
  );
}
