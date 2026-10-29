import { lazy, Suspense, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { MainContentProps } from "./main-content-props.ts";
import type { MainView } from "./use-main-view.ts";
import { lazyPane } from "../ui/lazy-pane.tsx";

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

const DevicesSection = lazyPane(
  () => import("../devices/devices-section.tsx"),
  (module) => module.DevicesSection,
);
const AwaySummaryView = lazy(() =>
  import("../deck/away-summary-view.tsx").then((module) => ({
    default: module.AwaySummaryView,
  })),
);

export function OtherView(
  props: MainContentProps & { view: Exclude<MainView, { kind: "chat" }> },
): ReactElement {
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
