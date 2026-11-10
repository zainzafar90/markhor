import type { ReactElement } from "react";

import { CloseIcon } from "../../art/icon.tsx";
import { shellLabel } from "../terminal-shell-model.ts";
import { TerminalShellView } from "./terminal-shell-view.tsx";
import type { TerminalTabs } from "../use-terminal-tabs.ts";

type ShellProps = {
  conversationId: string;
  tabs: TerminalTabs;
  kept: ReadonlySet<string>;
  onEnded(terminalId: string): void;
  onOpenPreview(url: string): void;
};

/* ring is :focus-within */
export function TerminalSplitPanes(
  props: ShellProps & { activeId: string; splitId: string | null; onClosePane(id: string): void },
): ReactElement {
  const ids = props.splitId === null ? [props.activeId] : [props.activeId, props.splitId];

  return (
    <div className="terminal-panes" data-split={props.splitId !== null}>
      {ids.map((id) => {
        const index = props.tabs.tabs.findIndex((tab) => tab.terminal_id === id);
        const info = props.tabs.tabs[index];

        return (
          <div key={id} className="terminal-split-pane">
            {props.splitId !== null && (
              <div className="terminal-pane-head">
                <span>{shellLabel(index, false)}</span>
                <button
                  type="button"
                  className="icon-button"
                  aria-label="Close pane"
                  onClick={() => props.onClosePane(id)}
                >
                  <CloseIcon size={12} />
                </button>
              </div>
            )}
            {info && <TerminalShellView {...props} info={info} />}
          </div>
        );
      })}
    </div>
  );
}
