import { useState } from "react";

import { usePanelWidth } from "../../shell/use-shell-width.ts";
import { pickSplit, reconcileSplit } from "./terminal-split.ts";
import type { TerminalTabs } from "../use-terminal-tabs.ts";

export type TerminalSplit = {
  /* null on phone */
  splitId: string | null;
  canSplit: boolean;
  toggle(): void;
  closePane(terminalId: string): void;
};

export function useTerminalSplit(tabs: TerminalTabs): TerminalSplit {
  const [chosen, setChosen] = useState<string | null>(null);
  const phone = usePanelWidth() === "phone";
  const shown = reconcileSplit(chosen, tabs.activeId, tabs.tabs);
  const splitId = phone ? null : shown;

  async function split(): Promise<void> {
    setChosen(await tabs.create());
  }

  return {
    splitId,
    canSplit: !phone && tabs.activeId !== null,
    toggle: () => {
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
    },
    closePane: (terminalId) => {
      if (terminalId === tabs.activeId && shown !== null) {
        tabs.select(shown);
      }

      setChosen(null);
    },
  };
}
