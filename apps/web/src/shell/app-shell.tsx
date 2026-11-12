import { useCallback, useEffect, useState, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { envRows, newChatPlace } from "../conversations/new-chat-project.ts";
import { useChatShortcuts } from "../conversations/use-chat-shortcuts.ts";
import { useConversationCreator } from "../conversations/use-conversation-creator.ts";
import { useSelectedConversation } from "../conversations/use-selected-conversation.ts";
import type { MockApi } from "../mock/mock-api.ts";
import { harnessFields } from "../harness/harness-choice.ts";
import { useHarnessPicker } from "../harness/use-harness-picker.ts";
import { useDeckState, useNextUpHotkey } from "../deck/state/use-deck-state.ts";
import { DeckWallHost } from "../deck/wall/deck-wall-host.tsx";
import { OnboardingHost } from "../onboarding/onboarding-host.tsx";
import { ScriptHotkeysHost } from "../scripts/hotkey/script-hotkeys-host.tsx";
import { useActionHotkey } from "../shortcuts/use-action-hotkey.ts";
import { AppDialogs, type ShellDialog } from "./app-dialogs.tsx";
import { prefetchDeferredChunks } from "./deferred-chunks.ts";
import { DevPanels } from "./dev-panels.tsx";
import { warmRightPane } from "./pane-chunks.ts";
import { MainContent } from "./main-content.tsx";
import { PaletteHost } from "./palette-host.tsx";
import { useChatMarkHotkeys } from "./chat-marks/use-chat-mark-hotkeys.ts";
import { useChromeCommands } from "./use-chrome-commands.ts";
import { useChatAttention } from "./use-chat-attention.ts";
import { ShellSidebar } from "./shell-sidebar.tsx";
import { chooseChats } from "./sidebar-chats-navigation.ts";
import { useDrawer } from "./use-drawer.ts";
import { useAutoSelectChat } from "./auto-select-chat.ts";
import { useMainView } from "./use-main-view.ts";
import { useSettingsEntry } from "./use-settings-entry.ts";
import { usePaletteOpen } from "./palette-state/use-palette-open.ts";
import { usePanelState } from "./use-panel-state.ts";
import { useShellActions } from "./use-shell-actions.ts";
import { useShellChatWorkspace } from "./use-shell-chat-workspace.ts";
import { useDrawerScope, usePanelWidth } from "./use-shell-width.ts";
import { useSidebarModel } from "./use-sidebar-model.ts";

export function AppShell(props: {
  mock: MockApi | null;
  mockExtras: readonly MockApi[];
  perf: boolean;
  forceOnboarding: boolean;
}): ReactElement {
  const current = useAppSession();
  const [selected, select] = useSelectedConversation();
  const [view, showView] = useMainView();
  const creator = useConversationCreator();
  const sidebar = useSidebarModel(creator.creations);
  const drawerScope = useDrawerScope();
  const drawer = useDrawer(drawerScope);
  const panel = usePanelState(usePanelWidth());
  if (panel.pane !== "closed") warmRightPane();
  const [dialog, setDialog] = useState<ShellDialog>({ kind: "none" });
  const palette = usePaletteOpen();
  const harnessChoice = useHarnessPicker();
  const deck = useDeckState(sidebar, drawerScope === null);
  const firstChat = (deck?.chatIds ?? sidebar.chatIds)[0];
  const { close: closeDrawer } = drawer;

  useChatAttention(sidebar);
  useEffect(prefetchDeferredChunks, []);
  useAutoSelectChat(view, selected, firstChat);

  const open = useCallback(
    (id: string) => {
      select(id);
      closeDrawer();
    },
    [closeDrawer, select],
  );

  function createChat(): void {
    const rows = envRows(sidebar.index.envs, sidebar.now);
    const place = newChatPlace(rows, creator.creations, selected, current.environment.key);

    open(creator.createOrReuse({ ...place, ...harnessFields(harnessChoice.picker), mode: null }));
  }

  /* browsers may keep ⌘N for a new window */
  useActionHotkey("chat.new", createChat);
  const sidebarHidden = useChromeCommands(drawer, drawerScope, createChat);
  useChatShortcuts(deck?.chatIds ?? sidebar.chatIds, selected, open);
  useNextUpHotkey(deck, selected, open);

  const actions = useShellActions({
    selected: view.kind === "chat" ? selected : null,
    sidebar,
    creator,
    open,
    showView,
    setDialog,
    closeDrawer,
  });
  useChatMarkHotkeys(actions, sidebar);
  const { workspace, searchProject } = useShellChatWorkspace({
    view,
    selected,
    index: sidebar.index,
    creations: creator.creations,
    fallbackEnv: current.environment.key,
    setDialog,
  });
  const settings = useSettingsEntry(view, showView, closeDrawer, workspace);

  return (
    <div
      className="app"
      data-drawer={drawer.open ? "open" : "closed"}
      data-sidebar={sidebarHidden || (settings.open && drawerScope === null) ? "hidden" : "shown"}
      data-pane={view.kind === "chat" && selected ? panel.pane : "closed"}
      data-deck={deck === null ? undefined : ""}
    >
      <ShellSidebar
        scope={drawerScope}
        drawer={drawer}
        actions={actions}
        deck={deck}
        sidebar={{
          items: sidebar.items,
          groups: sidebar.groups,
          load: sidebar.index.currentChats,
          settingsOpen: settings.open,
          archivedOpen: view.kind === "archived",
          filter: sidebar.filter,
          onChats: () => chooseChats(settings.open, drawer, drawerScope, settings.leave),
          onSettings: settings.toggle,
          onSearch: palette.show,
          onArchived: () => {
            closeDrawer();
            showView({ kind: "archived" });
          },
          onCreate: createChat,
        }}
      />
      <MainContent
        view={view}
        selected={selected}
        workspace={workspace}
        index={sidebar.index}
        creator={creator}
        allChatsSettled={sidebar.index.allChatsSettled}
        panel={panel}
        inert={drawer.open}
        awayRows={deck?.rows ?? []}
        onCreate={createChat}
        onAddProject={() => setDialog({ kind: "new-project" })}
        onOpen={open}
        onOpenView={actions.openView}
        onOpenDrawer={drawerScope === "phone" ? () => drawer.setOpen(true) : null}
        onSearchProject={searchProject}
        onOpenProject={(envKey, projectId) =>
          setDialog({ kind: "project-settings", envKey, projectId })
        }
      />
      <PaletteHost
        open={palette.open}
        index={sidebar.index}
        inputs={{
          session: current,
          view,
          selected,
          chatEnvKey: workspace?.envKey ?? null,
          chatProjectId: workspace?.summary?.project_id ?? null,
          panelOpen: panel.pane !== "closed",
          hasProjects: sidebar.index.envs.some((env) => (env.projects?.length ?? 0) > 0),
          currentEnv: current.environment.key,
          creator,
          actions,
          open,
          createChat,
          showView,
          setDialog,
          togglePanel: panel.togglePanel,
          toggleTab: panel.toggleTab,
          canReopen: panel.canReopen,
          reopenClosed: panel.reopenClosed,
          closeDrawer,
        }}
        onClose={palette.hide}
      />
      <ScriptHotkeysHost selected={view.kind === "chat" ? selected : null} workspace={workspace} />
      <DeckWallHost deck={deck} openId={selected} now={sidebar.now} onOpen={open} />
      <AppDialogs
        dialog={dialog}
        index={sidebar.index}
        onShow={setDialog}
        creator={creator}
        onOpenChat={open}
        onClose={() => setDialog({ kind: "none" })}
      />
      <OnboardingHost
        index={sidebar.index}
        force={props.forceOnboarding}
        creator={creator}
        onOpenChat={open}
        onAddProject={() => setDialog({ kind: "new-project" })}
      />
      <DevPanels mock={props.mock} mockExtras={props.mockExtras} perf={props.perf} />
    </div>
  );
}
