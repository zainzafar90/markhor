import { useRef, useState, type ReactElement } from "react";

import { CloseIcon, DotsIcon } from "../art/icon.tsx";
import { PlusIcon, SplitIcon } from "../art/panel-icons.tsx";
import { MAX_PER_CHAT, type TerminalInfo } from "../contract/workspace/terminal-contract.ts";
import { Menu } from "../ui/menu.tsx";
import { Tooltip } from "../ui/tooltip.tsx";
import { shellLabel } from "./terminal-shell-model.ts";

/* Close asks only if a non-shell program runs */
export function TerminalTabStrip(props: {
  folder: string | null;
  tabs: readonly TerminalInfo[];
  activeId: string | null;
  opening: boolean;
  onSelect(terminalId: string): void;
  onOpen(): void;
  isBusy(terminalId: string): Promise<boolean>;
  onClose(terminalId: string): void;
  onShowDevices(): void;
  canSplit: boolean;
  splitPending: boolean;
  splitting: boolean;
  onSplit(): void;
}): ReactElement {
  const [asking, setAsking] = useState<string | null>(null);
  const [menuOpen, setMenuOpen] = useState(false);
  const menuTrigger = useRef<HTMLButtonElement>(null);
  const full = props.tabs.filter((tab) => tab.ended === null).length >= MAX_PER_CHAT;
  const active = props.activeId ?? "";
  const newLabel = full ? `Up to ${MAX_PER_CHAT} terminals per chat` : "New shell";

  async function requestClose(terminalId: string): Promise<void> {
    if (await props.isBusy(terminalId)) {
      setAsking(terminalId);
      return;
    }

    props.onClose(terminalId);
  }

  return (
    <div className="terminal-tabs">
      <div className="terminal-head">
        <span className="terminal-title">Terminal</span>
        {props.folder && <span className="terminal-folder">{props.folder}</span>}
        {props.tabs.length > 1 && (
          <div role="tablist" aria-label="Terminals" className="terminal-tablist">
            {props.tabs.map((tab, index) => (
              <span key={tab.terminal_id} className="terminal-tab">
                <button
                  type="button"
                  role="tab"
                  aria-selected={tab.terminal_id === props.activeId}
                  className="terminal-tab-button"
                  onClick={() => props.onSelect(tab.terminal_id)}
                >
                  {shellLabel(index, tab.ended !== null)}
                </button>
                <button
                  type="button"
                  className="terminal-tab-close"
                  aria-label={`Close shell ${index + 1}`}
                  onClick={() => void requestClose(tab.terminal_id)}
                >
                  <CloseIcon size={12} />
                </button>
              </span>
            ))}
          </div>
        )}
        <Tooltip label={newLabel} prefer="below">
          <button
            type="button"
            className="icon-button"
            aria-label="New shell"
            disabled={props.opening || full}
            onClick={props.onOpen}
          >
            <PlusIcon size={16} />
          </button>
        </Tooltip>
        {props.canSplit && (
          <Tooltip
            label={props.splitting ? "Back to one pane" : "Split side by side"}
            prefer="below"
          >
            <button
              type="button"
              className="icon-button terminal-split-button"
              aria-label={props.splitting ? "Unsplit terminal" : "Split terminal"}
              aria-pressed={props.splitting}
              disabled={props.splitPending}
              onClick={props.onSplit}
            >
              <SplitIcon size={16} />
            </button>
          </Tooltip>
        )}
        <span className="terminal-spacer" />
        <Tooltip label="More" prefer="below">
          <button
            ref={menuTrigger}
            type="button"
            className="icon-button terminal-more"
            aria-label="Terminal menu"
            aria-haspopup="menu"
            aria-expanded={menuOpen}
            onClick={() => setMenuOpen(true)}
          >
            <DotsIcon size={16} />
          </button>
        </Tooltip>
        {menuOpen && (
          <Menu
            label="Terminal menu"
            anchor={menuTrigger}
            items={[
              ...(props.activeId === null
                ? []
                : [
                    {
                      id: "close",
                      label: "Close this shell",
                      run: () => void requestClose(active),
                    },
                  ]),
              {
                id: "devices",
                label: "Devices that may use terminals",
                run: props.onShowDevices,
              },
            ]}
            onClose={(refocus) => {
              setMenuOpen(false);

              if (refocus) {
                menuTrigger.current?.focus();
              }
            }}
          />
        )}
      </div>
      {asking !== null && (
        <div className="terminal-confirm" role="alertdialog" aria-label="End running program">
          <span>A program is still running in this shell. End it?</span>
          <button
            type="button"
            className="button small"
            onClick={() => {
              props.onClose(asking);
              setAsking(null);
            }}
          >
            End it
          </button>
          <button type="button" className="button small quiet" onClick={() => setAsking(null)}>
            Keep it
          </button>
        </div>
      )}
    </div>
  );
}
