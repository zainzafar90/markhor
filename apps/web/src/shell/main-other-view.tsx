import { lazy, Suspense, type ReactElement } from "react";

import type { MainContentProps } from "./main-content-props.ts";
import { settingsView, type MainView } from "./use-main-view.ts";

const WorktreesView = lazy(() =>
  import("../worktrees/worktrees-view.tsx").then((module) => ({ default: module.WorktreesView })),
);
const UsageView = lazy(() =>
  import("../usage/usage-view.tsx").then((module) => ({ default: module.UsageView })),
);
const ScheduleView = lazy(() =>
  import("../schedule/schedule-view.tsx").then((module) => ({ default: module.ScheduleView })),
);
const CompareView = lazy(() =>
  import("../chat-group/chat-group-compare-view.tsx").then((module) => ({
    default: module.ChatGroupCompareView,
  })),
);
const PrListView = lazy(() =>
  import("../pull-requests/pane/pr-list-view.tsx").then((module) => ({
    default: module.PrListView,
  })),
);
const SettingsView = lazy(() =>
  import("../settings/page/settings-view.tsx").then((module) => ({
    default: module.SettingsView,
  })),
);
const ArchivedView = lazy(() =>
  import("../archive/archived-view.tsx").then((module) => ({ default: module.ArchivedView })),
);

const AwaySummaryView = lazy(() =>
  import("../deck/away/away-summary-view.tsx").then((module) => ({
    default: module.AwaySummaryView,
  })),
);

export function OtherView(
  props: MainContentProps & { view: Exclude<MainView, { kind: "chat" }> },
): ReactElement {
  const { view } = props;

  return (
    <main className="main" inert={props.inert}>
      <Suspense fallback={<p className="boot-status">Loading…</p>}>
        {view.kind === "worktrees" && (
          <WorktreesView
            envKey={view.envKey}
            projectId={view.projectId}
            onOpenDrawer={props.onOpenDrawer}
            onOpenChat={props.onOpen}
            onOpenSettings={() => props.onOpenView(settingsView("worktrees", view))}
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
            onOpenWorktrees={(projectId) =>
              props.onOpenView({ kind: "worktrees", envKey: view.envKey, projectId })
            }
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
        {view.kind === "settings" && (
          <SettingsView
            section={view.section}
            scope={{
              envKey: view.envKey,
              projectId: view.projectId,
              chat:
                props.selected !== null && props.workspace
                  ? { id: props.selected, envKey: props.workspace.envKey }
                  : null,
              showView: props.onOpenView,
              goTo: (section) => props.onOpenView(settingsView(section, view)),
              showTerminal: (id) => {
                props.onOpen(id);
                props.panel.openTab("terminal");
              },
            }}
            onClose={() => props.onOpenView({ kind: "chat" })}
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
