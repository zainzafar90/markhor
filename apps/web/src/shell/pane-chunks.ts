import type { DiffPaneProps } from "../git/diff-pane-props.ts";
import type { FileTreePaneProps } from "../file-tree/file-tree-pane-props.ts";
import type { FileViewerDialog as FileViewerDialogType } from "../files/file-viewer-dialog.tsx";
import type { PreviewPaneProps } from "../preview/preview-pane-props.ts";
import type { RightPane as RightPaneType } from "./right-pane.tsx";
import { PaneSheetFailure } from "./sheet/pane-sheet-fallback.tsx";
import { lazyWarm } from "../ui/lazy/lazy-warm.ts";

const fileViewer = lazyWarm<Parameters<typeof FileViewerDialogType>[0]>(
  () => import("../files/file-viewer-dialog.tsx").then((module) => module.FileViewerDialog),
  { label: "the file viewer" },
);
const fileTree = lazyWarm<FileTreePaneProps>(
  () => import("../file-tree/file-tree-pane.tsx").then((module) => module.FileTreePane),
  { label: "the file tree" },
);
const preview = lazyWarm<PreviewPaneProps>(
  () => import("../preview/preview-pane.tsx").then((module) => module.PreviewPane),
  { label: "the preview pane" },
);
const diff = lazyWarm<DiffPaneProps>(
  () => import("../git/diff-pane.tsx").then((module) => module.DiffPane),
  { label: "the diff pane" },
);

const rightPane = lazyWarm<Parameters<typeof RightPaneType>[0]>(
  () => import("./right-pane.tsx").then((module) => module.RightPane),
  { label: "the side panel", failure: PaneSheetFailure },
);

export const RightPane = rightPane.Pane;
export const FileViewerDialog = fileViewer.Pane;
export const FileTreePane = fileTree.Pane;
export const PreviewPane = preview.Pane;
export const DiffPane = diff.Pane;

function ignoreFailure(): void {
  /* lazy boundary reports real failures */
}

export function warmPane(id: string): void {
  rightPane.load().catch(ignoreFailure);

  if (id === "files") {
    fileTree.load().catch(ignoreFailure);
  } else if (id === "diff") {
    diff.load().catch(ignoreFailure);
  } else if (id === "preview") {
    preview.load().catch(ignoreFailure);
  }
}

export function warmFileViewer(): void {
  fileViewer.load().catch(ignoreFailure);
}

export function warmAllPanes(): Promise<unknown> {
  return Promise.all([
    rightPane.load(),
    fileViewer.load(),
    fileTree.load(),
    preview.load(),
    diff.load(),
  ]);
}
