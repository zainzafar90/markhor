import { useMemo, type ReactElement, type ReactNode } from "react";

import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { PaneHeader } from "../shell/pane-header.tsx";
import type { MainView } from "../shell/use-main-view.ts";
import "../styles/connections.css";
import { AddServerForm } from "./add-server-form.tsx";
import { ServerRemoveDialog } from "./server-remove-dialog.tsx";
import { ServerRow } from "./server-row.tsx";
import { buildServerRows } from "./server-rows.ts";
import { probeTargets } from "./server-status.ts";
import { useRemoveFlow } from "./use-remove-flow.ts";
import { useServerProbes } from "./use-server-probes.ts";

export function ConnectionsView(props: {
  onOpenDrawer: (() => void) | null;
  onOpenView(view: MainView): void;
  devices?: ReactNode;
}): ReactElement {
  const environments = useEnvironments();
  const { pairing, sessions } = environments;
  const flow = useRemoveFlow();
  const { removing } = flow;
  const targets = useMemo(() => probeTargets(sessions), [sessions]);
  const probes = useServerProbes(targets);
  const rows = buildServerRows(sessions, pairing.pairings, window.location.origin);

  return (
    <>
      <PaneHeader title="Connections" onOpenDrawer={props.onOpenDrawer} />
      <div className="view-body connections-view">
        <section aria-labelledby="connections-servers">
          <h2 id="connections-servers" className="connections-title">
            Servers this device uses
          </h2>
          <p className="view-note">
            Names and switches here are kept on this device only. The servers do not see them.
          </p>
          {flow.notice && (
            <p className="view-note" role="status">
              {flow.notice.text}{" "}
              {flow.notice.retry && (
                <button type="button" className="button small quiet" onClick={flow.notice.retry}>
                  Try again
                </button>
              )}
            </p>
          )}
          {pairing.problem && (
            <p className="form-error" role="alert">
              {pairing.problem}
            </p>
          )}
          <ul className="server-list">
            {rows.map((row) => (
              <ServerRow
                key={row.key}
                row={row}
                probe={probes.get(row.key)}
                session={sessionFor(environments, row.key)}
                onOpenView={props.onOpenView}
                onRename={(name) => pairing.rename(row.address, name)}
                onToggleOff={() => pairing.setOff(row.address, !row.off)}
                onRemove={() => flow.ask(row)}
              />
            ))}
          </ul>
          <AddServerForm />
        </section>
        {props.devices}
      </div>
      {removing && (
        <ServerRemoveDialog
          name={removing.name}
          pending={flow.pending}
          onConfirm={() => void flow.confirm(removing)}
          onClose={flow.cancel}
        />
      )}
    </>
  );
}
