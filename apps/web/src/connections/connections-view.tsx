import { useMemo, useState, type ReactElement, type ReactNode } from "react";

import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { PaneHeader } from "../shell/pane-header.tsx";
import type { MainView } from "../shell/use-main-view.ts";
import "../styles/connections.css";
import { AddServerForm } from "./add-server-form.tsx";
import { ServerRemoveDialog } from "./server-remove-dialog.tsx";
import { ServerRow } from "./server-row.tsx";
import { buildServerRows, canManage, type ServerRow as Row } from "./server-rows.ts";
import { probeTargets } from "./server-status.ts";
import { useRemoveServer } from "./use-remove-server.ts";
import { useServerProbes } from "./use-server-probes.ts";

/* devices is the slot for the section listing this server's devices */
export function ConnectionsView(props: {
  onOpenDrawer: (() => void) | null;
  onOpenView(view: MainView): void;
  devices?: ReactNode;
}): ReactElement {
  const environments = useEnvironments();
  const { pairing, sessions } = environments;
  const remove = useRemoveServer();
  const targets = useMemo(() => probeTargets(sessions), [sessions]);
  const probes = useServerProbes(targets);
  const [removing, setRemoving] = useState<Row | null>(null);
  const [pending, setPending] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const rows = buildServerRows(sessions, pairing.pairings, window.location.origin);

  async function confirmRemove(row: Row): Promise<void> {
    if (!canManage(row)) {
      setRemoving(null);
      return;
    }

    setPending(true);

    try {
      const result = await remove(row.address);

      setNotice(
        result.kind === "forgotten"
          ? `Removed ${row.name} from this device.`
          : `Removed ${row.name}, but some cached chats stayed (${result.reason}).`,
      );
    } catch (error) {
      setNotice(
        `Removed ${row.name}, but this browser blocked clearing its cached data (${
          error instanceof Error ? error.message : "unknown error"
        }).`,
      );
    }

    setPending(false);
    setRemoving(null);
  }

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
          {notice && (
            <p className="view-note" role="status">
              {notice}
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
                onRemove={() => setRemoving(row)}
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
          pending={pending}
          onConfirm={() => void confirmRemove(removing)}
          onClose={() => setRemoving(null)}
        />
      )}
    </>
  );
}
