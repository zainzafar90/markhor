import { useEffect, useRef, useState } from "react";

import { deviceStorage } from "../../settings/device-storage.ts";
import { useActionHotkey } from "../../shortcuts/use-action-hotkey.ts";
import { usePanelWidth } from "../../shell/use-shell-width.ts";
import {
  isFreshPress,
  loadSplit,
  pickSplit,
  reconcileSplit,
  restoreStep,
  runOnce,
  saveSplit,
} from "./terminal-split.ts";
import type { TerminalTabs } from "../use-terminal-tabs.ts";

export type TerminalSplit = {
  /* null on phone */
  splitId: string | null;
  canSplit: boolean;
  pending: boolean;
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

  const restored = useRef(false);
  const { select } = tabs;

  const fetched = tabs.list.isFetchedAfterMount && !tabs.list.isError;

  useEffect(() => {
    if (restored.current) {
      return;
    }

    const step = restoreStep(fetched, chosen, tabs.activeId, tabs.tabs);

    restored.current = step.consumed;

    if (step.primary !== null) {
      select(step.primary);
    }
  }, [fetched, chosen, tabs.activeId, tabs.tabs, select]);

  const creating = useRef(false);
  const [pending, setPending] = useState(false);

  function split(): void {
    void runOnce(creating, async () => {
      setPending(true);

      try {
        setChosen(await tabs.create());
      } finally {
        setPending(false);
      }
    });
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

    split();
  }

  useActionHotkey("terminal.split", hotkeyActive && canSplit ? toggle : null, {
    guard: isFreshPress,
  });

  return {
    splitId,
    canSplit,
    pending,
    toggle,
    closePane: (terminalId) => {
      if (terminalId === tabs.activeId && shown !== null) {
        tabs.select(shown);
      }

      setChosen(null);
    },
  };
}
