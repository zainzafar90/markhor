import type { ReactElement } from "react";

import { AgentUpdatePanel } from "../agents/agent-update-panel.tsx";
import { signInPlan, type TerminalAnswer } from "../agents/agent-card-model.ts";
import { useAgentTerminal, type TerminalLine } from "../agents/use-agent-terminal.ts";
import { useAgentUpdate } from "../agents/use-agent-update.ts";
import type { AppSession } from "../app/app-session.ts";
import type { AgentCliView } from "../contract/agent-cli-contract.ts";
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
  chatId: string | null;
  onShowTerminal(chatId: string): void;
};

function SignIn(props: Props & { plan: TerminalLine }): ReactElement {
  const terminal = useAgentTerminal(props.session, props.plan, true, props.onShowTerminal);

  return (
    <>
      <button
        type="button"
        className="button small primary"
        disabled={terminal.busy}
        onClick={terminal.run}
      >
        {terminal.busy ? "Opening…" : "Sign in"}
      </button>
      {terminal.problem !== null && (
        <p className="form-error" role="alert">
          {terminal.problem}
        </p>
      )}
    </>
  );
}

/* no terminal here: say why, and offer the command to copy */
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

/* a path in the server's words opens on demand */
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
  const plan = signInPlan(props.view, props.permission, props.chatId);
  const hosted = action.kind === "sign-in" && plan.kind === "host" ? plan : null;

  return (
    <li className="onboarding-row onboarding-agent" data-status={props.view.status}>
      <span className="onboarding-row-name">
        <HarnessMark harness={props.view.harness} size={14} />
        {HARNESS_LABEL[props.view.harness]}
        {props.view.version !== null && (
          <span className="onboarding-version">{props.view.version}</span>
        )}
      </span>
      <span className="onboarding-row-status">
        <StatusRing status={agentRing(props.view)} decorative />
        {row.status}
      </span>
      <div className="onboarding-row-actions">
        {action.kind === "sign-in" && plan.kind === "terminal" && <SignIn {...props} plan={plan} />}
        {action.kind === "update" && <Update {...props} />}
      </div>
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
