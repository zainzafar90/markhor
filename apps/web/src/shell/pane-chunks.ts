import { createElement, lazy, useState, type ComponentType, type ReactElement } from "react";

import type { DiffPane as DiffPaneType } from "../git/diff-pane.tsx";
import type { FileTreePane as FileTreePaneType } from "../file-tree/file-tree-pane.tsx";
import type { FileViewerDialog as FileViewerDialogType } from "../files/file-viewer-dialog.tsx";
import type { PreviewPane as PreviewPaneType } from "../preview/preview-pane.tsx";
import { loadOnce } from "./load-once.ts";

type Pane<Props extends object> = {
  load(): Promise<{ default: ComponentType<Props> }>;
  Pane(props: Props): ReactElement;
};

/* loaded chunk skips lazy's first suspend */
function pane<Props extends object>(importer: () => Promise<ComponentType<Props>>): Pane<Props> {
  let ready: ComponentType<Props> | null = null;
  const load = loadOnce(() =>
    importer().then((component) => {
      ready = component;

      return { default: component };
    }),
  );
  const Lazy = lazy(load);

  /* keep first choice; avoid remount */
  function PaneView(props: Props): ReactElement {
    const [Chosen] = useState<ComponentType<Props>>(() => ready ?? Lazy);

    return createElement(Chosen, props);
  }

  return { load, Pane: PaneView };
}

const fileViewer = pane<Parameters<typeof FileViewerDialogType>[0]>(() =>
  import("../files/file-viewer-dialog.tsx").then((module) => module.FileViewerDialog),
);
const fileTree = pane<Parameters<typeof FileTreePaneType>[0]>(() =>
  import("../file-tree/file-tree-pane.tsx").then((module) => module.FileTreePane),
);
const preview = pane<Parameters<typeof PreviewPaneType>[0]>(() =>
  import("../preview/preview-pane.tsx").then((module) => module.PreviewPane),
);
const diff = pane<Parameters<typeof DiffPaneType>[0]>(() =>
  import("../git/diff-pane.tsx").then((module) => module.DiffPane),
);

export const FileViewerDialog = fileViewer.Pane;
export const FileTreePane = fileTree.Pane;
export const PreviewPane = preview.Pane;
export const DiffPane = diff.Pane;

function ignoreFailure(): void {
  /* lazy boundary reports real failures */
}

export function warmPane(id: string): void {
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
  return Promise.all([fileViewer.load(), fileTree.load(), preview.load(), diff.load()]);
}
