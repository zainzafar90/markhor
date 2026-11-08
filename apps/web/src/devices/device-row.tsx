import { useState, type ReactElement } from "react";

import type { DeviceInfo } from "../contract/workspace/device-contract.ts";
import { SettingsItem } from "../settings/page/settings-item.tsx";
import { SettingsMenu } from "../settings/page/settings-menu.tsx";
import type { MenuItem } from "../ui/menu.tsx";
import { kindLabel, lastSeenText, pairedText } from "./device-format.ts";
import { DeviceNameForm } from "./device-name-form.tsx";
import { DeviceRevokeConfirm } from "./device-revoke-confirm.tsx";
import type { DeviceActions } from "./use-device-actions.ts";

type Mode = "idle" | "renaming" | "revoking";

/* server enforces these; this only asks */
function permissionItems(device: DeviceInfo, actions: DeviceActions, locked: boolean): MenuItem[] {
  return [
    {
      id: "shell",
      label: "Shell",
      checked: device.terminal,
      checkbox: true,
      disabled: locked,
      run: () => void actions.switchTerminal(device, !device.terminal),
    },
    {
      id: "preview",
      label: "Preview",
      checked: device.preview,
      checkbox: true,
      disabled: locked,
      run: () => void actions.switchPreview(device, !device.preview),
    },
    {
      id: "hub",
      label: "Hub",
      checked: device.hub,
      checkbox: true,
      disabled: locked,
      run: () => void actions.switchHub(device, !device.hub),
    },
  ];
}

function grantedText(device: DeviceInfo): string {
  const granted = [
    device.terminal ? "Shell" : null,
    device.preview ? "Preview" : null,
    device.hub ? "Hub" : null,
  ];

  return granted.filter((each) => each !== null).join(" and ") || "No extra access";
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
    <SettingsItem
      main={
        <>
          <span className="settings-item-title">
            {device.name}
            <span className="badge">{kindLabel(device.kind)}</span>
            {device.owner && <span className="badge">Owner</span>}
            {device.current && <span className="badge">This device</span>}
          </span>
          <p className="settings-item-meta">
            {lastSeenText(device.last_seen_unix, props.nowSecs)} ·{" "}
            {pairedText(device.paired_at_unix, props.nowSecs)} · {grantedText(device)}
          </p>
        </>
      }
      actions={
        canManage &&
        mode === "idle" && (
          <>
            <SettingsMenu
              label={`Permissions for ${device.name}`}
              items={permissionItems(device, actions, locked)}
              disabled={locked}
            >
              Permissions…
            </SettingsMenu>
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
          </>
        )
      }
      below={
        <>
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
        </>
      }
    />
  );
}
