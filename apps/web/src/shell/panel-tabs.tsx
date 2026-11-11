import {
  createContext,
  useContext,
  useId,
  useLayoutEffect,
  useRef,
  type KeyboardEvent,
  type ReactElement,
} from "react";

import { FolderIcon } from "../art/icon.tsx";
import { DetailsIcon, DiffIcon, GlobeIcon, TerminalIcon } from "../art/panel-icons.tsx";
import { useAnyEditorDirty } from "../file-editor/use-file-dirty.ts";
import { Tooltip } from "../ui/tooltip.tsx";
import { warmPane } from "./pane-chunks.ts";
import { createFocusRequest, requestFocus, takeFocus } from "./panel-tab-focus.ts";
import { arrowStep, neighborTab, TAB_ORDER, type PanelTabId } from "./panel-tab-model.ts";
import type { RightPane } from "./panel-memory.ts";
import "../styles/panel-tabs.css";

export type { PanelTabId };

type PanelTabs = { pane: RightPane; select(id: PanelTabId): void; close(): void };

export const PanelTabsContext = createContext<PanelTabs | null>(null);

const ICONS: Record<PanelTabId, () => ReactElement> = {
  panel: () => <DetailsIcon size={20} />,
  terminal: () => <TerminalIcon size={20} />,
  diff: () => <DiffIcon size={20} />,
  preview: () => <GlobeIcon size={20} />,
  files: () => <FolderIcon size={20} />,
};

/* one request, taken by the visible strip */
const focusRequest = createFocusRequest();

export function PanelTabStrip(): ReactElement | null {
  const tabs = useContext(PanelTabsContext);
  const scope = useId();
  const buttons = useRef(new Map<string, HTMLButtonElement>());
  const pane = tabs?.pane ?? null;
  const unsaved = useAnyEditorDirty();

  useLayoutEffect(() => {
    const button = pane === null ? undefined : buttons.current.get(pane);

    const visible = button !== undefined && button.getClientRects().length > 0;

    if (pane !== null && takeFocus(focusRequest, pane, visible)) {
      button?.focus();
    }
  }, [pane]);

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

    requestFocus(focusRequest, next);
    tabs.select(next);
  }

  return (
    <div className="panel-tabs" role="tablist" aria-label="Panel">
      {TAB_ORDER.map((tab) => (
        <Tooltip key={tab.id} label={tab.label} prefer="below">
          <button
            id={`panel-tab-${scope}-${tab.id}`}
            ref={(node) => {
              if (node) {
                buttons.current.set(tab.id, node);
              } else {
                buttons.current.delete(tab.id);
              }
            }}
            type="button"
            role="tab"
            className="panel-tab"
            aria-label={tab.id === "files" && unsaved ? `${tab.label}, unsaved changes` : tab.label}
            aria-selected={tabs.pane === tab.id}
            onPointerEnter={() => warmPane(tab.id)}
            onFocus={() => warmPane(tab.id)}
            onClick={() => tabs.select(tab.id)}
            onKeyDown={(event) => onKeyDown(event, tab.id)}
          >
            {ICONS[tab.id]()}
            {tab.id === "files" && unsaved && <span className="panel-tab-dot" aria-hidden="true" />}
          </button>
        </Tooltip>
      ))}
    </div>
  );
}
