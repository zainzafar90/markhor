import { useMemo, type ReactElement } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import { AddServerForm } from "../../connections/add-server-form.tsx";
import { ServerRemoveDialog } from "../../connections/server-remove-dialog.tsx";
import { ServerRow } from "../../connections/server-row.tsx";
import { buildServerRows } from "../../connections/server-rows.ts";
import { probeTargets } from "../../connections/server-status.ts";
import { useRemoveFlow } from "../../connections/use-remove-flow.ts";
import { useServerProbes } from "../../connections/use-server-probes.ts";
import { DevicesSection } from "../../devices/devices-section.tsx";
import { sessionFor, useEnvironments } from "../../environments/environments-context.tsx";
import { TailnetHttpsGroup } from "../../tailnet/tailnet-https-group.tsx";
import { SettingsList } from "../page/settings-item.tsx";
import { SettingsGroup, SettingsProblem } from "../page/settings-row.tsx";
import type { SettingsScope } from "../page/settings-scope.ts";
import "./servers-section.css";

export function ServersSection(props: { scope: SettingsScope }): ReactElement {
  const environments = useEnvironments();
  const current = useAppSession();
  const { pairing, sessions } = environments;
  const flow = useRemoveFlow();
  const { removing } = flow;
  const targets = useMemo(() => probeTargets(sessions), [sessions]);
  const probes = useServerProbes(targets);
  const rows = buildServerRows(sessions, pairing.pairings, window.location.origin);

  return (
    <>
      <SettingsGroup
        title="Servers this device uses"
        note="Names and switches here are kept on this device only. The servers do not see them."
      >
        {flow.notice && (
          <p className="settings-note" role="status">
            {flow.notice.text}{" "}
            {flow.notice.retry && (
              <button type="button" className="button small quiet" onClick={flow.notice.retry}>
                Try again
              </button>
            )}
          </p>
        )}
        {pairing.problem && <SettingsProblem>{pairing.problem}</SettingsProblem>}
        <SettingsList>
          {rows.map((row) => (
            <ServerRow
              key={row.key}
              row={row}
              probe={probes.get(row.key)}
              session={sessionFor(environments, row.key)}
              onOpenView={props.scope.showView}
              onRename={(name) => pairing.rename(row.address, name)}
              routes={pairing.routes}
              onToggleOff={() => pairing.setOff(row.address, !row.off)}
              onRemove={() => flow.ask(row)}
            />
          ))}
        </SettingsList>
        <div className="settings-after">
          <AddServerForm />
        </div>
      </SettingsGroup>
      <DevicesSection session={current} serverUrl={window.location.origin} />
      <TailnetHttpsGroup session={current} />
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
