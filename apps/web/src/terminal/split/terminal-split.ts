import type { TerminalInfo } from "../../contract/workspace/terminal-contract.ts";

/* first live other shell */
export function pickSplit(tabs: readonly TerminalInfo[], activeId: string | null): string | null {
  const other = tabs.find((tab) => tab.terminal_id !== activeId && tab.ended === null);

  return other?.terminal_id ?? null;
}

/* closed or duplicate falls to one */
export function reconcileSplit(
  splitId: string | null,
  activeId: string | null,
  tabs: readonly TerminalInfo[],
): string | null {
  if (splitId === null || splitId === activeId) {
    return null;
  }

  return tabs.some((tab) => tab.terminal_id === splitId) ? splitId : null;
}

/* cached tabs alone never consume a restore */
export function restoreStep(
  fetched: boolean,
  splitId: string | null,
  activeId: string | null,
  tabs: readonly TerminalInfo[],
): { consumed: boolean; primary: string | null } {
  if (!fetched || tabs.length === 0) {
    return { consumed: false, primary: null };
  }

  return { consumed: true, primary: restorePrimary(splitId, activeId, tabs) };
}

/* restored split needs another primary */
export function restorePrimary(
  splitId: string | null,
  activeId: string | null,
  tabs: readonly TerminalInfo[],
): string | null {
  if (
    splitId === null ||
    splitId !== activeId ||
    !tabs.some((tab) => tab.terminal_id === splitId)
  ) {
    return null;
  }

  return pickSplit(tabs, splitId);
}

/* held key must not toggle again */
export function isFreshPress(event: Pick<KeyboardEvent, "repeat">): boolean {
  return !event.repeat;
}

const SPLIT_KEY = "markhor.terminal.split.";

type SplitStorage = {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
};

/* null: storage blocked or nothing saved */
export function loadSplit(storage: SplitStorage | null, conversationId: string): string | null {
  try {
    const saved = storage?.getItem(SPLIT_KEY + conversationId);

    return saved === null || saved === undefined || saved === "" ? null : saved;
  } catch {
    return null;
  }
}

export function saveSplit(
  storage: SplitStorage | null,
  conversationId: string,
  splitId: string | null,
): void {
  try {
    if (splitId === null) {
      storage?.removeItem(SPLIT_KEY + conversationId);
    } else {
      storage?.setItem(SPLIT_KEY + conversationId, splitId);
    }
  } catch (error) {
    console.warn("markhor: terminal split not saved", error);
  }
}

/* false while a prior run is still pending */
export async function runOnce(
  flag: { current: boolean },
  task: () => Promise<void>,
): Promise<boolean> {
  if (flag.current) {
    return false;
  }

  flag.current = true;

  try {
    await task();
  } finally {
    flag.current = false;
  }

  return true;
}
