import type { PanelTab } from "../panel-memory.ts";

export type ClosedPane = "panel" | PanelTab;

/* newest first; one entry per pane, so bounded */
export function rememberClosed(
  closed: readonly ClosedPane[],
  pane: ClosedPane,
): readonly ClosedPane[] {
  return [pane, ...closed.filter((each) => each !== pane)];
}

export function takeClosed(
  closed: readonly ClosedPane[],
): { pane: ClosedPane; rest: readonly ClosedPane[] } | null {
  const [pane, ...rest] = closed;

  return pane === undefined ? null : { pane, rest };
}
