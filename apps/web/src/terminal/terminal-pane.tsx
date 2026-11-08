import { useEffect, useRef, useState, type ReactElement } from "react";

import "../styles/terminal.css";
import { PanelTabStrip } from "../shell/panel-tabs.tsx";
import { firstShellStep } from "./terminal-first-shell.ts";
import { endedLabel, OFF_COPY, TURN_ON_HELP } from "./terminal-copy.ts";
import { shellLabel } from "./terminal-shell-model.ts";
import { TerminalDevices } from "./terminal-devices.tsx";
import { TerminalSurface } from "./terminal-surface.tsx";
import { TerminalTabStrip } from "./terminal-tab-strip.tsx";
import { useTerminalTabs, type TerminalTabs } from "./use-terminal-tabs.ts";

function Notice(props: { children: string; alert?: boolean }): ReactElement {
  return (
    <p className="panel-muted terminal-state" role={props.alert ? "alert" : "status"}>
      {props.children}
    </p>
  );
}

/* ended shells keep their last output on screen */
function Body(props: {
  conversationId: string;
  tabs: TerminalTabs;
  kept: ReadonlySet<string>;
  onEnded(terminalId: string): void;
  onOpenPreview(url: string): void;
}): ReactElement {
  const { tabs } = props;
  const active = tabs.tabs.find((tab) => tab.terminal_id === tabs.activeId);

  if (tabs.list.isPending) {
    return <Notice>Reading terminals…</Notice>;
  }

  if (tabs.list.error) {
    return <Notice alert>{`Terminals unavailable: ${tabs.list.error.message}`}</Notice>;
  }

  if (!active) {
    return <Notice>Opening a shell…</Notice>;
  }

  if (active.ended !== null && !props.kept.has(active.terminal_id)) {
    return <Notice>{endedLabel(active.ended)}</Notice>;
  }

  return (
    <TerminalSurface
      key={active.terminal_id}
      conversationId={props.conversationId}
      label={shellLabel(tabs.tabs.indexOf(active), false)}
      terminalId={active.terminal_id}
      onGone={() => tabs.markGone(active)}
      onOff={tabs.refreshAccess}
      onEnded={() => props.onEnded(active.terminal_id)}
      onOpenPreview={props.onOpenPreview}
    />
  );
}

function Gate(props: { tabs: TerminalTabs; children: ReactElement }): ReactElement {
  const { access } = props.tabs;

  if (access.isPending) {
    return <Notice>Checking terminal access…</Notice>;
  }

  if (access.error) {
    return <Notice alert>{`Cannot check terminal access: ${access.error.message}`}</Notice>;
  }

  if (access.data.permission !== "allowed") {
    return (
      <div className="terminal-state">
        <p role="status">{OFF_COPY[access.data.permission]}</p>
        {access.data.permission === "device_off" && <p className="panel-muted">{TURN_ON_HELP}</p>}
      </div>
    );
  }

  return props.children;
}

/* like Claude: first view opens one shell */
function useFirstShell(tabs: TerminalTabs, shown: boolean): void {
  const decided = useRef(false);
  const ready = tabs.access.data?.permission === "allowed" && tabs.list.isSuccess;
  const listed = tabs.tabs.length;
  const { opening } = tabs;

  useEffect(() => {
    const step = firstShellStep({ shown, ready, listed, opening, decided: decided.current });

    if (step === "open" || step === "consume") {
      decided.current = true;
    }

    if (step === "open") {
      tabs.open();
    }
  }, [shown, ready, listed, opening, tabs]);
}

export function TerminalPane(props: {
  conversationId: string;
  hidden: boolean;
  folder: string | null;
  onOpenPreview(url: string): void;
}): ReactElement {
  const tabs = useTerminalTabs(props.conversationId);
  const allowed = tabs.access.data?.permission === "allowed";
  const [showDevices, setShowDevices] = useState(false);
  const [kept, setKept] = useState<ReadonlySet<string>>(new Set());
  const { list } = tabs;

  useFirstShell(tabs, !props.hidden);

  function onEnded(terminalId: string): void {
    setKept((was) => new Set(was).add(terminalId));
    void list.refetch();
  }

  return (
    <aside className="diff-pane terminal-pane" aria-label="Terminal" hidden={props.hidden}>
      <header className="session-panel-head">
        <PanelTabStrip />
      </header>
      <Gate tabs={tabs}>
        <>
          <TerminalTabStrip
            folder={props.folder}
            onShowDevices={() => setShowDevices(true)}
            tabs={tabs.tabs}
            activeId={tabs.activeId}
            opening={tabs.opening}
            onSelect={tabs.select}
            onOpen={tabs.open}
            isBusy={tabs.isBusy}
            onClose={tabs.close}
          />
          {tabs.notice && (
            <p className="terminal-note terminal-note-error" role="alert">
              {tabs.notice}
            </p>
          )}
          <Body
            conversationId={props.conversationId}
            tabs={tabs}
            kept={kept}
            onEnded={onEnded}
            onOpenPreview={props.onOpenPreview}
          />
        </>
      </Gate>
      {allowed && showDevices && tabs.access.data && (
        <TerminalDevices access={tabs.access.data} onClose={() => setShowDevices(false)} />
      )}
    </aside>
  );
}
