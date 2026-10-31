import { useState, type ReactElement } from "react";

import { CloseIcon } from "../art/icon.tsx";
import { MAX_PER_CHAT, type TerminalInfo } from "../contract/workspace/terminal-contract.ts";

/* Close asks only when a program besides the shell is running */
export function TerminalTabStrip(props: {
  tabs: readonly TerminalInfo[];
  activeId: string | null;
  opening: boolean;
  onSelect(terminalId: string): void;
  onOpen(): void;
  isBusy(terminalId: string): Promise<boolean>;
  onClose(terminalId: string): void;
}): ReactElement {
  const [asking, setAsking] = useState<string | null>(null);
  const full = props.tabs.filter((tab) => tab.ended === null).length >= MAX_PER_CHAT;

  async function requestClose(terminalId: string): Promise<void> {
    if (await props.isBusy(terminalId)) {
      setAsking(terminalId);
      return;
    }

    props.onClose(terminalId);
  }

  return (
    <div className="terminal-tabs">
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
              {tab.ended === null ? `Shell ${index + 1}` : `Shell ${index + 1} (ended)`}
            </button>
            <button
              type="button"
              className="icon-button terminal-tab-close"
              aria-label={`Close shell ${index + 1}`}
              onClick={() => void requestClose(tab.terminal_id)}
            >
              <CloseIcon size={12} />
            </button>
          </span>
        ))}
        <button
          type="button"
          className="button small"
          disabled={props.opening || full}
          title={full ? `Up to ${MAX_PER_CHAT} terminals per chat` : undefined}
          onClick={props.onOpen}
        >
          + New
        </button>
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
