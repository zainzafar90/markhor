import { useState } from "react";

import { rememberClosed, takeClosed, type ClosedPane } from "./closed-panes/closed-panes.ts";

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
import { askToLeave } from "../file-editor/file-editor-leave.ts";
import { useActionHotkey } from "../shortcuts/use-action-hotkey.ts";
import { usePanelTabHotkeys } from "./panel-tabs/use-panel-tab-hotkeys.ts";
import type { PanelWidth } from "./use-shell-width.ts";

const STORAGE_KEYS: Record<keyof PanelMemory, string> = {
  wide: "markhor.session-panel",
  medium: "markhor.session-panel.medium",
};

/* storage can throw in private windows */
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
  toggleTab(tab: PanelTab): void;
  closeTab(tab: PanelTab): void;
  close(): void;
  canReopen: boolean;
  reopenClosed(): void;
};

export function usePanelState(width: PanelWidth): PanelControls {
  const [state, setState] = useState(readState);
  const [closed, setClosed] = useState<readonly ClosedPane[]>([]);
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

  const pane = paneAt(seen, width);
  const forget = (gone: ClosedPane): void => setClosed(rememberClosed(closed, gone));

  function reopenClosed(): void {
    const back = takeClosed(closed);

    if (back === null) {
      return;
    }

    setClosed(back.rest);

    if (back.pane !== "panel") {
      apply({ open: back.pane });
    } else if (pane === "closed") {
      apply("toggle");
    }
  }

  /* a phone has no keyboard column to toggle */
  useActionHotkey("panel.details", width === "phone" ? null : () => apply("toggle"));
  useActionHotkey("panel.reopen", closed.length === 0 ? null : reopenClosed);

  const openTab = (tab: PanelTab): void => apply({ open: tab });
  const closeTab = (tab: PanelTab): void => {
    forget(tab);
    apply({ close: tab });
  };
  const toggleNow = (tab: PanelTab): void => (pane === tab ? closeTab(tab) : openTab(tab));
  const toggleTab = (tab: PanelTab): void => {
    if (pane === "files") {
      void askToLeave().then((leave) => leave && toggleNow(tab));
    } else {
      toggleNow(tab);
    }
  };

  usePanelTabHotkeys(width === "phone" ? null : toggleTab);

  return {
    pane,
    togglePanel: () => apply("toggle"),
    openTab,
    toggleTab,
    closeTab,
    close: () => {
      if (pane !== "closed") {
        forget(pane);
      }

      apply("close");
    },
    canReopen: closed.length > 0,
    reopenClosed,
  };
}
