export type PanelTabId = "panel" | "files" | "diff" | "terminal" | "preview" | "canvas";

type TabSpec = { id: PanelTabId; label: string };

export const TAB_ORDER: readonly TabSpec[] = [
  { id: "panel", label: "Details" },
  { id: "terminal", label: "Terminal" },
  { id: "diff", label: "Diff" },
  { id: "preview", label: "Preview" },
  { id: "files", label: "Files" },
];

const CANVAS_TAB: TabSpec = { id: "canvas", label: "Canvas" };

/* Canvas follows Preview when a board exists */
export function tabsFor(canvas: boolean): readonly TabSpec[] {
  if (!canvas) {
    return TAB_ORDER;
  }

  const at = TAB_ORDER.findIndex((tab) => tab.id === "preview") + 1;

  return [...TAB_ORDER.slice(0, at), CANVAS_TAB, ...TAB_ORDER.slice(at)];
}

export function arrowStep(key: string): 1 | -1 | null {
  if (key === "ArrowRight") {
    return 1;
  }

  return key === "ArrowLeft" ? -1 : null;
}

/* arrows wrap around the strip */
export function neighborTab(
  current: PanelTabId,
  step: 1 | -1,
  order: readonly TabSpec[] = TAB_ORDER,
): PanelTabId {
  const at = order.findIndex((tab) => tab.id === current);
  const next = order[(at + step + order.length) % order.length];

  return next?.id ?? current;
}
