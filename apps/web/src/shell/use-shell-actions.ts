import { useQueryClient } from "@tanstack/react-query";
import { useMemo } from "react";

import { archiveNow } from "../archive/archive-now.ts";
import { archiveConfirmSetting } from "../sidebar/sidebar-confirm-settings.ts";

import type { SidebarActions } from "../conversations/sidebar-actions.ts";
import type { ConversationCreator } from "../conversations/use-conversation-creator.ts";
import { useChatMarks } from "../conversations/use-chat-marks.ts";
import { useConversationRename } from "../conversations/use-conversation-rename.ts";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import type { ShellDialog } from "./app-dialogs.tsx";
import type { MainView } from "./use-main-view.ts";
import type { SidebarModel } from "./use-sidebar-model.ts";

type ShellActionInputs = {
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
  const queryClient = useQueryClient();
  const { selected, sidebar, creator, open, showView, setDialog, closeDrawer } = inputs;
  const { showMoreProjects, moveProject, chatMoves, moveChat, sections, now } = sidebar;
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
      archive: (row) => {
        const dialog: ShellDialog = {
          kind: "archive",
          envKey: row.envKey,
          conversationId: row.id,
          title: row.title,
          hasWorktree: row.worktree !== null && row.worktree !== "removed",
        };
        const session = sessionFor(environments, row.envKey);

        if (archiveConfirmSetting.get() === "ask" || !session) {
          setDialog(dialog);
          return;
        }

        void archiveNow(session, queryClient, row.id).then((done) => {
          if (!done) {
            setDialog(dialog);
          }
        });
      },
      setCollapsed,
      setSettledOpen,
      newChat: (group, mode) => {
        if (mode === "worktree") {
          setDialog({
            kind: "new-worktree",
            envKey: group.envKey,
            projectId: group.project.project_id,
          });
          return;
        }

        open(
          create({
            envKey: group.envKey,
            harness: null,
            projectId: group.project.project_id,
            mode,
          }),
        );
      },
      openProjectSettings: (group) =>
        setDialog({
          kind: "project-settings",
          envKey: group.envKey,
          projectId: group.project.project_id,
        }),
      openProjectDialog: (kind, envKey, projectId) => setDialog({ kind, envKey, projectId }),
      importSession: (group) =>
        setDialog({
          kind: "import-session",
          envKey: group.envKey,
          projectId: group.project.project_id,
        }),
      openView: (view) => {
        closeDrawer();
        showView(view);
      },
      showMoreProjects,
      moveProject,
      chatMoves,
      moveChat,
      sections,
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
      queryClient,
      setDialog,
      setCollapsed,
      setSettledOpen,
      create,
      closeDrawer,
      showView,
      showMoreProjects,
      moveProject,
      chatMoves,
      moveChat,
      sections,
      toggleProjectFilter,
    ],
  );
}
