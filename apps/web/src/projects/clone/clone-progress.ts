import { useSyncExternalStore } from "react";

import type { CloneProgressFrame } from "../../contract/workspace/clone/clone-progress-contract.ts";

let latest: CloneProgressFrame | null = null;
const listeners = new Set<() => void>();

export const cloneProgress = {
  apply(frame: CloneProgressFrame): void {
    latest = frame;
    listeners.forEach((listener) => listener());
  },
  subscribe(listener: () => void): () => void {
    listeners.add(listener);

    return () => listeners.delete(listener);
  },
  latest: (): CloneProgressFrame | null => latest,
};

export function progressLabel(frame: CloneProgressFrame | null, projectId: string): string {
  if (frame === null || frame.project_id !== projectId) {
    return "";
  }

  const phase = frame.phase.slice(0, 40);

  return frame.percent === null ? phase : `${phase} ${Math.min(frame.percent, 100)}%`;
}

export function useCloneProgressLabel(projectId: string): string {
  const frame = useSyncExternalStore(cloneProgress.subscribe, cloneProgress.latest);

  return progressLabel(frame, projectId);
}
