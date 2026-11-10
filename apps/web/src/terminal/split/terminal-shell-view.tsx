import type { ReactElement } from "react";

import type { TerminalInfo } from "../../contract/workspace/terminal-contract.ts";
import { endedLabel } from "../terminal-copy.ts";
import { shellLabel } from "../terminal-shell-model.ts";
import { TerminalSurface } from "../terminal-surface.tsx";
import type { TerminalTabs } from "../use-terminal-tabs.ts";

/* ended shells keep their last output on screen */
export function TerminalShellView(props: {
  conversationId: string;
  tabs: TerminalTabs;
  info: TerminalInfo;
  kept: ReadonlySet<string>;
  onEnded(terminalId: string): void;
  onOpenPreview(url: string): void;
}): ReactElement {
  const { tabs, info } = props;

  if (info.ended !== null && !props.kept.has(info.terminal_id)) {
    return (
      <p className="panel-muted terminal-state" role="status">
        {endedLabel(info.ended)}
      </p>
    );
  }

  return (
    <TerminalSurface
      key={info.terminal_id}
      conversationId={props.conversationId}
      label={shellLabel(tabs.tabs.indexOf(info), false)}
      terminalId={info.terminal_id}
      onGone={() => tabs.markGone(info)}
      onOff={tabs.refreshAccess}
      onEnded={() => props.onEnded(info.terminal_id)}
      onOpenPreview={props.onOpenPreview}
    />
  );
}
