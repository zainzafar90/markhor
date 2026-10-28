import { lazy, Suspense, type ReactElement } from "react";

import { AppSessionContext, useAppSession } from "../app/app-context.tsx";
import { DevicesSection } from "../devices/devices-section.tsx";
import { ConnectionNotice } from "../connection/connection-status.tsx";
import type { ConversationCreator } from "../conversations/use-conversation-creator.ts";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { FileLinksProvider } from "../file-links/file-links-provider.tsx";
import { TurnDiffLinkProvider } from "../git/turn-diff-link.tsx";
import { BrokenSends } from "../send/broken-sends.tsx";
import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import type { ChatWorkspace } from "./chat-workspace.ts";
import { ConversationPane } from "./conversation-pane.tsx";
import { RightPane } from "./right-pane.tsx";
import type { MainView } from "./use-main-view.ts";
import type { PanelControls } from "./use-panel-state.ts";

const WorktreesView = lazy(() =>
  import("../worktrees/worktrees-view.tsx").then((module) => ({ default: module.WorktreesView })),
);
const UsageView = lazy(() =>
  import("../usage/usage-view.tsx").then((module) => ({ default: module.UsageView })),
);
const ScheduleView = lazy(() =>
  import("../schedule/schedule-view.tsx").then((module) => ({ default: module.ScheduleView })),
);
const AgentsView = lazy(() =>
  import("../agents/agents-view.tsx").then((module) => ({ default: module.AgentsView })),
);
const CompareView = lazy(() =>
  import("../fan-out/fan-out-compare-view.tsx").then((module) => ({
    default: module.FanOutCompareView,
  })),
);
const PrListView = lazy(() =>
  import("../pull-requests/pr-list-view.tsx").then((module) => ({ default: module.PrListView })),
);
const ConnectionsView = lazy(() =>
  import("../connections/connections-view.tsx").then((module) => ({
    default: module.ConnectionsView,
  })),
);
const ArchivedView = lazy(() =>
  import("../archive/archived-view.tsx").then((module) => ({ default: module.ArchivedView })),
);

const AwaySummaryView = lazy(() =>
  import("../deck/away-summary-view.tsx").then((module) => ({
    default: module.AwaySummaryView,
  })),
);

export type MainContentProps = {
  view: MainView;
  selected: string | null;
  workspace: ChatWorkspace | null;
  creator: ConversationCreator;
  allChatsSettled: boolean;
  panel: PanelControls;
  inert: boolean;
  /* the deck's chats, for the away summary */
  awayRows: readonly ChatRow[];
  onCreate(): void;
  onOpen(id: string): void;
  onOpenView(view: MainView): void;
  onOpenDrawer: (() => void) | null;
  onSearchProject: (() => void) | null;
};

function OtherView(props: MainContentProps & { view: Exclude<MainView, { kind: "chat" }> }) {
  const { view } = props;
  const current = useAppSession();

  return (
    <main className="main" inert={props.inert}>
      <Suspense fallback={<p className="boot-status">Loading…</p>}>
        {view.kind === "worktrees" && (
          <WorktreesView
            envKey={view.envKey}
            projectId={view.projectId}
            onOpenDrawer={props.onOpenDrawer}
            onOpenChat={props.onOpen}
          />
        )}
        {view.kind === "usage" && (
          <UsageView envKey={view.envKey} onOpenDrawer={props.onOpenDrawer} />
        )}
        {view.kind === "schedule" && (
          <ScheduleView
            envKey={view.envKey}
            onOpenDrawer={props.onOpenDrawer}
            onOpenChat={props.onOpen}
          />
        )}
        {view.kind === "agents" && (
          <AgentsView
            envKey={view.envKey}
            chatId={props.workspace?.envKey === view.envKey ? props.selected : null}
            onOpenDrawer={props.onOpenDrawer}
            onShowTerminal={(id) => {
              props.onOpen(id);
              props.panel.openTab("terminal");
            }}
          />
        )}
        {view.kind === "compare" && (
          <CompareView
            envKey={view.envKey}
            groupId={view.groupId}
            onOpenDrawer={props.onOpenDrawer}
            onOpenChat={props.onOpen}
          />
        )}
        {view.kind === "prs" && (
          <PrListView
            envKey={view.envKey}
            projectId={view.projectId}
            onOpenDrawer={props.onOpenDrawer}
          />
        )}
        {view.kind === "connections" && (
          <ConnectionsView
            onOpenDrawer={props.onOpenDrawer}
            onOpenView={props.onOpenView}
            devices={<DevicesSection session={current} serverUrl={window.location.origin} />}
          />
        )}
        {view.kind === "away" && (
          <AwaySummaryView
            rows={props.awayRows}
            onOpenDrawer={props.onOpenDrawer}
            onOpen={props.onOpen}
          />
        )}
        {view.kind === "archived" && (
          <ArchivedView onOpenDrawer={props.onOpenDrawer} onOpen={props.onOpen} />
        )}
      </Suspense>
    </main>
  );
}

/* the open chat runs against its own environment */
export function MainContent(props: MainContentProps): ReactElement {
  const environments = useEnvironments();
  const current = useAppSession();
  const { view, selected, workspace } = props;

  if (view.kind !== "chat") {
    return <OtherView {...props} view={view} />;
  }

  const session = (workspace && sessionFor(environments, workspace.envKey)) ?? current;
  const body = (
    <>
      <main className="main" inert={props.inert}>
        <ConnectionNotice />
        <BrokenSends />
        <ConversationPane
          conversationId={selected}
          workspace={workspace}
          creation={selected === null ? undefined : props.creator.creations.get(selected)}
          lookupDone={props.allChatsSettled}
          panelOpen={props.panel.pane !== "closed"}
          onTogglePanel={props.panel.togglePanel}
          onOpenSession={() => {
            if (props.panel.pane !== "panel") {
              props.panel.togglePanel();
            }
          }}
          onOpenTab={props.panel.openTab}
          onRetryCreate={props.creator.retry}
          onCreate={props.onCreate}
          onOpenDrawer={props.onOpenDrawer}
          onSearchProject={props.onSearchProject}
          onOpenChat={props.onOpen}
        />
      </main>
      {selected !== null && workspace && props.panel.pane !== "closed" && (
        <RightPane
          pane={props.panel.pane}
          conversationId={selected}
          workspace={workspace}
          onSearchProject={props.onSearchProject}
          onOpenTab={props.panel.openTab}
          onCloseTab={props.panel.closeTab}
          onClose={props.panel.close}
          inert={props.inert}
        />
      )}
    </>
  );

  return (
    <AppSessionContext.Provider value={session}>
      {selected !== null && workspace ? (
        <FileLinksProvider envKey={workspace.envKey} conversationId={selected}>
          <TurnDiffLinkProvider
            conversationId={selected}
            onOpenDiff={() => props.panel.openTab("diff")}
          >
            {body}
          </TurnDiffLinkProvider>
        </FileLinksProvider>
      ) : (
        body
      )}
    </AppSessionContext.Provider>
  );
}
