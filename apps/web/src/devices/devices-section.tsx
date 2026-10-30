import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { DeviceList } from "../contract/device-contract.ts";
import { SettingsList } from "../settings/page/settings-item.tsx";
import { SettingsGroup, SettingsProblem, SettingsRow } from "../settings/page/settings-row.tsx";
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
  const query = useQuery(devicesQuery(session));
  const actions = useDeviceActions(session);
  const now = useNow(30_000);
  const list = query.data;
  const nowSecs = Math.floor(now / 1_000);
  const address = props.serverUrl ?? session.environment.key;
  const problem = actions.problem ?? (query.isError ? query.error.message : null);
  const lastOwner = list === undefined ? null : lastOwnerId(list);

  return (
    <SettingsGroup
      title="Devices paired to this server"
      note={list && !list.can_manage ? READ_ONLY_REASON : undefined}
    >
      {list === undefined && !query.isError && (
        <SettingsRow title="Loading devices…" />
      )}
      {list?.devices.length === 0 && <SettingsRow title="No devices are paired yet." />}
      {list && list.devices.length > 0 && (
        <SettingsList>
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
        </SettingsList>
      )}
      {problem && <SettingsProblem>{problem}</SettingsProblem>}
      {list?.can_manage && (
        <div className="settings-after">
          <PairDevicePanel session={session} address={address} />
        </div>
      )}
    </SettingsGroup>
  );
}
