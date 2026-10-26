import { useState, type ComponentType } from "react";

import type { FileEditorPanelProps } from "./file-editor-panel.tsx";

export type Launch = {
  Panel: ComponentType<FileEditorPanelProps>;
  /* the viewer's scroll when Edit was pressed */
  scroll: number;
};

export type EditorLaunch = {
  launch: Launch | null;
  loading: boolean;
  start(scroll: number): Promise<void>;
  stop(): void;
};

/* load before mounting; Suspense holds fallbacks 300 ms */
async function loadPanel(): Promise<ComponentType<FileEditorPanelProps>> {
  return (await import("./file-editor-panel.tsx")).FileEditorPanel;
}

export function useEditorLaunch(onProblem: (message: string) => void): EditorLaunch {
  const [launch, setLaunch] = useState<Launch | null>(null);
  const [loading, setLoading] = useState(false);

  async function start(scroll: number): Promise<void> {
    setLoading(true);

    try {
      setLaunch({ Panel: await loadPanel(), scroll });
    } catch (error) {
      onProblem(`Could not load the editor: ${error instanceof Error ? error.message : error}`);
    } finally {
      setLoading(false);
    }
  }

  return { launch, loading, start, stop: () => setLaunch(null) };
}
