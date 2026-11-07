import { createContext, useContext, type KeyboardEvent, type ReactElement } from "react";

import { FolderIcon } from "../art/icon.tsx";
import { DetailsIcon, DiffIcon, GlobeIcon, TerminalIcon } from "../art/panel-icons.tsx";
import { Tooltip } from "../ui/tooltip.tsx";
import { warmPane } from "./pane-chunks.ts";
import { arrowStep, neighborTab, TAB_ORDER, type PanelTabId } from "./panel-tab-model.ts";
import type { RightPane } from "./panel-memory.ts";
import "../styles/panel-tabs.css";

export type { PanelTabId };

export type PanelTabs = { pane: RightPane; select(id: PanelTabId): void };

export const PanelTabsContext = createContext<PanelTabs | null>(null);

const ICONS: Record<PanelTabId, () => ReactElement> = {
  panel: () => <DetailsIcon />,
  terminal: () => <TerminalIcon />,
  diff: () => <DiffIcon />,
  preview: () => <GlobeIcon />,
  files: () => <FolderIcon />,
};

export function PanelTabStrip(): ReactElement | null {
  const tabs = useContext(PanelTabsContext);

  if (tabs === null) {
    return null;
  }

  function onKeyDown(event: KeyboardEvent<HTMLButtonElement>, id: PanelTabId): void {
    const step = arrowStep(event.key);

    if (step === null || tabs === null) {
      return;
    }

    event.preventDefault();

    const next = neighborTab(id, step);

    tabs.select(next);
    document.getElementById(`panel-tab-${next}`)?.focus();
  }

  return (
    <div className="panel-tabs" role="tablist" aria-label="Panel">
      {TAB_ORDER.map((tab) => (
        <Tooltip key={tab.id} label={tab.label} prefer="below">
          <button
            id={`panel-tab-${tab.id}`}
            type="button"
            role="tab"
            className="panel-tab"
            aria-label={tab.label}
            aria-selected={tabs.pane === tab.id}
            onPointerEnter={() => warmPane(tab.id)}
            onFocus={() => warmPane(tab.id)}
            onClick={() => tabs.select(tab.id)}
            onKeyDown={(event) => onKeyDown(event, tab.id)}
          >
            {ICONS[tab.id]()}
          </button>
        </Tooltip>
      ))}
    </div>
  );
}
