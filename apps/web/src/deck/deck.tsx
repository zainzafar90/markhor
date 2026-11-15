import { Suspense, useState, type ReactElement } from "react";

import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import type { SidebarProps } from "../conversations/conversation-sidebar.tsx";
import { ChatsState } from "../conversations/conversation-list.tsx";
import { useSidebarActions } from "../conversations/sidebar-actions.ts";
import { deckContent } from "./state/deck-content-model.ts";
import { DeckAwayBox } from "./away/deck-away-box.tsx";
import { DeckFooter } from "./deck-footer.tsx";
import { DeckList } from "./deck-list.tsx";
import {
  inProject,
  projectOfChat,
  projectOptions,
  projectTarget,
  type ProjectPick,
} from "./card/deck-project-pick.ts";
import { DeckShelf } from "./shelf/deck-shelf.tsx";
import { DeckToolbar, type DeckViewKind } from "./deck-toolbar.tsx";
import { peekedRow } from "./peek/deck-peek-model.ts";
import { useDeckPeek } from "./peek/use-deck-peek.ts";
import { useMetaHint } from "./peek/use-meta-hint.ts";
import { UsageIsland } from "../usage/usage-island.tsx";
import type { DeckState } from "./state/use-deck-state.ts";
import "./deck.css";
import { lazyPane } from "../ui/lazy-pane.tsx";
import { UpdateNoticesGate } from "../shell/chunks/conditional-gates.tsx";

const DeckPeek = lazyPane(
  () => import("./peek/deck-peek.tsx"),
  (module) => module.DeckPeek,
);

export function Deck(props: { state: DeckState; sidebar: SidebarProps }): ReactElement {
  const { state, sidebar } = props;
  const actions = useSidebarActions();
  const [view, setView] = useState<DeckViewKind>("deck");
  const [pick, setPick] = useState<ProjectPick | null>(null);
  const { cards, shelf, full } = state.deck;
  const options = projectOptions(state.rows);
  const openRow = state.rows.find((row) => row.id === actions.selected);
  const target = projectTarget(options, pick, projectOfChat(options, openRow));
  const peek = useDeckPeek();
  const keys = useMetaHint();
  const peeked = peekedRow(cards, shelf, peek.state, actions.selected);

  function shelve(row: ChatRow): void {
    actions.mark(row, { mark: "snooze", until: null });
  }

  return (
    <nav className="deck" aria-label="Deck" data-keys={keys ? "true" : undefined}>
      <DeckToolbar
        view={view}
        deckCount={cards.length}
        shelfCount={shelf.length}
        fullCount={full.length}
        options={options}
        pick={pick}
        target={target}
        onView={setView}
        onPick={setPick}
        onSearch={sidebar.onSearch}
        onCreate={sidebar.onCreate}
      />
      {deckContent(
        sidebar.load,
        (load) => (
          <ChatsState load={load} empty={false} />
        ),
        () => (
          <>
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
                  onCreate={sidebar.onCreate}
                  onClearFilter={pick === null ? null : () => setPick(null)}
                />
              ) : (
                <DeckShelf rows={inProject(shelf, pick)} full={inProject(full, pick)} />
              )}
            </div>
          </>
        ),
      )}
      <UpdateNoticesGate />
      <DeckFooter onSettings={sidebar.onSettings}>
        <UsageIsland chatId={actions.selected} />
      </DeckFooter>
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
