import { useQuery } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { DeviceList } from "../contract/workspace/device-contract.ts";
import { PlusIcon } from "../ui/icons.tsx";
import { SettingsProblem, SettingsRow } from "../settings/page/settings-row.tsx";
import "./devices-section.css";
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

/* serverUrl is the address new devices use */
export function DevicesSection(props: { session: AppSession; serverUrl?: string }): ReactElement {
  const { session } = props;
  const query = useQuery(devicesQuery(session));
  const actions = useDeviceActions(session);
  const now = useNow(30_000);
  const list = query.data;
  const nowSecs = Math.floor(now / 1_000);
  const address = props.serverUrl ?? session.environment.key;
  const problem = actions.problem ?? (query.isError ? query.error.message : null);
  const [pairing, setPairing] = useState(false);
  const lastOwner = list === undefined ? null : lastOwnerId(list);

  return (
    <section className="settings-group" aria-labelledby="devices-title">
      <div className="devices-head">
        <h3 id="devices-title" className="settings-group-title">
          Devices paired to this server
        </h3>
        {list?.can_manage && (
          <button
            type="button"
            className="button small primary devices-new"
            disabled={pairing}
            onClick={() => setPairing(true)}
          >
            <PlusIcon />
            New device
          </button>
        )}
      </div>
      {list && !list.can_manage && <p className="settings-note">{READ_ONLY_REASON}</p>}
      <div className="settings-rows panel-group">
        {list === undefined && !query.isError && <SettingsRow title="Loading devices…" />}
        {list?.devices.length === 0 && <SettingsRow title="No devices are paired yet." />}
        {list && list.devices.length > 0 && (
          <ul className="server-list">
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
        {problem && <SettingsProblem>{problem}</SettingsProblem>}
        {list?.can_manage && pairing && (
          <div className="settings-after">
            <PairDevicePanel
              session={session}
              address={address}
              onClose={() => setPairing(false)}
            />
          </div>
        )}
      </div>
    </section>
  );
}
