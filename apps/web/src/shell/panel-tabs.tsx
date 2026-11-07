import { createContext, useContext, type ReactElement } from "react";

import { warmPane } from "./pane-chunks.ts";
import type { PanelTab, RightPane } from "./panel-memory.ts";
import "../styles/panel-tabs.css";

export type PanelTabId = "panel" | Extract<PanelTab, "files" | "diff" | "terminal" | "preview">;

export type PanelTabs = { pane: RightPane; select(id: PanelTabId): void };

export const PanelTabsContext = createContext<PanelTabs | null>(null);

const TABS: readonly { id: PanelTabId; label: string }[] = [
  { id: "panel", label: "Details" },
  { id: "files", label: "Files" },
  { id: "diff", label: "Diff" },
  { id: "terminal", label: "Terminal" },
  { id: "preview", label: "Preview" },
];

export function PanelTabStrip(): ReactElement | null {
  const tabs = useContext(PanelTabsContext);

  if (tabs === null) {
    return null;
  }

  return (
    <div className="panel-tabs" role="tablist" aria-label="Panel">
      {TABS.map((tab) => (
        <button
          key={tab.id}
          type="button"
          role="tab"
          className="panel-tab"
          aria-selected={tabs.pane === tab.id}
          onPointerEnter={() => warmPane(tab.id)}
          onFocus={() => warmPane(tab.id)}
          onClick={() => tabs.select(tab.id)}
        >
          {tab.label}
        </button>
      ))}
    </div>
  );
}
