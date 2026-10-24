import type { ReactElement } from "react";

import type { Harness } from "../contract/harness-contract.ts";
import type { SearchHit } from "../contract/search-contract.ts";
import { chosenHarness } from "../harness/harness-choice.ts";
import { HarnessPicker } from "../harness/harness-picker.tsx";
import type { HarnessChoice } from "../harness/use-harness-picker.ts";
import { SidebarSearch } from "../search/sidebar-search.tsx";
import { ConversationList } from "./conversation-list.tsx";
import type { CreationState } from "./use-conversation-creator.ts";

export type SidebarProps = {
  selected: string | null;
  creations: ReadonlyMap<string, CreationState>;
  harness: HarnessChoice;
  searchFocusRequest: number;
  onSelect(id: string): void;
  onCreate(harness: Harness | null): void;
  onOpenHit(hit: SearchHit): void;
};

export function ConversationSidebar(props: SidebarProps): ReactElement {
  const { picker, choose } = props.harness;

  return (
    <nav className="sidebar" aria-label="Conversations">
      <div className="sidebar-head">
        <span className="brand">Zenro</span>
        <button
          type="button"
          className="button primary small"
          onClick={() => props.onCreate(chosenHarness(picker))}
        >
          New chat
        </button>
      </div>
      <HarnessPicker picker={picker} onChoose={choose} />
      <SidebarSearch focusRequest={props.searchFocusRequest} onOpenHit={props.onOpenHit}>
        <ConversationList
          selected={props.selected}
          creations={props.creations}
          onSelect={props.onSelect}
        />
      </SidebarSearch>
    </nav>
  );
}
