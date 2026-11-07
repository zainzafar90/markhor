import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import { CloseIcon } from "../art/icon.tsx";
import { describeFailure } from "../api/markhor-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { TerminalAccess } from "../contract/workspace/terminal-contract.ts";
import { devicesQuery } from "../devices/devices-queries.ts";
import { terminalSwitchesLocked } from "./terminal-devices-policy.ts";
import { terminalAccessKey } from "./terminal-queries.ts";

/* terminal access lets a device grant others */
export function TerminalDevices(props: { access: TerminalAccess; onClose(): void }): ReactElement {
  const session = useAppSession();
  const client = useQueryClient();
  const [problem, setProblem] = useState<string | null>(null);
  const locked = terminalSwitchesLocked(useQuery(devicesQuery(session)).data);

  async function flip(deviceId: string, enabled: boolean): Promise<void> {
    const result = await session.api.setDeviceTerminal(deviceId, { enabled });

    if (result.kind !== "ok") {
      setProblem(describeFailure(result));
      return;
    }

    setProblem(null);
    client.setQueryData(terminalAccessKey(session.environment.key), result.value);
  }

  return (
    <section className="terminal-devices" aria-label="Devices that may use terminals">
      <div className="terminal-devices-head">
        <span>Devices that may use terminals</span>
        <button type="button" className="icon-button" aria-label="Close" onClick={props.onClose}>
          <CloseIcon size={14} />
        </button>
      </div>
      {props.access.devices.length === 0 && (
        <p className="panel-muted">No paired devices. The host always may.</p>
      )}
      <ul>
        {props.access.devices.map((device) => (
          <li key={device.device_id}>
            <label>
              <input
                type="checkbox"
                checked={device.enabled}
                disabled={locked}
                onChange={(event) => void flip(device.device_id, event.target.checked)}
              />{" "}
              {device.name}
            </label>
          </li>
        ))}
      </ul>
      {locked && <p className="panel-muted">Only an owner device can change these.</p>}
      {problem && (
        <p role="alert" className="message-error">
          {problem}
        </p>
      )}
    </section>
  );
}
