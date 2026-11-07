export type PanelTabId = "panel" | "files" | "diff" | "terminal" | "preview";

export const TAB_ORDER: readonly { id: PanelTabId; label: string }[] = [
  { id: "panel", label: "Details" },
  { id: "terminal", label: "Terminal" },
  { id: "diff", label: "Diff" },
  { id: "preview", label: "Preview" },
  { id: "files", label: "Files" },
];

export function arrowStep(key: string): 1 | -1 | null {
  if (key === "ArrowRight") {
    return 1;
  }

  return key === "ArrowLeft" ? -1 : null;
}

/* arrows wrap around the strip */
export function neighborTab(current: PanelTabId, step: 1 | -1): PanelTabId {
  const at = TAB_ORDER.findIndex((tab) => tab.id === current);
  const next = TAB_ORDER[(at + step + TAB_ORDER.length) % TAB_ORDER.length];

  return next?.id ?? current;
}
