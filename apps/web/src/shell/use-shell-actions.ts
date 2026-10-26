import { useMemo } from "react";

import type { SidebarActions } from "../conversations/sidebar-actions.ts";
import type { ConversationCreator } from "../conversations/use-conversation-creator.ts";
import { useChatMarks } from "../conversations/use-chat-marks.ts";
import { useConversationRename } from "../conversations/use-conversation-rename.ts";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import type { ShellDialog } from "./app-dialogs.tsx";
import type { MainView } from "./use-main-view.ts";
import type { SidebarModel } from "./use-sidebar-model.ts";

export type ShellActionInputs = {
  selected: string | null;
  sidebar: SidebarModel;
  creator: ConversationCreator;
  open(id: string): void;
  showView(view: MainView): void;
  setDialog(dialog: ShellDialog): void;
  closeDrawer(): void;
};

export function useShellActions(inputs: ShellActionInputs): SidebarActions {
  const environments = useEnvironments();
  const rename = useConversationRename();
  const marker = useChatMarks();
  const { selected, sidebar, creator, open, showView, setDialog, closeDrawer } = inputs;
  const { showMoreProjects, now } = sidebar;
  const { setCollapsed, setSettledOpen } = sidebar.folds;
  const toggleProjectFilter = sidebar.filter.toggle;
  const create = creator.create;

  return useMemo(
    (): SidebarActions => ({
      selected,
      now,
      select: open,
      preload: (row) => {
        if (row.known) {
          sessionFor(environments, row.envKey)?.preloader.hover(row.id);
        }
      },
      leave: (row) => sessionFor(environments, row.envKey)?.preloader.leave(row.id),
      rename,
      mark: (row, change) => void marker(row.envKey, row.id, change),
      archive: (row) =>
        setDialog({
          kind: "archive",
          envKey: row.envKey,
          conversationId: row.id,
          title: row.title,
          hasWorktree: row.worktree !== null && row.worktree !== "removed",
        }),
      setCollapsed,
      setSettledOpen,
      newChat: (group, mode) =>
        open(
          create({
            envKey: group.envKey,
            harness: null,
            projectId: group.project.project_id,
            mode,
          }),
        ),
      openProjectSettings: (group) =>
        setDialog({
          kind: "project-settings",
          envKey: group.envKey,
          projectId: group.project.project_id,
        }),
      importSession: (group) =>
        setDialog({
          kind: "import-session",
          envKey: group.envKey,
          projectId: group.project.project_id,
        }),
      openWorktrees: (envKey, projectId) => {
        closeDrawer();
        showView({ kind: "worktrees", envKey, projectId });
      },
      openPrs: (envKey, projectId) => {
        closeDrawer();
        showView({ kind: "prs", envKey, projectId });
      },
      openUsage: (envKey) => {
        closeDrawer();
        showView({ kind: "usage", envKey });
      },
      openSchedule: (envKey) => {
        closeDrawer();
        showView({ kind: "schedule", envKey });
      },
      openAgents: (envKey) => {
        closeDrawer();
        showView({ kind: "agents", envKey });
      },
      openCompare: (envKey, groupId) => {
        closeDrawer();
        showView({ kind: "compare", envKey, groupId });
      },
      showMoreProjects,
      newProject: () => setDialog({ kind: "new-project" }),
      toggleProjectFilter,
    }),
    [
      selected,
      now,
      open,
      environments,
      rename,
      marker,
      setDialog,
      setCollapsed,
      setSettledOpen,
      create,
      closeDrawer,
      showView,
      showMoreProjects,
      toggleProjectFilter,
    ],
  );
}
