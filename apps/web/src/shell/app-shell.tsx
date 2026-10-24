import { lazy, Suspense, useCallback, useEffect, useState, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { useAttentionTitle } from "../approvals/approval-attention.ts";
import type { SearchHit } from "../contract/search-contract.ts";
import { ConversationSidebar } from "../conversations/conversation-sidebar.tsx";
import { SidebarActionsContext } from "../conversations/sidebar-actions.ts";
import { useChatShortcuts } from "../conversations/use-chat-shortcuts.ts";
import { useConversationCreator } from "../conversations/use-conversation-creator.ts";
import { useSelectedConversation } from "../conversations/use-selected-conversation.ts";
import type { MockApi } from "../mock/mock-api.ts";
import { chosenHarness } from "../harness/harness-choice.ts";
import { useHarnessPicker } from "../harness/use-harness-picker.ts";
import { useSearchHotkey } from "../search/use-search-hotkey.ts";
import { AppDialogs, type ShellDialog } from "./app-dialogs.tsx";
import { chatWorkspace } from "./chat-workspace.ts";
import { prefetchDeferredChunks } from "./deferred-chunks.ts";
import { MainContent } from "./main-content.tsx";
import { useAttentionFavicon } from "./use-attention-favicon.ts";
import { useDrawer, useIsPhone } from "./use-drawer.ts";
import { useMainView } from "./use-main-view.ts";
import { useNewChatHotkey } from "./use-new-chat-hotkey.ts";
import { usePanelState } from "./use-panel-state.ts";
import { useShellActions } from "./use-shell-actions.ts";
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

export function AppShell(props: {
  mock: MockApi | null;
  mockExtras: readonly MockApi[];
  perf: boolean;
}): ReactElement {
  const current = useAppSession();
  const [selected, select] = useSelectedConversation();
  const [view, showView] = useMainView();
  const creator = useConversationCreator();
  const sidebar = useSidebarModel(creator.creations);
  const isPhone = useIsPhone();
  const drawer = useDrawer();
  const panel = usePanelState(isPhone);
  const [dialog, setDialog] = useState<ShellDialog>({ kind: "none" });
  const [searchFocusRequest, setSearchFocusRequest] = useState(0);
  const harnessChoice = useHarnessPicker();
  const firstChat = sidebar.chatIds[0];
  const { setMode } = sidebar;
  const { close: closeDrawer } = drawer;

  useAttentionTitle(sidebar.allChats);
  useAttentionFavicon(sidebar.needsYou);
  useEffect(prefetchDeferredChunks, []);

  useEffect(() => {
    if (selected === null && firstChat) {
      select(firstChat);
    }
  }, [firstChat, select, selected]);

  const focusSearch = useCallback(() => {
    setMode("chats");
    drawer.setOpen(isPhone);
    setSearchFocusRequest((count) => count + 1);
  }, [drawer, isPhone, setMode]);

  useSearchHotkey(focusSearch);

  const open = useCallback(
    (id: string) => {
      select(id);
      closeDrawer();
    },
    [closeDrawer, select],
  );

  function createChat(): void {
    open(
      creator.create({
        envKey: current.environment.key,
        harness: chosenHarness(harnessChoice.picker),
        projectId: null,
        mode: null,
      }),
    );
  }

  useNewChatHotkey(createChat);
  useChatShortcuts(sidebar.chatIds, selected, open);

  const actions = useShellActions({
    selected: view.kind === "chat" ? selected : null,
    sidebar,
    creator,
    open,
    showView,
    setDialog,
    closeDrawer,
  });
  const workspace =
    selected === null
      ? null
      : chatWorkspace(sidebar.index, creator.creations, selected, current.environment.key);

  function openHit(hit: SearchHit): void {
    open(hit.conversation_id);
    void current.sync
      .view(hit.conversation_id)
      .jumpTo({ blockId: hit.block_id, ordinal: hit.ordinal });
  }

  return (
    <div
      className="app"
      data-drawer={drawer.open ? "open" : "closed"}
      data-pane={view.kind === "chat" && selected ? panel.pane : "closed"}
    >
      <div className="sidebar-wrap" inert={isPhone && !drawer.open}>
        <SidebarActionsContext.Provider value={actions}>
          <ConversationSidebar
            items={sidebar.items}
            load={sidebar.index.currentChats}
            harness={harnessChoice}
            mode={sidebar.mode}
            archivedOpen={view.kind === "archived"}
            searchFocusRequest={searchFocusRequest}
            filter={sidebar.filter}
            onMode={setMode}
            onSearch={focusSearch}
            onArchived={() => {
              closeDrawer();
              showView({ kind: "archived" });
            }}
            onCreate={createChat}
            onOpenHit={openHit}
            onOpenWorktrees={(envKey) => actions.openWorktrees(envKey, null)}
          />
        </SidebarActionsContext.Provider>
      </div>
      {isPhone && drawer.open && (
        <button
          type="button"
          className="drawer-backdrop"
          aria-label="Close conversations"
          onClick={closeDrawer}
        />
      )}
      <MainContent
        view={view}
        selected={selected}
        workspace={workspace}
        creator={creator}
        allChatsSettled={sidebar.index.allChatsSettled}
        panel={panel}
        inert={isPhone && drawer.open}
        onCreate={createChat}
        onOpen={open}
        onOpenDrawer={isPhone ? () => drawer.setOpen(true) : null}
      />
      <AppDialogs
        dialog={dialog}
        index={sidebar.index}
        onClose={() => setDialog({ kind: "none" })}
      />
      <Suspense fallback={null}>
        {MockControls && props.mock && <MockControls mock={props.mock} extras={props.mockExtras} />}
        {PerfPanel && props.perf && <PerfPanel />}
      </Suspense>
    </div>
  );
}
