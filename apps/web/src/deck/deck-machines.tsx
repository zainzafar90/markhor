import type { ReactElement } from "react";

import type { EnvironmentRef } from "../app/app-session.ts";
import { ServerIcon } from "../art/details-icons.tsx";
import { MachineIcon } from "../art/icon.tsx";
import { ConnectionDot } from "../connection/connection-status.tsx";
import { ENV_STATUS_LABEL, type EnvStatus } from "../environments/environment-status.ts";
import { useEnvironments, useEnvironmentStatuses } from "../environments/environments-context.tsx";
import "./deck-machines.css";

type MachineRow = { env: EnvironmentRef; status: EnvStatus };

/* guesses from the name; servers send no OS */
function MachineGlyph(props: { label: string }): ReactElement {
  return /mac|book|imac/i.test(props.label) ? <MachineIcon size={13} /> : <ServerIcon size={13} />;
}

/* one live ConnectionDot: the bench waits on it */
function MachineTile(props: { row: MachineRow; live: boolean }): ReactElement {
  const { env, status } = props.row;

  return (
    <span className="deck-machine" data-status={status}>
      <MachineGlyph label={env.label} />
      {props.live && env.current ? <ConnectionDot /> : <span className="deck-machine-dot" />}
    </span>
  );
}

function summary(rows: readonly MachineRow[]): string {
  const down = rows.filter((row) => row.status === "offline" || row.status === "unauthorized");

  if (down.length > 0) {
    return `${down.length} offline`;
  }

  return rows.length === 1 ? (rows[0]?.env.label ?? "") : `${rows.length} machines`;
}

export function DeckMachines(): ReactElement {
  const { sessions } = useEnvironments();
  const statuses = useEnvironmentStatuses();
  const rows: MachineRow[] = sessions.map(({ environment }) => ({
    env: environment,
    status: statuses.get(environment.key) ?? "connecting",
  }));
  const spoken = rows
    .map((row) => `${row.env.label} ${ENV_STATUS_LABEL[row.status].toLowerCase()}`)
    .join(", ");

  return (
    <div className="deck-machines" tabIndex={0} aria-label={`Machines: ${spoken}`}>
      <span className="deck-machine-stack" aria-hidden="true">
        {rows.map((row) => (
          <MachineTile key={row.env.key} row={row} live />
        ))}
      </span>
      <span className="deck-machines-summary" aria-hidden="true">
        {summary(rows)}
      </span>
      <div className="deck-machines-card" aria-hidden="true">
        {rows.map((row) => (
          <div key={row.env.key} className="deck-machines-row">
            <MachineTile row={row} live={false} />
            <span className="deck-machines-name">{row.env.label}</span>
            <span className="deck-machines-status">
              {row.env.current ? "This server · " : ""}
              {ENV_STATUS_LABEL[row.status]}
            </span>
          </div>
        ))}
      </div>
    </div>
  );
}
