import { useState } from "react";

import {
  DEFAULT_MEMORY,
  nextPanelState,
  paneAt,
  seenAt,
  type PanelAction,
  type PanelMemory,
  type PanelTab,
  type PanelState,
  type RightPane,
} from "./panel-memory.ts";
import { useActionHotkey } from "../shortcuts/use-action-hotkey.ts";
import type { PanelWidth } from "./use-shell-width.ts";

const STORAGE_KEYS: Record<keyof PanelMemory, string> = {
  wide: "markhor.session-panel",
  medium: "markhor.session-panel.medium",
};

/* storage can throw in private windows; it's a convenience */
function readOpen(width: keyof PanelMemory): boolean {
  try {
    const saved = window.localStorage.getItem(STORAGE_KEYS[width]);

    return saved === null ? DEFAULT_MEMORY[width] : saved === "open";
  } catch {
    return DEFAULT_MEMORY[width];
  }
}

function writeOpen(width: keyof PanelMemory, open: boolean): void {
  try {
    window.localStorage.setItem(STORAGE_KEYS[width], open ? "open" : "closed");
  } catch (error) {
    console.warn("markhor: session panel state not saved", error);
  }
}

function readState(): PanelState {
  return { memory: { wide: readOpen("wide"), medium: readOpen("medium") }, moment: null };
}

export type PanelControls = {
  pane: RightPane;
  togglePanel(): void;
  openTab(tab: PanelTab): void;
  closeTab(tab: PanelTab): void;
  close(): void;
};

export function usePanelState(width: PanelWidth): PanelControls {
  const [state, setState] = useState(readState);
  const seen = seenAt(state, width);

  if (seen !== state) {
    setState(seen);
  }

  const apply = (action: PanelAction): void => {
    const next = nextPanelState(seen, width, action);

    if (width !== "phone" && next.memory[width] !== seen.memory[width]) {
      writeOpen(width, next.memory[width]);
    }

    setState(next);
  };

  /* a phone has no keyboard column to toggle */
  useActionHotkey("panel.details", width === "phone" ? null : () => apply("toggle"));

  return {
    pane: paneAt(seen, width),
    togglePanel: () => apply("toggle"),
    openTab: (tab) => apply({ open: tab }),
    closeTab: (tab) => apply({ close: tab }),
    close: () => apply("close"),
  };
}
