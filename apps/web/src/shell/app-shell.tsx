import {
  lazy,
  Suspense,
  useCallback,
  useEffect,
  useState,
  useSyncExternalStore,
  type ReactElement,
} from "react";

import { useAppSession } from "../app/app-context.tsx";
import { useAttentionTitle } from "../approvals/approval-attention.ts";
import type { SearchHit } from "../contract/search-contract.ts";
import { ConnectionNotice } from "../connection/connection-status.tsx";
import { ConversationSidebar } from "../conversations/conversation-sidebar.tsx";
import { useChatShortcuts } from "../conversations/use-chat-shortcuts.ts";
import { useConversationCreator } from "../conversations/use-conversation-creator.ts";
import { useConversations } from "../conversations/use-conversations.ts";
import { useSelectedConversation } from "../conversations/use-selected-conversation.ts";
import type { MockApi } from "../mock/mock-api.ts";
import { chosenHarness } from "../harness/harness-choice.ts";
import { useHarnessPicker } from "../harness/use-harness-picker.ts";
import { useSearchHotkey } from "../search/use-search-hotkey.ts";
import { BrokenSends } from "../send/broken-sends.tsx";
import { ConversationPane } from "./conversation-pane.tsx";
import { prefetchDeferredChunks } from "./deferred-chunks.ts";
import { useAttentionFavicon } from "./use-attention-favicon.ts";
import { useNewChatHotkey } from "./use-new-chat-hotkey.ts";
import { useSidebarModel } from "./use-sidebar-model.ts";

/* dev builds only; production drops these chunks */
const MockControls = import.meta.env.DEV
  ? lazy(() =>
      import("../mock/mock-controls.tsx").then((module) => ({ default: module.MockControls })),
    )
  : null;
const PerfPanel = import.meta.env.DEV
  ? lazy(() => import("../perf/perf-panel.tsx").then((module) => ({ default: module.PerfPanel })))
  : null;

const PHONE_QUERY = "(max-width: 640px)";

function useIsPhone(): boolean {
  return useSyncExternalStore(
    (listener) => {
      const query = window.matchMedia(PHONE_QUERY);
      query.addEventListener("change", listener);
      return () => query.removeEventListener("change", listener);
    },
    () => window.matchMedia(PHONE_QUERY).matches,
  );
}

export function AppShell(props: { mock: MockApi | null; perf: boolean }): ReactElement {
  const { sync } = useAppSession();
  const [selected, select] = useSelectedConversation();
  const creator = useConversationCreator();
  const conversations = useConversations();
  const isPhone = useIsPhone();
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [searchFocusRequest, setSearchFocusRequest] = useState(0);
  const harnessChoice = useHarnessPicker();
  const firstConversation = conversations.data?.[0]?.conversation_id;
  const sidebar = useSidebarModel(conversations.data, creator.creations);
  const { setMode } = sidebar;

  useAttentionTitle(conversations.data ?? []);
  useAttentionFavicon(sidebar.needsYou);
  useEffect(prefetchDeferredChunks, []);

  useEffect(() => {
    if (selected === null && firstConversation) {
      select(firstConversation);
    }
  }, [firstConversation, select, selected]);

  useEffect(() => {
    if (!drawerOpen) {
      return;
    }

    const close = (event: KeyboardEvent): void => {
      if (event.key === "Escape") {
        setDrawerOpen(false);
      }
    };

    window.addEventListener("keydown", close);
    return () => window.removeEventListener("keydown", close);
  }, [drawerOpen]);

  const focusSearch = useCallback(() => {
    setMode("chats");
    setDrawerOpen(isPhone);
    setSearchFocusRequest((count) => count + 1);
  }, [isPhone, setMode]);

  useSearchHotkey(focusSearch);

  function open(id: string): void {
    select(id);
    setDrawerOpen(false);
  }

  function createChat(): void {
    open(creator.create(chosenHarness(harnessChoice.picker)));
  }

  useNewChatHotkey(createChat);
  useChatShortcuts(sidebar.chatIds, selected, open);

  function openHit(hit: SearchHit): void {
    open(hit.conversation_id);
    void sync.view(hit.conversation_id).jumpTo({ blockId: hit.block_id, ordinal: hit.ordinal });
  }

  return (
    <div className="app" data-drawer={drawerOpen ? "open" : "closed"}>
      <div className="sidebar-wrap" inert={isPhone && !drawerOpen}>
        <ConversationSidebar
          selected={selected}
          sections={sidebar.sections}
          settledOpen={sidebar.settledOpen}
          now={sidebar.now}
          harness={harnessChoice}
          mode={sidebar.mode}
          searchFocusRequest={searchFocusRequest}
          onSettledOpen={sidebar.setSettledOpen}
          onMode={setMode}
          onSearch={focusSearch}
          onSelect={open}
          onCreate={(harness) => open(creator.create(harness))}
          onOpenHit={openHit}
        />
      </div>
      {isPhone && drawerOpen && (
        <button
          type="button"
          className="drawer-backdrop"
          aria-label="Close conversations"
          onClick={() => setDrawerOpen(false)}
        />
      )}
      <main className="main" inert={isPhone && drawerOpen}>
        <ConnectionNotice />
        <BrokenSends />
        <ConversationPane
          conversationId={selected}
          creation={selected === null ? undefined : creator.creations.get(selected)}
          onRetryCreate={creator.retry}
          onCreate={createChat}
          onOpenDrawer={isPhone ? () => setDrawerOpen(true) : null}
        />
      </main>
      <Suspense fallback={null}>
        {MockControls && props.mock && <MockControls mock={props.mock} />}
        {PerfPanel && props.perf && <PerfPanel />}
      </Suspense>
    </div>
  );
}
