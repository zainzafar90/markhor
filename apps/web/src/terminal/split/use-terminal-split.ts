import { useState } from "react";

import { deviceStorage } from "../../settings/device-storage.ts";
import { useActionHotkey } from "../../shortcuts/use-action-hotkey.ts";
import { usePanelWidth } from "../../shell/use-shell-width.ts";
import { loadSplit, pickSplit, reconcileSplit, saveSplit } from "./terminal-split.ts";
import type { TerminalTabs } from "../use-terminal-tabs.ts";

export type TerminalSplit = {
  /* null on phone */
  splitId: string | null;
  canSplit: boolean;
  toggle(): void;
  closePane(terminalId: string): void;
};

export function useTerminalSplit(
  tabs: TerminalTabs,
  conversationId: string,
  hotkeyActive: boolean,
): TerminalSplit {
  const [chosen, setChosenState] = useState<string | null>(() =>
    loadSplit(deviceStorage(), conversationId),
  );
  const setChosen = (next: string | null): void => {
    setChosenState(next);
    saveSplit(deviceStorage(), conversationId, next);
  };
  const phone = usePanelWidth() === "phone";
  const shown = reconcileSplit(chosen, tabs.activeId, tabs.tabs);
  const splitId = phone ? null : shown;

  async function split(): Promise<void> {
    setChosen(await tabs.create());
  }

  const canSplit = !phone && tabs.activeId !== null;

  function toggle(): void {
    if (shown !== null) {
      setChosen(null);
      return;
    }

    const other = pickSplit(tabs.tabs, tabs.activeId);

    if (other !== null) {
      setChosen(other);
      return;
    }

    void split();
  }

  useActionHotkey("terminal.split", hotkeyActive && canSplit ? toggle : null);

  return {
    splitId,
    canSplit,
    toggle,
    closePane: (terminalId) => {
      if (terminalId === tabs.activeId && shown !== null) {
        tabs.select(shown);
      }

      setChosen(null);
    },
  };
}
