import { useState, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { AgentCliView } from "../contract/agent/agent-cli-contract.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { accountLine, type TerminalAnswer } from "./agent-card-model.ts";
import { AgentActions } from "./agent-actions.tsx";
import { AgentDetails } from "./agent-details.tsx";
import { AgentRowShell } from "./agent-row-shell.tsx";
import { rowStatus } from "./agent-status.tsx";
import { AgentUpdatePanel } from "./agent-update-panel.tsx";
import { LoginTerminalPanel } from "./login-terminal-panel.tsx";
import { useAgentRow, type AgentRowState } from "./use-agent-row.ts";

function mutedLine(view: AgentCliView): string | null {
  if (view.status === "not_installed") {
    return view.fix ?? "Not installed";
  }

  return view.fix ?? accountLine(view);
}

function Below(props: {
  view: AgentCliView;
  row: AgentRowState;
  open: boolean;
  id: string;
}): ReactElement {
  const { row } = props;
  const host = [row.signIn, row.install].find((plan) => plan.kind === "host");

  return (
    <>
      {props.open && <AgentDetails view={props.view} id={props.id} />}
      {row.problem !== null && (
        <p className="form-error agent-note" role="alert">
          {row.problem}
        </p>
      )}
      {host?.kind === "host" && (
        <p className="agent-note agent-note-host">
          {host.why} Run <code>{host.command}</code> on the host.
        </p>
      )}
      <LoginTerminalPanel login={row.signing} />
      {row.control.update !== null && <AgentUpdatePanel update={row.control.update} />}
    </>
  );
}

export function AgentCard(props: {
  session: AppSession;
  view: AgentCliView;
  permission: TerminalAnswer | null;
  chatId: string | null;
  onShowTerminal(chatId: string): void;
}): ReactElement {
  const { view } = props;
  const [open, setOpen] = useState(false);
  const row = useAgentRow(
    props.session,
    view,
    props.permission,
    props.chatId,
    props.onShowTerminal,
  );
  const detailsId = `agent-details-${view.harness}`;

  return (
    <AgentRowShell
      harness={view.harness}
      name={HARNESS_LABEL[view.harness]}
      version={view.version}
      line={mutedLine(view)}
      status={rowStatus(view)}
      actions={
        <AgentActions
          session={props.session}
          view={view}
          row={row}
          open={open}
          onToggle={() => setOpen((was) => !was)}
        />
      }
      below={<Below view={view} row={row} open={open} id={detailsId} />}
    />
  );
}
