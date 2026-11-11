import { lazy, Suspense, type ReactElement } from "react";

import { FileViewerDialog } from "./pane-chunks.ts";
import { FileViewerSkeleton } from "./pane-skeletons.tsx";
import type { ConversationCreator } from "../conversations/use-conversation-creator.ts";
import type { ProjectTab } from "../projects/new-project-dialog.tsx";
import type { WorkspaceIndex } from "./use-workspace-index.ts";

const NewProjectDialog = lazy(() =>
  import("../projects/new-project-dialog.tsx").then((module) => ({
    default: module.NewProjectDialog,
  })),
);
const ProjectSettingsDialog = lazy(() =>
  import("../projects/project-settings-dialog.tsx").then((module) => ({
    default: module.ProjectSettingsDialog,
  })),
);
const ProjectSearchDialog = lazy(() =>
  import("../project-search/project-search-dialog.tsx").then((module) => ({
    default: module.ProjectSearchDialog,
  })),
);
const ImportSessionDialog = lazy(() =>
  import("../import/import-session-dialog.tsx").then((module) => ({
    default: module.ImportSessionDialog,
  })),
);
const NewWorktreeDialog = lazy(() =>
  import("../worktrees/new-chat/new-worktree-dialog.tsx").then((module) => ({
    default: module.NewWorktreeDialog,
  })),
);
const ArchiveDialog = lazy(() =>
  import("../archive/archive-dialog.tsx").then((module) => ({ default: module.ArchiveDialog })),
);

export type ShellDialog =
  | { kind: "none" }
  | { kind: "new-project"; tab?: ProjectTab }
  | { kind: "project-settings"; envKey: string; projectId: string }
  | { kind: "import-session"; envKey: string; projectId: string }
  | { kind: "new-worktree"; envKey: string; projectId: string }
  | {
      kind: "file";
      envKey: string;
      conversationId: string;
      path: string;
      rootId?: string;
      line?: number | null;
      /* closing the viewer returns to the search */
      fromSearch?: boolean;
    }
  | { kind: "project-search"; envKey: string; conversationId: string }
  | {
      kind: "archive";
      envKey: string;
      conversationId: string;
      title: string;
      hasWorktree: boolean;
    };

export function AppDialogs(props: {
  dialog: ShellDialog;
  index: WorkspaceIndex;
  onShow(dialog: ShellDialog): void;
  creator: ConversationCreator;
  onOpenChat(id: string): void;
  onClose(): void;
}): ReactElement | null {
  const { dialog } = props;

  if (dialog.kind === "none") {
    return null;
  }

  return (
    <Suspense
      fallback={
        dialog.kind === "file" ? (
          <FileViewerSkeleton path={dialog.path} onClose={props.onClose} />
        ) : null
      }
    >
      {dialog.kind === "new-project" && (
        <NewProjectDialog tab={dialog.tab} onClose={props.onClose} />
      )}
      {dialog.kind === "project-settings" && (
        <ProjectSettingsDialog
          envKey={dialog.envKey}
          project={props.index.project(dialog.envKey, dialog.projectId)}
          openChats={
            props.index.envs
              .find((env) => env.key === dialog.envKey)
              ?.chats?.filter((chat) => chat.project_id === dialog.projectId).length ?? 0
          }
          onClose={props.onClose}
        />
      )}
      {dialog.kind === "file" && (
        <FileViewerDialog
          envKey={dialog.envKey}
          conversationId={dialog.conversationId}
          path={dialog.path}
          rootId={dialog.rootId}
          line={dialog.line}
          onClose={() =>
            dialog.fromSearch
              ? props.onShow({
                  kind: "project-search",
                  envKey: dialog.envKey,
                  conversationId: dialog.conversationId,
                })
              : props.onClose()
          }
        />
      )}
      {dialog.kind === "project-search" && (
        <ProjectSearchDialog
          envKey={dialog.envKey}
          conversationId={dialog.conversationId}
          index={props.index}
          onOpenFile={(path, line, rootId) =>
            props.onShow({
              kind: "file",
              envKey: dialog.envKey,
              conversationId: dialog.conversationId,
              path,
              rootId,
              line,
              fromSearch: true,
            })
          }
          onClose={props.onClose}
        />
      )}
      {dialog.kind === "new-worktree" && (
        <NewWorktreeDialog
          envKey={dialog.envKey}
          projectId={dialog.projectId}
          projectName={props.index.project(dialog.envKey, dialog.projectId)?.name ?? "project"}
          onStart={(request) => {
            props.onClose();
            props.onOpenChat(props.creator.createOrReuse(request));
          }}
          onClose={props.onClose}
        />
      )}
      {dialog.kind === "archive" && <ArchiveDialog {...dialog} onClose={props.onClose} />}
      {dialog.kind === "import-session" && (
        <ImportSessionDialog
          envKey={dialog.envKey}
          project={props.index.project(dialog.envKey, dialog.projectId)}
          onClose={props.onClose}
        />
      )}
    </Suspense>
  );
}
