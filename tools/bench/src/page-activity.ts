import type { LabelWrite } from "./bench-gates-activity.ts";

declare global {
  interface Window {
    markhorActivity?: { labels: LabelWrite[]; shown: string };
    markhorRenders?: Record<string, number>;
  }
}

/* in page: records each label change and the paint after it */
export function armLabelProbe(): void {
  const state: { labels: LabelWrite[]; shown: string } = { labels: [], shown: "" };

  window.markhorActivity = state;
  new MutationObserver(() => {
    const text = document.querySelector(".activity-label")?.textContent ?? "";

    if (text === "" || state.shown === text) {
      return;
    }

    state.shown = text;

    const write: LabelWrite = { text, at: performance.now(), paintAt: null };

    state.labels.push(write);
    void window.markhorBench?.paint().then(({ end }) => {
      write.paintAt = end;
    });
  }).observe(document.body, { subtree: true, childList: true, characterData: true });
}

export type PassReading = {
  labels: LabelWrite[];
  renders: Record<string, number>;
  longTasks: { start: number; duration: number }[];
  toolEvents: { type: string; at: number }[];
};

/* in page: clears every counter for a fresh window */
export function resetCounters(): void {
  window.markhorRenders = {};
  window.markhorBench?.reset();

  if (window.markhorActivity) {
    window.markhorActivity.labels.length = 0;
  }
}

export function readCounters(): PassReading {
  return {
    labels: window.markhorActivity?.labels.map((label) => ({ ...label })) ?? [],
    renders: { ...window.markhorRenders },
    longTasks: window.markhorBench?.longTasks.slice() ?? [],
    toolEvents: window.markhorBench?.toolEvents.slice() ?? [],
  };
}
