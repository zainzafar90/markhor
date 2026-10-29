import { Suspense, useState, type ReactElement } from "react";

import { BackIcon } from "../art/icon.tsx";
import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import type { SidebarProps } from "../conversations/conversation-sidebar.tsx";
import { ChatsState } from "../conversations/conversation-list.tsx";
import { useSidebarActions } from "../conversations/sidebar-actions.ts";
import { LazySidebarSettings } from "../conversations/sidebar-settings-lazy.tsx";
import { deckContent } from "./deck-content-model.ts";
import { DeckAwayBox } from "./deck-away-box.tsx";
import { DeckFooter } from "./deck-footer.tsx";
import { DeckHeader } from "./deck-header.tsx";
import { DeckList } from "./deck-list.tsx";
import { focusPick, inProject, projectOptions, type ProjectPick } from "./deck-project-pick.ts";
import { DeckShelf } from "./deck-shelf.tsx";
import { DeckViewPills, type DeckViewKind } from "./deck-view-pills.tsx";
import { useDeckPeek } from "./use-deck-peek.ts";
import { useMetaHint } from "./use-meta-hint.ts";
import { UsageIsland } from "../usage/usage-island.tsx";
import type { DeckState } from "./use-deck-state.ts";
import "./deck.css";
import { lazyPane } from "../ui/lazy-pane.tsx";

const DeckPeek = lazyPane(
  () => import("./deck-peek.tsx"),
  (module) => module.DeckPeek,
);

function Settings(props: { sidebar: SidebarProps }): ReactElement {
  const { sidebar } = props;

  return (
    <div className="deck-settings">
      <button type="button" className="deck-back" onClick={() => sidebar.onMode("chats")}>
        <BackIcon />
        <span>Deck</span>
      </button>
      <LazySidebarSettings
        picker={sidebar.harness.picker}
        acpAgents={sidebar.harness.acpAgents}
        onChoose={sidebar.harness.choose}
      />
    </div>
  );
}

export function Deck(props: { state: DeckState; sidebar: SidebarProps }): ReactElement {
  const { state, sidebar } = props;
  const actions = useSidebarActions();
  const [view, setView] = useState<DeckViewKind>("deck");
  const [pick, setPick] = useState<ProjectPick | null>(null);
  const { cards, shelf } = state.deck;
  const options = projectOptions(state.rows);
  const peek = useDeckPeek();
  const keys = useMetaHint();
  const peekedId = peek.state.kind === "closed" ? null : peek.state.id;
  const peeked = cards.find((card) => card.id === peekedId);

  function shelve(row: ChatRow): void {
    actions.mark(row, { mark: "snooze", until: null });
  }

  return (
    <nav className="deck" aria-label="Deck" data-keys={keys ? "true" : undefined}>
      <DeckHeader onSearch={sidebar.onSearch} onCreate={sidebar.onCreate} />
      {sidebar.mode === "settings" && <Settings sidebar={sidebar} />}
      {deckContent(
        sidebar.mode,
        sidebar.load,
        (load) => (
          <ChatsState load={load} empty={false} />
        ),
        () => (
          <>
            <DeckViewPills
              view={view}
              deckCount={cards.length}
              shelfCount={shelf.length}
              options={options}
              focus={focusPick(state.rows, options, actions.selected)}
              pick={pick}
              onView={setView}
              onPick={setPick}
            />
            <DeckAwayBox selected={actions.selected} onOpen={actions.select} />
            <div className="deck-body">
              {view === "deck" ? (
                <DeckList
                  all={cards}
                  shown={inProject(cards, pick)}
                  selected={actions.selected}
                  now={actions.now}
                  onOpen={actions.select}
                  onShelve={shelve}
                  peek={peek}
                />
              ) : (
                <DeckShelf rows={inProject(shelf, pick)} />
              )}
            </div>
          </>
        ),
      )}
      <DeckFooter
        shelfCount={shelf.length}
        onShelf={() => {
          sidebar.onMode("chats");
          setView("shelf");
        }}
        onSettings={() => sidebar.onMode(sidebar.mode === "settings" ? "chats" : "settings")}
      />
      <UsageIsland chatId={actions.selected} />
      {peeked !== undefined && (
        <Suspense fallback={null}>
          <DeckPeek
            row={peeked}
            controls={peek}
            actions={{
              onOpen: () => {
                actions.select(peeked.id);
                peek.close();
              },
              onShelve: () => {
                shelve(peeked);
                peek.close();
              },
            }}
          />
        </Suspense>
      )}
    </nav>
  );
}
