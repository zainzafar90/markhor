import type { ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { AgentCliView } from "../contract/agent/agent-cli-contract.ts";
import { canUpdate, isUpdating, updatesHere, type LinePlan } from "./agent-card-model.ts";
import { LoginTerminalPanel } from "./login-terminal-panel.tsx";
import { useAgentTerminal } from "./use-agent-terminal.ts";
import { useLoginTerminal } from "./use-login-terminal.ts";
import type { AgentUpdateControl } from "./use-agent-update.ts";

function HostLine(props: { command: string; why: string }): ReactElement {
  return (
    <p className="agents-host-line">
      {props.why} Run <code>{props.command}</code> on the host.
    </p>
  );
}

function terminalOf(plan: LinePlan): Extract<LinePlan, { kind: "terminal" }> | null {
  return plan.kind === "terminal" ? plan : null;
}

export function AgentActions(props: {
  session: AppSession;
  view: AgentCliView;
  control: AgentUpdateControl;
  signIn: LinePlan;
  install: LinePlan;
  onShowTerminal(chatId: string): void;
}): ReactElement {
  const { view, control } = props;
  const signing = useLoginTerminal(
    props.session,
    props.signIn.kind === "login" ? props.signIn.command : null,
  );
  const installing = useAgentTerminal(
    props.session,
    terminalOf(props.install),
    props.onShowTerminal,
  );
  const updating = isUpdating(control.update) || control.starting;
  const problem = control.problem ?? signing.problem ?? installing.problem;
  const host = [props.signIn, props.install].find((plan) => plan.kind === "host");

  return (
    <>
      <div className="agents-actions agents-card-buttons">
        {view.binary_path !== null && updatesHere(props.session.environment) && (
          <button
            type="button"
            className="button small"
            disabled={!canUpdate(view, control.update) || control.starting}
            onClick={control.start}
          >
            {updating ? "Updating…" : "Update"}
          </button>
        )}
        {props.signIn.kind === "login" && (
          <button
            type="button"
            className="button small"
            disabled={signing.busy}
            onClick={signing.run}
          >
            {signing.busy ? "Opening…" : "Sign in"}
          </button>
        )}
        {props.install.kind === "terminal" && (
          <button
            type="button"
            className="button small"
            disabled={installing.busy}
            onClick={installing.run}
          >
            {installing.busy ? "Opening…" : "Open in terminal"}
          </button>
        )}
      </div>
      <div className="agents-actions agents-card-more">
        {problem !== null && (
          <p className="form-error agents-problem" role="alert">
            {problem}
          </p>
        )}
        {host?.kind === "host" && <HostLine command={host.command} why={host.why} />}
        <LoginTerminalPanel login={signing} />
      </div>
    </>
  );
}
