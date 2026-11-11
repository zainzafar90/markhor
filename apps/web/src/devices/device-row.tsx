import { useState, type ReactElement } from "react";

import type { DeviceInfo } from "../contract/workspace/device-contract.ts";
import { IconButton } from "../ui/icon-button.tsx";
import { RenameIcon, RevokeIcon } from "../ui/icons.tsx";
import { ComputerIcon, PhoneIcon, ServerIcon, TabletIcon } from "../connections/panel-icons.tsx";
import { PanelTile } from "../connections/panel-tile.tsx";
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

function labelsOf(device: DeviceInfo): string[] {
  const labels = [
    device.owner ? "Owner" : null,
    device.current ? "This device" : null,
    device.terminal ? "Shell" : null,
    device.preview ? "Preview" : null,
    device.hub ? "Hub" : null,
  ];

  return labels.filter((each) => each !== null);
}

function DeviceTileIcon(props: { kind: DeviceInfo["kind"] }): ReactElement {
  switch (props.kind) {
    case "phone":
      return <PhoneIcon />;
    case "tablet":
      return <TabletIcon />;
    case "hub":
      return <ServerIcon />;
    default:
      return <ComputerIcon />;
  }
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

  const labels = labelsOf(device);

  return (
    <li className="panel-row device-row">
      <PanelTile>
        <DeviceTileIcon kind={device.kind} />
      </PanelTile>
      <div className="panel-main">
        <span className="panel-name">
          {device.name}
          {labels.length > 0 && <span className="panel-label">{labels.join(" · ")}</span>}
        </span>
        <p className="panel-line">
          {kindLabel(device.kind)} · {lastSeenText(device.last_seen_unix, props.nowSecs)} ·{" "}
          {pairedText(device.paired_at_unix, props.nowSecs)}
        </p>
      </div>
      {canManage && mode === "idle" && (
        <div className="panel-actions">
          <SettingsMenu
            label={`Permissions for ${device.name}`}
            items={permissionItems(device, actions, locked)}
            disabled={locked}
            matchIcons
          >
            Permissions…
          </SettingsMenu>
          <IconButton
            label={`Rename ${device.name}`}
            disabled={anyBusy}
            onClick={() => setMode("renaming")}
          >
            <RenameIcon />
          </IconButton>
          <IconButton
            label={
              props.lastOwner ? "The last owner device cannot be revoked" : `Revoke ${device.name}`
            }
            tone="danger"
            disabled={anyBusy || props.lastOwner}
            onClick={() => setMode("revoking")}
          >
            <RevokeIcon />
          </IconButton>
        </div>
      )}
      <div className="device-row-below">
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
      </div>
    </li>
  );
}
