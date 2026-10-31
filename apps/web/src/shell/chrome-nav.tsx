import type { ReactElement, ReactNode } from "react";

import { Icon } from "../art/icon.tsx";
import type { ActionId } from "../shortcuts/shortcut-actions.ts";
import { useShortcutHint } from "../shortcuts/use-shortcut-hint.ts";
import { Tooltip } from "../ui/tooltip.tsx";
import {
  canGoBack,
  canGoForward,
  goBack,
  goForward,
  useHistoryPosition,
} from "./history-position.ts";
import { sendShellCommand } from "./shell-commands.ts";

function NavButton(props: {
  label: string;
  action: ActionId;
  disabled?: boolean;
  onClick(): void;
  children: ReactNode;
}): ReactElement {
  const hint = useShortcutHint(props.action);

  return (
    <Tooltip label={props.label} keycap={hint?.cap}>
      <button
        type="button"
        className="chrome-button"
        aria-label={props.label}
        aria-keyshortcuts={hint?.aria}
        disabled={props.disabled}
        onClick={props.onClick}
      >
        {props.children}
      </button>
    </Tooltip>
  );
}

/* back, forward and the sidebar, beside the window controls */
export function ChromeNav(): ReactElement {
  const position = useHistoryPosition();

  return (
    <div className="chrome-nav" role="toolbar" aria-label="Navigation">
      <NavButton
        label="Back"
        action="nav.back"
        disabled={!canGoBack(position)}
        onClick={goBack}
      >
        <Icon size={16}>
          <path d="M15 5l-7 7 7 7" />
        </Icon>
      </NavButton>
      <NavButton
        label="Forward"
        action="nav.forward"
        disabled={!canGoForward(position)}
        onClick={goForward}
      >
        <Icon size={16}>
          <path d="M9 5l7 7-7 7" />
        </Icon>
      </NavButton>
      <NavButton
        label="Toggle sidebar"
        action="sidebar.toggle"
        onClick={() => sendShellCommand("toggle-sidebar")}
      >
        <Icon size={16}>
          <rect x="3.5" y="4.5" width="17" height="15" rx="3" />
          <path d="M9.5 4.5v15" />
        </Icon>
      </NavButton>
    </div>
  );
}
