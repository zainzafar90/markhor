import type { LabelWrite } from "./bench-gates-activity.ts";

type LabelProbe = { labels: LabelWrite[]; shown: string; stop: () => void };

declare global {
  interface Window {
    markhorActivity?: LabelProbe;
    markhorRenders?: Record<string, number>;
  }
}

export function armLabelProbe(): void {
  window.markhorActivity?.stop();

  const observer = new MutationObserver(() => {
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
  });
  const state: LabelProbe = { labels: [], shown: "", stop: () => observer.disconnect() };

  window.markhorActivity = state;
  observer.observe(document.body, { subtree: true, childList: true, characterData: true });
}

type PassReading = {
  labels: LabelWrite[];
  renders: Record<string, number>;
  longTasks: { start: number; duration: number }[];
  toolEvents: { type: string; at: number }[];
};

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
