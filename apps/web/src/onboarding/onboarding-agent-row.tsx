import type { ReactElement } from "react";

import { AgentUpdatePanel } from "../agents/agent-update-panel.tsx";
import { loginPlan, type TerminalAnswer } from "../agents/agent-card-model.ts";
import { LoginTerminalPanel } from "../agents/login-terminal-panel.tsx";
import { useLoginTerminal, type LoginTerminal } from "../agents/use-login-terminal.ts";
import { useAgentUpdate } from "../agents/use-agent-update.ts";
import type { AppSession } from "../app/app-session.ts";
import type { AgentCliView } from "../contract/agent/agent-cli-contract.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { HarnessMark } from "../harness/harness-mark.tsx";
import { StatusRing } from "../status/status-ring.tsx";
import { OnboardingCommand } from "./onboarding-command.tsx";
import { INSTALL_LINE, OFF_PATH_LINE } from "./onboarding-copy.ts";
import { OnboardingDisclosure } from "./onboarding-disclosure.tsx";
import { agentRing, rowOf } from "./onboarding-agents-model.ts";

type Props = {
  session: AppSession;
  view: AgentCliView;
  permission: TerminalAnswer | null;
};

function SignIn(props: { login: LoginTerminal }): ReactElement {
  const { login } = props;

  return (
    <>
      <button
        type="button"
        className="button small primary"
        disabled={login.busy}
        onClick={login.run}
      >
        {login.busy ? "Opening…" : "Sign in"}
      </button>
      {login.problem !== null && (
        <p className="form-error" role="alert">
          {login.problem}
        </p>
      )}
    </>
  );
}

/* no terminal here: say why, offer command */
function HostSignIn(props: { why: string; command: string }): ReactElement {
  return (
    <div className="onboarding-row-detail onboarding-drop">
      <p className="onboarding-note">{props.why}</p>
      <OnboardingCommand command={props.command} />
    </div>
  );
}

function Update(props: Props): ReactElement {
  const control = useAgentUpdate(props.session, props.view);
  const running = control.starting || control.update?.outcome === "running";

  return (
    <>
      <button type="button" className="button small" disabled={running} onClick={control.start}>
        {running ? "Updating…" : "Update"}
      </button>
      {control.problem !== null && (
        <p className="form-error" role="alert">
          {control.problem}
        </p>
      )}
      {control.update !== null && (
        <div className="onboarding-drop">
          <AgentUpdatePanel update={control.update} />
        </div>
      )}
    </>
  );
}

/* server-worded path opens on demand */
function FixNote(props: { fix: string; offPath: boolean }): ReactElement {
  if (!props.offPath) {
    return <p className="onboarding-row-detail onboarding-note">{props.fix}</p>;
  }

  return (
    <div className="onboarding-row-detail">
      <p className="onboarding-note">{OFF_PATH_LINE}</p>
      <OnboardingDisclosure label="Show details">
        <p className="onboarding-note">{props.fix}</p>
      </OnboardingDisclosure>
    </div>
  );
}

export function OnboardingAgentRow(props: Props): ReactElement {
  const row = rowOf(props.view);
  const { action } = row;
  const plan = loginPlan(props.view, props.permission);
  const login = useLoginTerminal(props.session, plan.kind === "login" ? plan.command : null);
  const hosted = action.kind === "sign-in" && plan.kind === "host" ? plan : null;

  return (
    <li className="onboarding-row onboarding-agent" data-status={props.view.status}>
      <span className="onboarding-row-name">
        <HarnessMark harness={props.view.harness} label="" size={16} />
        {HARNESS_LABEL[props.view.harness]}
      </span>
      <span className="onboarding-row-status">
        <StatusRing status={agentRing(props.view)} decorative />
        {row.status}
      </span>
      <div className="onboarding-row-actions">
        {action.kind === "sign-in" && plan.kind === "login" && <SignIn login={login} />}
        {action.kind === "update" && <Update {...props} />}
      </div>
      {login.terminalId !== null && (
        <div className="onboarding-row-detail onboarding-drop">
          <LoginTerminalPanel login={login} />
        </div>
      )}
      {hosted && <HostSignIn why={hosted.why} command={hosted.command} />}
      {action.kind === "install" && (
        <div className="onboarding-row-detail onboarding-drop">
          <p className="onboarding-note">{INSTALL_LINE}</p>
          <OnboardingCommand command={action.command} />
        </div>
      )}
      {props.view.fix !== null && action.kind !== "install" && hosted === null && (
        <FixNote fix={props.view.fix} offPath={props.view.off_path_at !== null} />
      )}
    </li>
  );
}
