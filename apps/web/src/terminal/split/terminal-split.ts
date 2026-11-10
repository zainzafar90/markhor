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
