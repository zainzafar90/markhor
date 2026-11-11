import type { ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { AgentCliView } from "../contract/agent/agent-cli-contract.ts";
import { HarnessMark } from "../harness/harness-mark.tsx";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import {
  type TerminalAnswer,
  accountLine,
  installPlan,
  loginPlan,
  statusFacts,
  versionLine,
} from "./agent-card-model.ts";
import { AgentActions } from "./agent-actions.tsx";
import { AgentUpdatePanel } from "./agent-update-panel.tsx";
import { useAgentUpdate } from "./use-agent-update.ts";

function Facts(props: { view: AgentCliView }): ReactElement {
  const { view } = props;
  const account = accountLine(view);

  return (
    <dl className="agents-facts">
      <div>
        <dt>Version</dt>
        <dd className="tabular">{versionLine(view)}</dd>
      </div>
      {view.binary_path !== null && (
        <div>
          <dt>Binary</dt>
          <dd className="agents-path">{view.binary_path}</dd>
        </div>
      )}
      {account !== null && (
        <div>
          <dt>Account</dt>
          <dd>{account}</dd>
        </div>
      )}
      <div>
        <dt>On this server</dt>
        <dd>{view.enabled ? "Enabled" : "Not enabled (start the server with --harness)"}</dd>
      </div>
    </dl>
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
  const control = useAgentUpdate(props.session, view);
  const name = HARNESS_LABEL[view.harness];
  const status = statusFacts(view);

  return (
    <li className="agents-card agents-card-split" aria-label={name}>
      <div className="agents-card-head">
        <h3 className="agents-name">
          <HarnessMark harness={view.harness} label="" size={14} />
          {name}
        </h3>
        <span className={`status-chip agents-chip agents-chip-${status.tone}`}>{status.label}</span>
      </div>
      {view.fix !== null && <p className="agents-fix">{view.fix}</p>}
      <details className="agents-more">
        <summary>Details</summary>
        <Facts view={view} />
      </details>
      {view.install_command !== null && (
        <p className="agents-install">
          Install: <code>{view.install_command}</code>
        </p>
      )}
      <AgentActions
        session={props.session}
        view={view}
        control={control}
        signIn={loginPlan(view, props.permission)}
        install={installPlan(view, props.permission, props.chatId)}
        onShowTerminal={props.onShowTerminal}
      />
      {control.update !== null && <AgentUpdatePanel update={control.update} />}
    </li>
  );
}
