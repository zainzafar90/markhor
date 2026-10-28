import { useQuery } from "@tanstack/react-query";
import { useId, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { DeviceList } from "../contract/device-contract.ts";
import { READ_ONLY_REASON } from "./device-format.ts";
import { DeviceRow } from "./device-row.tsx";
import { devicesQuery } from "./devices-queries.ts";
import { PairDevicePanel } from "./pair-device-panel.tsx";
import { useDeviceActions } from "./use-device-actions.ts";
import { useNow } from "./use-now.ts";

/* the only owner left; revoking it is refused */
function lastOwnerId(list: DeviceList): string | null {
  const owners = list.devices.filter((device) => device.owner);

  return owners.length === 1 ? (owners[0]?.device_id ?? null) : null;
}

/* one server's paired devices; serverUrl is the address a new device uses */
export function DevicesSection(props: { session: AppSession; serverUrl?: string }): ReactElement {
  const { session } = props;
  const titleId = useId();
  const query = useQuery(devicesQuery(session));
  const actions = useDeviceActions(session);
  const now = useNow(30_000);
  const list = query.data;
  const nowSecs = Math.floor(now / 1_000);
  const address = props.serverUrl ?? session.environment.key;
  const problem = actions.problem ?? (query.isError ? query.error.message : null);
  const lastOwner = list === undefined ? null : lastOwnerId(list);

  return (
    <section className="devices" aria-labelledby={titleId}>
      <h3 id={titleId} className="devices-title">
        Devices paired to this server
      </h3>
      {list && !list.can_manage && <p className="devices-note">{READ_ONLY_REASON}</p>}
      {list === undefined && !query.isError && <p className="env-meta">Loading devices…</p>}
      {list?.devices.length === 0 && <p className="env-meta">No devices are paired yet.</p>}
      {list && list.devices.length > 0 && (
        <ul className="device-list">
          {list.devices.map((device) => (
            <DeviceRow
              key={device.device_id}
              device={device}
              canManage={list.can_manage}
              lastOwner={device.device_id === lastOwner}
              actions={actions}
              nowSecs={nowSecs}
            />
          ))}
        </ul>
      )}
      {problem && (
        <p className="form-error" role="alert">
          {problem}
        </p>
      )}
      {list?.can_manage && <PairDevicePanel session={session} address={address} />}
    </section>
  );
}
