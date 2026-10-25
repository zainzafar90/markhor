import { lazy, Suspense, type ReactElement } from "react";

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
const FileViewerDialog = lazy(() =>
  import("../files/file-viewer-dialog.tsx").then((module) => ({
    default: module.FileViewerDialog,
  })),
);
const ImportSessionDialog = lazy(() =>
  import("../import/import-session-dialog.tsx").then((module) => ({
    default: module.ImportSessionDialog,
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
  | { kind: "file"; envKey: string; conversationId: string; path: string }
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
  onClose(): void;
}): ReactElement | null {
  const { dialog } = props;

  if (dialog.kind === "none") {
    return null;
  }

  return (
    <Suspense fallback={null}>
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
