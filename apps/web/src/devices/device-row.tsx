import { useState, type ReactElement } from "react";

import type { DeviceInfo } from "../contract/device-contract.ts";
import { kindLabel, lastSeenText, pairedText } from "./device-format.ts";
import { DeviceNameForm } from "./device-name-form.tsx";
import { DeviceRevokeConfirm } from "./device-revoke-confirm.tsx";
import type { DeviceActions } from "./use-device-actions.ts";

type Mode = "idle" | "renaming" | "revoking";

function Switch(props: {
  label: string;
  checked: boolean;
  disabled: boolean;
  onChange(enabled: boolean): void;
}): ReactElement {
  return (
    <label className="device-switch">
      <input
        type="checkbox"
        role="switch"
        checked={props.checked}
        disabled={props.disabled}
        onChange={(event) => props.onChange(event.target.checked)}
      />
      {props.label}
    </label>
  );
}

export function DeviceRow(props: {
  device: DeviceInfo;
  canManage: boolean;
  /* the only owner left cannot be revoked */
  lastOwner: boolean;
  actions: DeviceActions;
  nowSecs: number;
}): ReactElement {
  const { device, canManage, actions } = props;
  const [mode, setMode] = useState<Mode>("idle");
  const busy = actions.busy === device.device_id;
  const anyBusy = actions.busy !== null;
  const locked = !canManage || anyBusy;

  return (
    <li className="device-row">
      <div className="device-main">
        <span className="device-name">
          {device.name}
          <span className="badge">{kindLabel(device.kind)}</span>
          {device.owner && <span className="badge badge-blue">Owner</span>}
          {device.current && <span className="badge badge-green">This device</span>}
        </span>
        <span className="device-meta">
          {lastSeenText(device.last_seen_unix, props.nowSecs)} ·{" "}
          {pairedText(device.paired_at_unix, props.nowSecs)}
        </span>
      </div>
      <div className="device-switches">
        <Switch
          label="Shell"
          checked={device.terminal}
          disabled={locked}
          onChange={(enabled) => void actions.switchTerminal(device, enabled)}
        />
        <Switch
          label="Hub"
          checked={device.hub}
          disabled={locked}
          onChange={(enabled) => void actions.switchHub(device, enabled)}
        />
      </div>
      {canManage && mode === "idle" && (
        <div className="device-actions">
          <button
            type="button"
            className="button small quiet"
            disabled={anyBusy}
            onClick={() => setMode("renaming")}
          >
            Rename
          </button>
          <button
            type="button"
            className="button small quiet"
            disabled={anyBusy || props.lastOwner}
            title={props.lastOwner ? "The last owner device cannot be revoked" : undefined}
            onClick={() => setMode("revoking")}
          >
            Revoke
          </button>
        </div>
      )}
      {mode === "renaming" && (
        <DeviceNameForm
          name={device.name}
          busy={busy}
          onSave={(name) => actions.rename(device, name)}
          onCancel={() => setMode("idle")}
        />
      )}
      {mode === "revoking" && (
        <DeviceRevokeConfirm
          device={device}
          busy={busy}
          onConfirm={() => actions.revoke(device)}
          onCancel={() => setMode("idle")}
        />
      )}
    </li>
  );
}
