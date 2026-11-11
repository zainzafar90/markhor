import type { ReactElement } from "react";

import type { AgentCliView } from "../contract/agent/agent-cli-contract.ts";
import { accountLine } from "./agent-card-model.ts";
import { CopyIconButton } from "./agent-copy.tsx";

function Fact(props: { name: string; value: string; mono?: boolean; copy?: string }): ReactElement {
  return (
    <div className="agent-fact">
      <dt>{props.name}</dt>
      <dd className={props.mono === true ? "agent-mono" : undefined}>{props.value}</dd>
      {props.copy !== undefined && (
        <CopyIconButton text={props.value} label={`Copy ${props.copy}`} />
      )}
    </div>
  );
}

export function AgentDetails(props: { view: AgentCliView; id: string }): ReactElement {
  const { view } = props;
  const account = accountLine(view);

  return (
    <dl className="agent-details" id={props.id}>
      {view.binary_path !== null && (
        <Fact name="Binary" value={view.binary_path} mono copy="binary path" />
      )}
      {view.binary_path !== null && (
        <Fact name="Update with" value={view.update_command} mono copy="update command" />
      )}
      {view.status === "not_installed" && view.install_command !== null && (
        <Fact name="Install with" value={view.install_command} mono copy="install command" />
      )}
      {account !== null && <Fact name="Account" value={account} />}
      <Fact
        name="On this server"
        value={view.enabled ? "Enabled" : "Not enabled (start the server with --harness)"}
      />
    </dl>
  );
}
