import { Suspense, type ReactElement } from "react";

import type { MainContentProps } from "./main-content-props.ts";
import { settingsView, type MainView } from "./use-main-view.ts";
import { lazyPane } from "../ui/lazy-pane.tsx";

const LOADING = { fallback: <p className="boot-status">Loading…</p> };

const WorktreesView = lazyPane(
  () => import("../worktrees/worktrees-view.tsx"),
  (module) => module.WorktreesView,
  LOADING,
);
const UsageView = lazyPane(
  () => import("../usage/usage-view.tsx"),
  (module) => module.UsageView,
  LOADING,
);
const ScheduleView = lazyPane(
  () => import("../schedule/schedule-view.tsx"),
  (module) => module.ScheduleView,
  LOADING,
);
const CompareView = lazyPane(
  () => import("../chat-group/chat-group-compare-view.tsx"),
  (module) => module.ChatGroupCompareView,
  LOADING,
);
const PrListView = lazyPane(
  () => import("../pull-requests/pane/pr-list-view.tsx"),
  (module) => module.PrListView,
  LOADING,
);
const SettingsView = lazyPane(
  () => import("../settings/page/settings-view.tsx"),
  (module) => module.SettingsView,
  LOADING,
);
const ArchivedView = lazyPane(
  () => import("../archive/archived-view.tsx"),
  (module) => module.ArchivedView,
  LOADING,
);

const AwaySummaryView = lazyPane(
  () => import("../deck/away/away-summary-view.tsx"),
  (module) => module.AwaySummaryView,
  LOADING,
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
